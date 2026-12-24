"""Single-session native protocol worker. The Rust parent owns the process tree."""
import json
import os
import queue
import re
import shutil
import subprocess as sp
import sys
import threading
import time
import unicodedata

OVERRIDES = ("OPENAI_API_KEY CODEX_API_KEY CODEX_ACCESS_TOKEN OPENAI_BASE_URL "
             "GEMINI_API_KEY GOOGLE_API_KEY GOOGLE_APPLICATION_CREDENTIALS "
             "GOOGLE_CLOUD_PROJECT GOOGLE_GENAI_USE_VERTEXAI").split()


def check(ok, reason):
    if not ok:
        raise RuntimeError(reason)


def validate_acp(init):
    check(isinstance(init, dict), "Invalid ACP initialization")
    version = init.get("protocolVersion", 1)
    check(type(version) is int and version == 1, "Unsupported ACP protocol version")
    capabilities = init.get("agentCapabilities")
    check(isinstance(capabilities, dict) and capabilities.get("loadSession") is True,
          "Session load unavailable")


def emit(tag, text=""):
    # Control events have a dedicated line prefix, never supplied by the provider.
    if tag == "T":
        for index, line in enumerate(text.replace("\t", "    ").split("\n")):
            if index:
                print("N", flush=True)
            clean = "".join(c for c in line if not unicodedata.category(c).startswith("C"))
            for start in range(0, len(clean), 4096):
                print("T" + clean[start:start + 4096], flush=True)
        return
    clean = "".join(c for c in str(text) if not unicodedata.category(c).startswith("C"))
    print(tag + clean[:4096], flush=True)


def permission_summary(method, params):
    if method == "session/request_permission":
        tool = params.get("toolCall") or {}
        kind = tool.get("kind") or "tool"
        title = tool.get("title") or "No description provided"
        return f"{kind} / {title}"
    if method == "item/commandExecution/requestApproval":
        return "Command / " + (params.get("command") or params.get("reason") or "Not provided")
    return "File changes / " + (params.get("reason") or "No reason provided")


def guard():
    check(not any(os.getenv(k) for k in OVERRIDES), "Billing override detected")


def cli(exe, *args):
    return sp.check_output([exe, *args], stderr=sp.STDOUT, stdin=sp.DEVNULL,
                           timeout=12, encoding="utf8", errors="replace")


def login(exe):
    status = cli(exe, "login", "--status")
    account = re.search(r"[\w.+-]+@[\w.-]+", status)
    check(account and not re.search("api key|enterprise|vertex", status, re.I),
          "Personal Google login not established")
    return account.group()


def account(result):
    route = result.get("workspaceRouting") or {}
    check((result.get("account") or {}).get("type") == "chatgpt"
          and route.get("chatgptAccountId")
          and route.get("backendOrigin", "").rstrip("/") in
          ("https://chatgpt.com", "https://chatgpt.com/backend-api"),
          "ChatGPT account routing unverified")
    return route


def quota(limits):
    check((limits.get("credits") or {}).get("hasCredits") is False
          and all(0 <= (limits.get(k) or {}).get("usedPercent", 100) < 95
                  for k in ("primary", "secondary")), "Credit or quota check blocked")


def denial(method, params):
    if method == "session/request_permission":
        for option in params.get("options", []):
            if option["kind"] == "reject_once":
                return {"outcome": {"outcome": "selected", "optionId": option["optionId"]}}
        return {"outcome": {"outcome": "cancelled"}}
    check(method in ("item/commandExecution/requestApproval", "item/fileChange/requestApproval"),
          "Unknown permission request")
    return {"decision": "decline"}


class Client:
    def __init__(self, agy):
        guard()
        self.agy = agy
        os.environ["NoDefaultCurrentDirectoryInExePath"] = "1"
        self.exe = shutil.which("agy.exe" if agy else "codex.exe")
        check(self.exe and os.path.isabs(self.exe), "Native Windows executable unavailable")
        version = cli(self.exe, "--version")
        expected = "1.6.3" if agy else "0.180.0"
        check(re.search(r"(?<![\d.])" + re.escape(expected) + r"(?![\d.])", version),
              "Runtime changed. Review billing and protocol support")
        emit("I", self.exe + "   " + expected)
        self.identity = login(self.exe) if agy else None
        self.events = queue.Queue(64)
        self.seq = 0
        self.proc = sp.Popen([self.exe, "acp" if agy else "app-server"],
                             stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.DEVNULL)
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        try:
            while True:
                line = self.proc.stdout.readline(1048577)
                if not line or len(line) > 1048576:
                    break
                self.events.put(json.loads(line))
        finally:
            self.events.put(None)

    def send(self, **msg):
        self.proc.stdin.write(json.dumps(dict(jsonrpc="2.0", **msg)).encode() + b"\n")
        self.proc.stdin.flush()

    def receive(self, deadline):
        v = self.events.get(timeout=max(0, deadline - time.monotonic()))
        check(isinstance(v, dict), "Protocol closed or invalid")
        check(self.identity is None or v.get("method") not in ("account/updated", "account/login/completed"),
              "Account changed during session")
        return v

    def rpc(self, method, **params):
        self.seq += 1
        self.send(id=self.seq, method=method, params=params)
        deadline = time.monotonic() + 25
        while True:
            v = self.receive(deadline)
            if "method" in v:
                check("id" not in v, "Unexpected request outside turn")
                continue
            check(v.get("id") == self.seq and "result" in v, "Native call failed: " + method)
            return v["result"]

    def verify(self):
        guard()
        if self.agy:
            check(login(self.exe) == self.identity, "Google account changed")
            usage = json.loads(cli(self.exe, "usage", "--json"))
            check(usage.get("num_turns") == 0 and "%" in usage.get("response", ""),
                  "Quota display unavailable")
        else:
            cfg = self.rpc("config/read", includeLayers=False)["config"]
            check(cfg and cfg.get("model_provider") in (None, "openai")
                  and not any(cfg.get(k) for k in ("openai_base_url", "model_providers", "profile")),
                  "Custom provider or configuration detected")
            quota(self.rpc("account/rateLimits/read")["rateLimits"])
            check(account(self.rpc("account/read", refreshToken=False)) == self.identity,
                  "ChatGPT routing changed")

    def initialize(self):
        info = dict(name="switchboard", version="0.1.0-alpha.1")
        self.args = dict(cwd=os.getcwd())
        if self.agy:
            init = self.rpc("initialize", protocolVersion=1, clientInfo=info, clientCapabilities={})
            validate_acp(init)
            self.args.update(mcpServers=[])
        else:
            self.rpc("initialize", clientInfo=info)
            self.send(method="initialized", params={})
            self.identity = account(self.rpc("account/read", refreshToken=False))
            self.args.update(approvalPolicy="untrusted", approvalsReviewer="user",
                             sandbox="read-only", modelProvider="openai")
        self.verify()
        emit("I", "Native login checked. Spending settings require personal verification.")

    def open(self, sid=None):
        if self.agy:
            if sid:
                self.rpc("session/load", sessionId=sid, **self.args)
            else:
                sid = self.rpc("session/new", **self.args)["sessionId"]
        else:
            result = (self.rpc("thread/resume", threadId=sid, **self.args) if sid
                      else self.rpc("thread/start", **self.args))
            check(not sid or sid == result["thread"]["id"], "Wrong thread resumed")
            sid = result["thread"]["id"]
        check(isinstance(sid, str) and sid, "No native session")
        self.sid = sid
        return sid

    def turn(self, prompt):
        item = dict(type="text", text=prompt)
        if self.agy:
            self.seq += 1
            self.send(method="session/prompt", id=self.seq,
                      params=dict(sessionId=self.sid, prompt=[item]))
            tid = None
        else:
            tid = self.rpc("turn/start", threadId=self.sid, input=[item])["turn"]["id"]
        threading.Thread(target=controls, args=(self,), daemon=True).start()
        deadline = time.monotonic() + 180
        pending = None
        stopping = False
        while True:
            v = self.receive(deadline)
            m, p = v.get("method"), v.get("params") or {}
            if "control" in v and v.get("source") is LOCAL:
                cmd = v["control"]
                if cmd == "cancel" and not stopping:
                    stopping = True
                    deadline = time.monotonic() + 10
                    if self.agy:
                        self.send(method="session/cancel", params=dict(sessionId=self.sid))
                    else:
                        self.seq += 1
                        self.send(id=self.seq, method="turn/interrupt",
                                  params=dict(threadId=self.sid, turnId=tid))
                elif pending and cmd == "deny":
                    self.send(id=pending["id"], result=denial(pending["method"], pending["params"]))
                    pending = None
                continue
            if not m:
                check("error" not in v and v.get("id") == self.seq, "Native turn failed")
                if self.agy:
                    reason = v["result"]["stopReason"]
                    check(reason in ("end_turn", "cancelled"), "Incomplete ACP turn")
                    return reason
                continue
            if "id" in v:
                check(not pending and not stopping, "Overlapping approval requests")
                if self.agy:
                    check(m == "session/request_permission" and p.get("sessionId") == self.sid,
                          "Unexpected ACP permission")
                else:
                    check(m in ("item/commandExecution/requestApproval", "item/fileChange/requestApproval")
                          and p.get("threadId") == self.sid and p.get("turnId") == tid,
                          "Unexpected Codex permission")
                pending = v
                emit("P", permission_summary(m, p))
            elif self.agy and m == "session/update" and p.get("sessionId") == self.sid:
                u = p["update"]
                if u["sessionUpdate"] == "agent_message_chunk" and u["content"]["type"] == "text":
                    emit("T", u["content"]["text"])
            elif not self.agy and p.get("threadId") == self.sid:
                if m == "item/agentMessage/delta" and p.get("turnId") == tid:
                    emit("T", p["delta"])
                elif m == "turn/completed" and p["turn"]["id"] == tid:
                    status = p["turn"]["status"]
                    check(status in ("completed", "interrupted"), "Incomplete Codex turn")
                    return status


LOCAL = object()


def controls(client):
    for line in sys.stdin:
        client.events.put({"source": LOCAL, "control": line.strip()})


def main():
    check(input() == "start", "Missing supervisor")
    client = Client(sys.argv[1] == "agy")
    try:
        client.initialize()
        if sys.argv[2] == "doctor":
            emit("E", "Checked without inference")
            return
        emit("R")
        prompt = input()
        check(prompt.startswith("send ") and prompt[5:].strip(), "Empty prompt")
        client.verify()
        client.open()
        client.verify()
        emit("G")
        check(input() == "go", "Cancelled before submission")
        result = client.turn(prompt[5:])
        emit("E", result)
    finally:
        client.proc.stdin.close()
        try:
            client.proc.wait(timeout=2)
        except sp.TimeoutExpired:
            client.proc.kill()
            client.proc.wait()


if __name__ == "__main__":
    try:
        main()
    except RuntimeError as exc:
        emit("X", str(exc))
    except Exception:
        emit("X", "Runtime unavailable, timed out or sent an invalid response")
