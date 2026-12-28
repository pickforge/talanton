# Principles

Use these to settle a choice between two good options. They cover what is specific to Talanton. Visual choices, including terminal output and installers, follow the [Pickforge design system](https://github.com/pickforge/pickforge-platform/blob/main/design/CATALOGUE.md). `docs/spec.md` stays the contract for behavior.

The order matters. When two conflict, the first one wins.

## 1. A failure of the gate never traps the agent

Choose finishing with a visible warning over blocking on our own error. An agent that cannot stop costs more than one missed check. When session state fails, the check against `HEAD` still runs and can block, up to the retry cap.
Evidence: "State failures" in [Hook sessions](spec.md#hook-sessions), and the `hook.max_blocks` loop guard.
Enforced by: `crates/cli/tests/session.rs`

## 2. Answer only for what this session changed

Choose letting old debt pass over forcing a refactor nobody asked for. A one-line fix in a long legacy function must be able to finish.
Evidence: [#53](https://github.com/pickforge/talanton/issues/53), [#74](https://github.com/pickforge/talanton/issues/74)
Enforced by: `crates/cli/tests/session.rs`

## 3. When a measurement is uncertain, miss a violation before blocking good code

Choose the lenient error over the strict one. People turn off a gate that blocks good code.
Evidence: the undercount accepted in [Widget depth](spec.md#widget-depth). One exception stands today: `unmatched` functions block by default.
Enforced by: review

## 4. Say what was not measured

Choose `UNVERIFIED` with a reason over silence or a guess. Never report an unread file as clean.
Evidence: the exit code rules in [`check`](spec.md#check)
Enforced by: `crates/cli/tests/cli.rs`

## 5. A metric earns its place on the corpus

Choose dropping a promising metric over shipping one without a measured false positive rate.
Evidence: [#57](https://github.com/pickforge/talanton/issues/57) dropped duplication after 73.7% of audited production matches were false positives.
Enforced by: the `corpus` CI job and review

## 6. Measure readability, not policy

Choose leaving a rule to the project's linter over adding it here, even when users ask for it. A single-file syntactic pass cannot judge types or the whole program.
Evidence: [Non-goals](spec.md#non-goals)
Enforced by: review

## 7. The user's machine changes only when asked

Choose a notice over an automatic update, and a preview over a silent edit. Hooks stay offline.
Evidence: [`update`](spec.md#update), [`uninstall`](spec.md#uninstall)
Enforced by: `crates/cli/tests/installers.rs` and the update tests
