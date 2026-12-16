---
read_when: changing parser depth, template expressions, unit pairing, scoring or explain output
paths:
  - crates/core/src/language.rs
  - crates/core/src/languages/**
  - crates/core/src/cognitive.rs
  - crates/core/src/baseline.rs
  - crates/core/src/scan.rs
  - crates/core/src/explain.rs
  - crates/cli/src/explain.rs
  - crates/cli/tests/explain.rs
  - tests/fixtures/**
---

# Measurement and explanation

- Omit only units that exceed the depth limit. Retain their spans and ownership so a nested callback cannot pair with an unrelated top-level callback. Index owners once to avoid quadratic scans.
  _Session review · 2026-11-25_ · [PR #62](https://github.com/pickforge/talanton/pull/62) · [PR #92](https://github.com/pickforge/talanton/pull/92) · _Enforced:_ review
- Parse Svelte template text in its actual role, including defaults in bindings and spread attributes. Exclude synthetic wrapper levels and offsets from depth and trace positions.
  _Session review · [PR #62](https://github.com/pickforge/talanton/pull/62) · 2026-11-25_ · _Enforced:_ review
- Place each cognitive increment on its operator or keyword. Split operands across lines to check logical assignments, sequences and alternatives.
  _Session review · [PR #68](https://github.com/pickforge/talanton/pull/68) · 2026-11-26_ · _Enforced:_ review
- Order same-line units by byte offset. Prefer units starting on the requested line, then the innermost span. Account for omitted units and exclude script and style lines from Svelte template selection.
  _Session review · [PR #68](https://github.com/pickforge/talanton/pull/68) · 2026-11-26_ · _Enforced:_ review
- Keep measured units available to `explain` in an unverified file. Send warnings to stderr. Return valid JSON even when no unit exceeds the limit.
  _Session review · [PR #68](https://github.com/pickforge/talanton/pull/68) · 2026-11-26_ · _Enforced:_ review
