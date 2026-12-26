# Switchboard personal feasibility gate

> Chronological log: the summary below reflects the initial unauthenticated review; see the bottom sections for later authorized Windows trials.

The [revised personal policy](spec.md#financial-authorization) permits explicitly reviewed settings and authorized purchased credits. The stricter included-only findings below remain relevant to enforcement claims.

Can two native agents support a custom terminal restricted to included subscription usage? Reviewed 2026-12-23. Public distribution requires separate review.

## Answer and confidence

Two credible client interfaces. Zero proven strict billing paths. High confidence in documented interfaces, low confidence in end-to-end behavior. No authenticated trials.

| Claim | Source and access date | Evidence | Limitation |
|---|---|---|---|
| Codex exposes rich client operations | [App Server](https://developers.openai.com/codex/app-server/) 2026-12-23 | Local Windows CLI 0.179.0 generated schemas for account/read, account/rateLimits/read, thread/resume, model/list, item/agentMessage/delta, item/commandExecution/requestApproval and turn/interrupt | Experimental CLI label. Home directory warning. Schema only |
| Codex may consume credits automatically | [Rate card](https://help.openai.com/en/articles/12642688-chatgpt-rate-card-for-plus-pro-and-business) 2026-12-23 | Documented separate from API credits | No included-only turn constraint verified |
| Antigravity supports custom ACP clients, permission requests, cancellation, CLI session resume and model selection | [ACP](https://antigravity.google/docs/ide/extensions/acp/) 2026-12-23 | Documented cached login and alternative key path | No local trial |
| Google exposes overage settings and separate API billing | [Plans](https://antigravity.google/docs/plans/) 2026-12-23 | Documented CLI setting | Effective state and enforcement across ACP turns unverified |
| Claude Code hosting and credential routing have different restrictions | [Anthropic compliance](https://code.claude.com/docs/en/legal-and-compliance) 2026-12-23 | Unmodified binary with end-user login distinguished from third-party subscription routing | Custom harness eligibility unresolved |

## Conflicting evidence and gaps

Authentication and fresh quota snapshots cannot establish what happens mid-turn. No tested cancellation cleanup, comparative UX or upgrade costs. Missing commands on PATH do not establish absence.

## Original recommendation (superseded for personal use)

The original gate required technical exclusion of all alternate billing throughout a turn. The owner clarified that the goal is preventing unintended new charges and asking before using existing purchased credits. Apply the [current policy](spec.md#financial-authorization) independently to each provider. Neither has passed that revised gate yet. Recheck provider behavior and terms at M0 and after material changes.

## Windows discovery on 2026-12-23

Locally inspected without inference or credential access. Codex CLI 0.180.0
advertises login status in login help and warned about home directory discovery.
The earlier schema evidence applies to 0.179.0. Antigravity CLI 1.6.3
advertises acp, usage, models and conversations in top-level help.
Neither result establishes account binding or effective billing.

## M0 decision record, Windows, 2026-12-23

**Hold live execution for both providers.** This update supersedes the earlier
discovery snapshot. The two clients support integration. Neither has a verified
binding between the selected session, billing account and effective spending
controls. Keep both at **Unverified** under the [personal policy](spec.md#financial-authorization).

### Codex 0.180.0

- Locally inspected. Native `codex login status` confirmed ChatGPT login outside
  the sandbox. The sandbox home lookup failed, so treating its exit code as
  signed out would give a false diagnostic.
- Generated fresh [App Server](https://developers.openai.com/codex/app-server/)
  schemas on 2026-12-23. The ChatGPT account variant exposes email, plan type
  and workspace name. These are insufficient as a stable billing key. A routing
  override schema mentions an account ID. Its presence does not prove the
  effective payer. Check effective routing before accepting a remembered grant.
- Schema evidence covers model listing, message deltas, command and file
  approvals, thread listing and resume, turn interruption and completion.
  Rate windows, resets, credits and spend snapshots are observable in the
  protocol. Availability, freshness and reservations across sessions are unknown.
- Documented 2026-12-23. [Configuration](https://developers.openai.com/codex/config-basic/)
  gives CLI overrides priority. Check active profile, trusted project settings,
  user settings and provider endpoint. [Authentication](https://developers.openai.com/codex/auth/)
  can use cached sign-in or provider-specific credentials. Reject unresolved
  proxy, key or workspace overrides even with a successful status check.
- [Credit rules](https://help.openai.com/en/articles/12642688-chatgpt-rate-card-for-plus-pro-and-business)
  reviewed 2026-12-23. Disable automatic reload in Usage & Billing and check
  available credits. Existing credits can still be spent automatically.
  Concurrent consumption can leave a negative balance. Require permission
  before the first exposed turn. If permission is declined and automatic
  spending remains possible, block. A prompt instruction cannot enforce it.

### Antigravity 1.6.3

- Locally inspected. Native `agy login --status` succeeded outside the sandbox.
  `agy usage --json` returned a text response and a usage object, reporting
  zero turns. No top-level billing ID was observed. Do not key consent to
  a conversation ID or parse display text as proof of identity.
- [ACP documentation](https://antigravity.google/docs/ide/extensions/acp/)
  reviewed 2026-12-23 supports editor clients, model selection, streamed
  updates, permission decisions, cancellation and session loading. Native
  CLI help exposes conversation management and resume. Verify discovery
  across clients separately. Existing allow rules may bypass a prompt.
  Cancel should abandon open requests. Descendant cleanup remains untested.
- Google login can represent personal or enterprise access. Reject API keys
  supplied through environment or client metadata and cloud project routing.
  Precedence when multiple methods coexist remains unknown. Check native
  settings and launch environment before connecting.
- [Plans](https://antigravity.google/docs/plans/) reviewed 2026-12-23.
  For eligible Pro and Ultra accounts, inspect Use AI Credits in CLI
  `/config`. Off is the candidate for personal verification. On permits
  automatic use after model quota exhaustion. Verify the selected plan,
  reload arrangements and whether the setting carries into ACP. Mid-turn
  changes, pooled balances and quota update delay are unresolved.

### Review before trials

No common key or endpoint overrides were detected in the six environment
variables checked in the native shell. This excludes neither stored settings
nor a different launch environment. No credentials or raw responses recorded.

Native clients already support resuming work. The proposed benefit is switching
between providers while preserving drafts and routing approvals to the right
session. No comparative usability result yet. Keep using native clients while
checking account binding. Recheck after a provider update or account change.

With separate authorization and a resolved spending path, test each provider
in an isolated disposable directory. Deny a harmless file write and verify no
file appears. Cancel a bounded child process and check both terminal event and
process exit. Resume the same session and verify workspace and account. Then
test concurrent sessions for misrouted approvals and shared quota changes.
No live inference, denial, cancellation, cleanup, resume or concurrency trial ran.

### Native protocol preflight, Windows, 2026-12-23

Owner authorized minimal subscription trials after safeguards pass. No paid
fallback. The following checks sent no prompts and persisted no account IDs.

- Codex 0.180.0, authenticated App Server. Two account reads around a quota
  read returned the same nonempty `workspaceRouting.chatgptAccountId` and
  standard ChatGPT origin. This improves on the schema-only finding above.
  Treat it as a candidate for within-session binding. Cross-account changes
  remain untested. Model listing succeeded. No explicit model provider,
  custom provider map, base URL or profile appeared in the inspected fields.
  The quota snapshot reported no credits available and omitted reload status.
  Verify reload manually and repeat the checks immediately before any turn.
- Antigravity 1.6.3, ACP initialization. The runtime advertised session list
  and load, Google login, API key and enterprise platform methods. None of
  the checked initialization fields identified the active account or route.
  Native login status had an account indicator, without an explicit
  `oauth-personal` marker. Do not infer the active method from the list.
  Confirm the credit setting and establish the effective ACP identity first.

### Authorized Windows trials, 2026-12-23

Supersedes the preflight for these two runs only. Owner confirmed the
spending settings for both native accounts. Personal verification applies
to these trials only. No technical spending guarantee or reusable grant.

One live prompt per provider in separate empty temporary directories.
Each requested a harmless marker write. The client rejected the permission
request and immediately cancelled the turn. Both directories remained empty.

| Runtime | Request and response | Terminal event | Same-connection reload |
| --- | --- | --- | --- |
| Codex 0.180.0 | command execution approval declined | interrupted | thread/resume returned the same ID |
| Antigravity 1.6.3 | session/request_permission answered cancelled | cancelled | session/load succeeded for the original ID |

Codex used read-only sandboxing, manual approval routing, OpenAI provider,
ChatGPT login, matching routing references and available quota in both
windows. No available credits reported. Antigravity used the native cached
login described in [ACP authentication](https://antigravity.google/docs/ide/extensions/acp/)
(checked 2026-12-23). Native identity matched before session creation,
before the prompt and before reload. This is indirect evidence. ACP did
not independently attest the billing account. No common billing environment
overrides detected. Actual ledger charges were not independently audited.

**Recommendation:** review a mock-only prototype with the owner. Keep
unattended execution blocked. Combined denial and interruption do not
isolate denial behavior. No child was launched to test descendant cleanup.
Reload did not establish restart recovery or transcript fidelity. Concurrent
routing, billing changes, native-client comparison and Linux remain open.
