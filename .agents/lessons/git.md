---
read_when: changing path matching, diff parsing, session gates or config lookup
paths:
  - crates/core/src/diff.rs
  - crates/core/src/scan.rs
  - crates/core/src/config.rs
  - crates/cli/src/hooks.rs
  - crates/cli/src/session.rs
  - crates/cli/tests/session.rs
---

# Git and hooks

- Resolve existing directories and regular files to their physical spelling. Preserve a file symlink's own name for Git matching and grammar selection. Test explicit and directory scans through aliases, including Windows short names.
  _Session review · [PR #58](https://github.com/pickforge/talanton/pull/58) · 2026-11-25_ · _Enforced:_ review
- Convert separators on the whole Git path before building a path buffer. On Windows, appending a component like `a:b.js` can drop its parent directory.
  _Session review · 2026-11-25_ · [PR #95](https://github.com/pickforge/talanton/pull/95) · _Enforced:_ review
- Consume hunk bodies by old and new line counts. A source addition can look like a `+++` header. Decode quoted paths and preserve embedded newlines.
  _Session review · [PR #70](https://github.com/pickforge/talanton/pull/70) · 2026-11-26_ · _Enforced:_ review
- In session scans, compare recorded regular files with their base even when Git reports no hunks. Check symlink post-images whole, including pure renames. Git compares the link text.
  _Session review · [PR #70](https://github.com/pickforge/talanton/pull/70) · 2026-11-26_ · _Enforced:_ review
- Resolve config from the working directory and each checked file. Compare the parsed config with the base and reuse the same working snapshot throughout the event. Ignored configs can affect a scan.
  _Session review · [PR #70](https://github.com/pickforge/talanton/pull/70) · 2026-11-26_ · _Enforced:_ review
- During a merge, rebase, cherry-pick or revert, record only explicit edits and unmerged paths. Other staged changes may belong to upstream.
  _Session review · [PR #70](https://github.com/pickforge/talanton/pull/70) · 2026-11-26_ · _Enforced:_ review
- On session failure, run the ordinary hook and report the fallback. Preserve unverified warnings on a pass. A failed diagnostic write must leave the gate result intact.
  _Session review · [PR #62](https://github.com/pickforge/talanton/pull/62) · 2026-11-25_ · _Session review · [PR #70](https://github.com/pickforge/talanton/pull/70) · 2026-11-26_ · _Enforced:_ review
