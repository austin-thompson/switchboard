# Switchboard (swb)

> **Archived (2026-12-31):** This repository is archived and no longer actively maintained. Its multi-session terminal switching workflow has been superseded by [OpenCode](https://opencode.ai/) with [opencode-quota](https://github.com/slkiser/opencode-quota).

Switchboard is a terminal tool for switching between AI agent sessions. Run without arguments for the simulated session switcher. The demo runs in
memory and never starts an agent. Explicit provider mode runs one native
turn in the current directory. Native runtimes may keep their own history.

## Getting started

Run the simulated demo from the repository root with Rust and Cargo installed.
Cargo may download dependencies on the first build.

```bash
cargo run
```

1. Start typing in **console**. Leave the draft unsent.
2. Watch **atlas** request approval while **tools** finishes in the background.
3. Press Tab, then F4. Check the session and request number before choosing
   **y** to allow once or **n** to deny. Escape dismisses the review.
4. Press Shift-Tab. Your original draft should still be there.
5. Submit it with Enter. Cancel with Ctrl-C and watch the other sessions.
6. Narrow the terminal below 78 columns. Tab still switches sessions and the
   header still identifies pending requests by number.

## Keys

| Key | Action |
| --- | --- |
| F1 / Esc | Open help / close a panel |
| Tab / Shift-Tab | Next / previous session |
| F2 | Toggle sidebar |
| F3 / F6 | New Codex / Antigravity session |
| F4 | Review the focused request |
| F5 | Cycle the focused model between turns |
| Enter / Alt-Enter | Send / append a newline |
| Page Up / Page Down / End | Scroll history / follow latest |
| Ctrl-C | Cancel the focused turn |
| Ctrl-Q | Quit, with confirmation while work is active |

Ordinary prompts run a scripted approval scenario. Send `/quick` to finish
without approval or `/error` to simulate a disconnect. A new prompt retries.
There are up to 12 sessions, 64 history entries per session and 2048 bytes
per draft. Editing is append and backspace only. Quitting discards everything.

## M2 Windows preview

Use Python 3.10+ on PATH. Cargo embeds the standard-library bridge into
the executable. It checks the M0 runtime versions (Codex 0.180.0 and
Antigravity 1.6.3) and blocks if API-key/endpoint override environment
variables are set or if Codex quota usage is at or above 95%. Only the
selected provider needs to be installed.

From Git Bash in the Switchboard repository, check both without inference,
then open one provider in a disposable folder.

```bash
cargo build
swb="$PWD/target/debug/swb.exe"
"$swb" doctor
trial=$(mktemp -d) && (cd "$trial" && "$swb" --provider codex)
```

Use `--provider agy` for Antigravity or `doctor agy` to check it alone.
Type one prompt and press Enter to review. Esc returns to editing.
**F8 sends a real prompt and can use subscription quota.** Only confirm
after checking the intended personal login, remaining quota, disabled
automatic reload, no paid fallback or spendable Codex credits, and
Antigravity Use AI Credits off. Skip the turn if anything is uncertain.
Login and quota checks cannot enforce those settings throughout the turn.
The Google account check relies on native CLI status and shared ACP login.

Native tool rules apply. Already permitted operations can run without a
prompt. Codex uses read-only sandboxing. Antigravity uses its own rules.
Use D to deny a permission request. Grants are disabled in this preview.
Ctrl-C requests cancellation. Wait for the native result before Ctrl-Q
disconnects. Disconnecting cannot undo completed work or confirm remote
cancellation. Use Page Up and Page Down for output. Launch again for a new
session. Live model selection and recovery across restarts remain open.

## Verify

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
python -B src/test_bridge.py
```

`src/test_bridge.py` also verifies that `src/bridge.py` uses Python standard-library imports only against root `debt.json`.

### Local build refresh

On a clean checkout at the reviewed revision with the approved Rust toolchain and cached dependencies, refresh stale debug or release builds inside the ignored `target/` directory, run offline checks, and smoke-test without live provider calls:

```bash
cargo build --frozen
cargo build --release --frozen
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
./target/debug/swb.exe --help
```

On macOS and Linux, invoke `./target/debug/swb --help`. Skip live provider calls during refresh checks.

See the [roadmap](ROADMAP.md) for active milestones, the [product spec](docs/spec.md) for design boundaries and [provider evidence](docs/research-2026-12-23-providers.md) for M0 checks.

The Google quota check confirms a usage display is present. Verify remaining
quota yourself. Forced termination can leave native work running. Check
the native client before retrying an interrupted session.

## License

Licensed under the [MIT License](LICENSE).
