# Switchboard roadmap

## Now - M2

Exercise one native provider at a time on Windows with personal spending
checks, explicit submission, streaming, denial and cancellation. Keep the
mock switcher available. Require real turn evidence before claiming parity.

## M1

Prove that switching between simultaneous mock sessions preserves drafts,
scroll positions and approval ownership. Use the [walkthrough](README.md#getting-started)
to decide whether this improves on separate terminal tabs.

## Proposed M2.5 - Workspace integration and usability

Open a registered project in place. Show its working directory, applicable
instructions and selected shared context. Preserve standalone use without
workspace tooling. Discovery grants no permissions. Verify each provider's
access boundaries before offering single-use approvals.

Test a follow-up turn, compact approval cards and Markdown rendering.
Keep concurrent live sessions for M3.

## Before M3

Revisit M0 account binding, spending controls, independent denial, descendant
cleanup and recovery after restart with native providers. Test each provider alone
before exercising concurrent live execution. Keep live tests outside CI.

## Later

Evaluate native session discovery and lightweight persistence after testing
the workflow. Never store raw provider credentials or duplicate transcripts.

See [the product spec](docs/spec.md) for acceptance walkthroughs, financial authorization and the M2.5 proposal, and [provider evidence](docs/research-2026-12-23-providers.md) for M0 findings.
