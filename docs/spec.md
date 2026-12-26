# Switchboard (`swb`)

**Less switching. More shipping.**

Personal project to build in public. Design agreed 2026-12-23. The Windows preview supports individual live turns. See [provider evidence](research-2026-12-23-providers.md) and the [roadmap](../ROADMAP.md).

## First useful release

Run Codex and Antigravity concurrently across repositories in one terminal. Change focus without changing editing controls, losing drafts or interrupting work. Each conversation belongs to its native runtime.

**Scope rule.** A feature earns a place in v0.1 if it removes a routine reason to leave the terminal or keeps that workflow safe. Keep AgentDash (the companion quota and activity monitor) independent. Public source does not imply support for other people's billing configurations.

## Acceptance walkthrough

1. Start with no providers installed. Open diagnostics. Add either supported runtime independently and inspect its readiness. A broken integration leaves the other usable.
2. Run Codex in one repository and Antigravity in another. Open a second session on the same provider. Warn before overlapping write-capable work in the same workspace.
3. Switch using the collapsible sidebar or keyboard switcher. Collapse the sidebar automatically on narrow terminals. Keep the focused workspace, provider, model and billing assurance visible. Preserve each draft and scroll position.
4. While typing, receive a background approval. Show a pending indicator without stealing focus. Require a deliberate decision bound to the originating session and request. Never redirect input or permissions between agents.
5. Cancel only the focused execution. Distinguish requested from confirmed cancellation. Keep other sessions responsive through a crash, malformed output or a slow consumer.
6. Switch providers by choosing a new or existing conversation. Transfer no context automatically. Resume native sessions where supported, including those started outside Switchboard.
7. Exit with work running. Warn, supervise shutdown of owned processes, report uncertain cleanup and restore the terminal. Never imply that cancellation reversed completed changes.

## Interaction and session boundaries

Start with a Switchboard keyboard layout inspired by Codex. Map input to actions independently of the selected provider. Proposed entry points are `swb`, `swb --provider codex`, `swb --provider agy` and `swb doctor`. Start with `/provider`, `/model`, `/new`, `/sessions`, `/usage`, `/status`, `/help` and `/exit`. Expose provider-specific capabilities when available. Explain missing capabilities without silently switching targets.

Keep selection, running work and native connections independent. Each session owns its workspace, provider, account reference, native ID, model, draft, scroll position, pending approvals and unread activity. Switching focus never submits a draft. Before resuming, check the workspace and account against the native session. Record lightweight references only. Closing Switchboard ends supervised execution. Detached jobs, agent coordination and headless execution are outside v0.1.

## Native trust boundaries

- Discover optional runtimes in the current environment. Show the resolved executable and version. Use supported native sign-in and status interfaces. Never install, update or authenticate silently.
- Check effective settings and inherited billing overrides. Use explicit arguments. Treat repository content, tool output and terminal escapes as untrusted. Render approval controls separately from streamed text.
- Preserve native sandbox and permission rules. Billing consent never grants tool permissions. Reject stale or unknown approval requests and stop affected work if permission semantics cannot be preserved.
- Never automatically commit, stash, reset or revert workspace changes. No telemetry by default. Exclude credentials, prompt contents and raw provider payloads from diagnostics and fixtures.

## Financial authorization

Allow included usage. Ask before consuming purchased credits, before the first turn if automatic consumption cannot be intercepted. Bind remembered permission to the provider and billing account. New charges require deliberate authorization. No automatic paid fallback or metered execution in v0.1.

| Assurance shown | Decision |
|---|---|
| Enforced | Allow within a supported, verified spending boundary |
| Personally verified | Allow only after the user checks applicable provider settings and explicitly accepts reliance on them |
| Unverified | Block and identify missing evidence |

Personal verification covers settings the user can inspect but the client cannot independently enforce. Explain what may change outside Switchboard. Block unknown account identity, unresolved billing paths, known unsafe settings and conflicts with credit preferences. Acknowledgement alone cannot clear these blocks.

Record a non-secret account reference, authentication mode, runtime configuration reference, accepted scope and review date. Recheck before execution. Invalidate on account or authentication changes, relevant configuration or billing behavior changes, conflicting credentials or expiry. A 30-day expiry is proposed for testing. Never collect tokens or copy native credential stores.

### Billing follow-up

- [x] During M0, document each provider's effective billing paths, user-visible controls and gaps, including mid-turn credit consumption and automatic reload (initial findings recorded in [provider evidence](research-2026-12-23-providers.md); leave execution disabled if neither assurance level is attainable).
- [ ] Before v0.1, test changed accounts, expired reviews, unsafe overrides and concurrent sessions sharing a balance. Confirm that a stale approval cannot authorize a different account.
- [ ] At each material provider update, check for supported machine-readable controls. Replace manual checks where possible and record remaining gaps in the provider notes.
- [ ] Before public distribution or metered support, reassess whether personal verification should remain available, its expiry and default behavior. Document the decision and distinguish enforced limits from estimates.

## Feature checklist by estimated difficulty

Reprioritize from daily use. Difficulty estimates do not override safety requirements.

- [ ] Lower — Multiline editing and prompt history
- [ ] Lower — Provider and model selection
- [ ] Lower — Status and command help
- [ ] Moderate — Streaming Markdown, code blocks and scrollback
- [ ] Moderate — Session browser, keyboard switcher and native resume
- [ ] Moderate — Startup checks and actionable diagnostics
- [ ] Moderate — Quota freshness and advisory warnings
- [ ] Higher — Concurrent sessions with bounded output and independent cancellation
- [ ] Higher — Approval isolation under simultaneous requests
- [ ] Higher — Financial checks and invalidation on account changes
- [ ] Higher — Owned process cleanup and terminal recovery

Later candidates by estimated difficulty include copy actions and titles (lower), search, file completion and notifications (moderate), attachments, advanced diffs and split panes (higher).

Show usage source, observation time, stale or unknown state and applicable reset window. Avoid counting shared quota twice. Warn at 10% remaining and at a configurable reserve of 5% of total capacity. Missing quota alone never blocks authorized work. Neither threshold authorizes spending or triggers switching.

## M2.5 workspace integration proposal

**First outcome.** Open a registered project from the workspace or its clone, see which instructions apply, and complete a conversation there without moving to a temporary directory. Keep standalone use available everywhere.

**Evidence.** In the owner's Windows tests, Codex answered in the workspace playground. Antigravity requested a read of the shared collaboration preferences outside that playground. In a separate temporary directory it answered successfully. Parent instruction discovery is a plausible explanation. The screenshots do not establish which rule triggered the read or whether denying it would have blocked completion.

### Discovery and context

1. Detect a candidate ancestor workspace from an optional parent workspace's `config/repos.yaml`. Show the resolved root and selected project. Discovery alone grants no trust. Keep the selected clone as the provider working directory.
2. Offer workspace mode and a standalone choice. Never run a discovered script automatically. Use trusted `ws --json` workspace CLI commands for context, handoffs and diagnostics where available. Keep task selection explicit. Do not import every task or assume that a registry entry establishes task ownership.
3. Show workspace and project instructions separately. Respect native instruction discovery and avoid duplicating imported guidance. Preview selected shared references before sending content to a provider. Keep task updates and handoff writes outside the first increment.
4. If discovery is ambiguous, paths escape the approved root, the registry is invalid or `ws` is missing, explain the limitation and preserve standalone operation. Standalone mode cannot suppress a runtime's own parent instruction discovery.

### Proposed access boundaries

| Resource | Behavior |
| --- | --- |
| Selected clone | Retain native sandbox, project instructions and tool approvals |
| Shared guidance, selected planning and task files | Offer specific reads after review. No blanket access to the parent tree |
| Shared writes | Require separate explicit approval |
| Private storage, credentials and other clones | Exclude from automatic context and grants |

These are product goals. A context filter cannot constrain tools the runtime already permits. Verify each provider's actual controls independently. If scoped access cannot be enforced, disclose that limit and keep native prompts. Never widen the working directory to silence a request. Bind any future **Allow once** decision to one provider, session, request, operation and resolved target. Reject stale or ambiguous requests.

### Acceptance before M3

- Repeat the same task from a workspace root, a registered clone and an unrelated folder. Confirm that the displayed and actual working directories agree.
- Exercise a shared read, denial, a symlink or junction escape, an unrelated clone and missing workspace tooling using synthetic fixtures. Confirm no unintended context is sent.
- Review compact permission cards, Markdown rendering and a follow-up turn in the same native conversation. Recheck billing before each turn. Keep simultaneous live execution for M3.

## Engineering sequence

See the [roadmap](../ROADMAP.md) for current milestones and open M0 checks. The sequence below records the original plan.

1. Finish M0 for both providers. Validate supported integration, account identity, billing, approvals, cancellation and resume. Separate schema evidence from authenticated trials. Obtain authorization before inference. Review blockers before changing scope.
2. Prototype concurrent mock sessions in one Rust package. Start with Ratatui, Crossterm and Tokio. Separate keyboard actions, session focus, execution state and process ownership. Bound output per session.
3. Exercise Codex App Server and Antigravity ACP separately, then together. Test Windows 11 with Git Bash first and Linux including WSL. Discover native runtimes within the launch environment. Defer cross-environment process bridging.
4. Refine through daily use. Store lightweight workspace and native session references. Avoid transcript duplication. Verify the walkthrough on Windows and Linux before declaring v0.1 complete.

## Later, subject to demonstrated use

Start with manually selected self-hosted chat through a separate model backend. Evaluate tool-capable local agents separately. Consider interaction profiles, macOS and Claude Code when supported. Reuse the chat workflow for OpenRouter or direct APIs only after spending controls are designed.

Manual handoffs precede assisted routing. Automatic failover is optional and requires destination-specific authorization and side-effect reconciliation. Scheduling, distributed workers and infrastructure management stay outside Switchboard.
