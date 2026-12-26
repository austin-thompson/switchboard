"""No providers, account access or network traffic are needed for these tests."""
import ast
import json
import sys
from pathlib import Path
import contextlib
import io
import queue
import unittest
from unittest.mock import patch

import bridge


def allowed_imports():
    record = Path(__file__).resolve().parents[1] / "debt.json"
    data = json.loads(record.read_text(encoding="utf8"))
    if type(data["schema"]) is not int or data["schema"] != 1 or not isinstance(data["exceptions"], list):
        raise ValueError("Invalid debt schema")
    allowed = set()
    for row in data["exceptions"]:
        if any(not isinstance(row[k], str) or not row[k].strip() for k in ("id", "owner", "reason", "review")) or row["id"] in allowed:
            raise ValueError("Invalid or duplicate exception")
        allowed.add(row["id"])
    return allowed


class AdapterTests(unittest.TestCase):
    def test_embedded_bridge_is_standalone(self):
        def dependencies(text):
            for node in ast.walk(ast.parse(text)):
                if isinstance(node, ast.Import):
                    yield from (item.name.split(".")[0] for item in node.names)
                elif isinstance(node, ast.ImportFrom):
                    yield "" if node.level else node.module.split(".")[0]

        source = Path(bridge.__file__).read_text(encoding="utf8")
        found = set(dependencies(source)) - sys.stdlib_module_names
        self.assertEqual({"imports:src/bridge.py:" + name for name in found}, allowed_imports())
        self.assertEqual(set(dependencies("import third_party")) - sys.stdlib_module_names,
                         {"third_party"})

    def test_acp_initialization(self):
        legacy = {"agentCapabilities": {"loadSession": True}}
        bridge.validate_acp(legacy)
        bridge.validate_acp(dict(legacy, protocolVersion=1))
        for bad in (None, {}, {"agentCapabilities": {"loadSession": 1}},
                    dict(legacy, protocolVersion=True), dict(legacy, protocolVersion=2)):
            with self.assertRaises(RuntimeError):
                bridge.validate_acp(bad)

    def client(self, agy):
        c = bridge.Client.__new__(bridge.Client)
        c.agy, c.sid, c.seq = agy, "session", 0
        c.identity = "original"
        c.events = queue.Queue()
        c.verify = lambda: None
        c.rpc = lambda *a, **k: {"turn": {"id": "turn"}}
        self.writes = []
        c.send = lambda **v: self.writes.append(v)
        return c

    def play(self, agy, *events):
        c = self.client(agy)
        for event in events:
            c.events.put(event)
        c.events.put(None)
        with patch.object(bridge, "controls", lambda _: None):
            with contextlib.redirect_stdout(io.StringIO()) as output:
                status = c.turn("test")
        return status, output.getvalue()

    def test_codex_denial_alone(self):
        params = dict(threadId="session", turnId="turn")
        status, text = self.play(False,
            dict(id=4, method="item/commandExecution/requestApproval", params=params),
            dict(control="deny", source=bridge.LOCAL),
            dict(method="item/agentMessage/delta", params=dict(**params, delta="Done")),
            dict(method="turn/completed", params=dict(threadId="session", turn=dict(id="turn", status="completed"))))
        self.assertEqual(status, "completed")
        self.assertIn("TDone", text)
        self.assertEqual(self.writes, [dict(id=4, result=dict(decision="decline"))])

    def test_acp_denial_alone(self):
        opts = [dict(kind="allow_once", optionId="wrong"), dict(kind="reject_once", optionId="reject")]
        status, text = self.play(True,
            dict(id=2, method="session/request_permission", params=dict(sessionId="session", options=opts, toolCall={"kind":"read","title":"Inspect workspace"})),
            dict(source=bridge.LOCAL, control="deny"),
            dict(method="session/update", params=dict(sessionId="session", update=dict(
                sessionUpdate="agent_message_chunk", content=dict(type="text", text="answer\nPfake\x1b")))),
            dict(id=1, result=dict(stopReason="end_turn")))
        self.assertIn("Pread / Inspect workspace", text)
        self.assertEqual(status, "end_turn")
        self.assertIn("Tanswer\nN\nTPfake\n", text)
        self.assertEqual(self.writes[-1]["result"]["outcome"]["optionId"], "reject")

    def test_cancellation_needs_confirmation(self):
        cancel = dict(control="cancel", source=bridge.LOCAL)
        status, _ = self.play(True, cancel, dict(id=1, result=dict(stopReason="cancelled")))
        self.assertEqual(status, "cancelled")
        self.assertEqual(self.writes[-1]["method"], "session/cancel")
        status, _ = self.play(False, cancel, dict(id=1, result={}),
            dict(method="turn/completed", params=dict(threadId="session", turn=dict(id="turn", status="interrupted"))))
        self.assertEqual(status, "interrupted")
        self.assertEqual(self.writes[-1]["method"], "turn/interrupt")
        with self.assertRaises(RuntimeError):
            self.play(False, cancel)

    def test_wrong_session_or_changed_login(self):
        with self.assertRaises(RuntimeError):
            self.play(True, dict(id=42, method="session/request_permission", params=dict(sessionId="other")))
        with self.assertRaises(RuntimeError):
            self.play(False, dict(method="account/updated"))

    def test_reload_identity(self):
        c = self.client(False)
        c.args = {}
        c.rpc = lambda *a, **k: {"thread": {"id": "other"}}
        with self.assertRaises(RuntimeError):
            c.open("original")

    def test_cancel_during_preflight_never_starts_turn(self):
        with patch.object(bridge, "Client") as client, patch.object(
            bridge.sys, "argv", ["bridge", "codex", "live"]
        ), patch("builtins.input", side_effect=["start", "send test", "cancel"]), patch.object(bridge, "emit"):
            with self.assertRaisesRegex(RuntimeError, "Cancelled before submission"):
                bridge.main()
            client.return_value.turn.assert_not_called()

    def test_billing_blocks(self):
        with self.assertRaises(RuntimeError):
            bridge.quota({})
        with self.assertRaises(RuntimeError):
            bridge.quota({"credits": {"hasCredits": True}})
        with patch.dict(bridge.os.environ, {"GEMINI_API_KEY": "synthetic"}):
            with self.assertRaises(RuntimeError):
                bridge.guard()

    def test_workspace_project_selection_task_resume_and_standalone_fallback(self):
        import tempfile

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # Standalone fallback when no workspace scripts/ws.py exists.
            standalone_sel = bridge.select_workspace_project(str(root), fallback_cwd=str(root))
            self.assertEqual(standalone_sel["mode"], "standalone")
            self.assertFalse(standalone_sel["live_inference_allowed"])
            standalone_task = bridge.resume_workspace_task(str(root), "SWB-004", fallback_cwd=str(root))
            self.assertEqual(standalone_task["mode"], "standalone")
            self.assertEqual(standalone_task["action"], "standalone-session")

            # Synthetic workspace CLI returning schema 1 context and handoff.
            (root / "scripts").mkdir()
            (root / "scripts" / "ws.py").write_text(
                "import json, sys\n"
                "args = sys.argv[1:]\n"
                "if 'context' in args:\n"
                "    print(json.dumps({'schema': 1, 'ok': True, 'code': 0, 'data': {'projects': ['repo/switchboard', 'repo/agentdash']}, 'error': None}))\n"
                "elif 'handoff' in args and 'SWB-004' in args:\n"
                "    print(json.dumps({'schema': 1, 'ok': True, 'code': 0, 'data': {'id': 'SWB-004', 'stage': 'ready', 'group': 'review-needed', 'repository': 'repo/switchboard', 'revision': 'a'*40, 'pending_approval': 'Confirm live call gate', 'warnings': [], 'next': 'Test synthetic discovery'}, 'error': None}))\n"
                "else:\n"
                "    print(json.dumps({'schema': 2, 'ok': True, 'code': 0, 'data': {}, 'error': None}))\n",
                encoding="utf8",
            )
            sel = bridge.select_workspace_project(str(root), "switchboard")
            self.assertEqual(sel["mode"], "workspace")
            self.assertTrue(sel["supported"])
            self.assertEqual(sel["project"], "repo/switchboard")
            self.assertFalse(sel["live_inference_allowed"])

            resumed = bridge.resume_workspace_task(str(root), "SWB-004")
            self.assertEqual(resumed["mode"], "workspace")
            self.assertTrue(resumed["supported"])
            self.assertTrue(resumed["blocked"])
            self.assertEqual(resumed["action"], "present-gate")
            self.assertEqual(resumed["pending_approval"], "Confirm live call gate")
            self.assertFalse(resumed["live_inference_allowed"])

            # Unknown schema fails closed.
            bad = bridge.resume_workspace_task(str(root), "P9-999")
            self.assertFalse(bad["supported"])
            self.assertEqual(bad["action"], "stop-unsupported-schema")


if __name__ == "__main__":
    unittest.main()
