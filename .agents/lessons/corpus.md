---
read_when: changing corpus acquisition, measurement or robustness tests
paths:
  - scripts/fetch-corpus.sh
  - crates/core/tests/corpus.rs
  - crates/core/tests/robustness.rs
  - tests/corpus/**
---

# Corpus and robustness

- Validate the full manifest before changing any checkout. Replace only directories the fetch script marked and owns. Reject symlinks and verify the pinned commit, index flags, tree and empty submodule directories before reuse.
  _Session review · [PR #61](https://github.com/pickforge/talanton/pull/61) · 2026-11-25_ · _Enforced:_ review
- Clear inherited Git redirects and config before the first Git command. Resolve corpus paths from the workspace root. Ignore comment-only parent rules, including a leading byte order mark.
  _Session review · [PR #61](https://github.com/pickforge/talanton/pull/61) · 2026-11-26_ · _Enforced:_ review
- Set the measurement environment on the child command. Other tests share the parent process.
  _Session review · [PR #61](https://github.com/pickforge/talanton/pull/61) · 2026-11-25_ · _Enforced:_ corpus-child-env
- Count files with zero functions. Include unit identity and position in the digest so swapping two callbacks' scores changes it. Reject incomplete measurements before updating the snapshot. Compare parsed snapshots across line endings.
  _Session review · [PR #61](https://github.com/pickforge/talanton/pull/61) · 2026-11-25_ · _Enforced:_ review
- Bound each robustness fixture with a deadline. Wait for the result with a timeout before joining the worker, or a stalled parser can hang the suite.
  _Session review · [PR #61](https://github.com/pickforge/talanton/pull/61) · 2026-11-25_ · _Enforced:_ review
