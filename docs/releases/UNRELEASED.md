# Unreleased

Run `talanton setup` to configure Claude Code, Codex, Cursor, Grok, Pi, OMP, or OpenCode 2.
Preview changes with `talanton setup --all --dry-run`. The binary includes the adapters.

Preview removal with `talanton uninstall --dry-run`. The standalone installers record
the files they manage. Updates refresh both commands. Uninstall keeps personal data,
edited plugins and unrelated hooks. Legacy npm packages require explicit migration.

# Pickforge Talanton 0.7.0

PickCheck adopts Pickforge Studio Brand v3 ("Marble and Ember") and becomes
**Pickforge Talanton** (`talanton`). This release adds standalone native installers,
hardened signed self-updates, eight new languages, and compatibility aliases for existing
`pickcheck` installs.

## Changes

- Athena with an orange check mark now appears on release pages, app icons, browser tabs and social cards.

- Adopted Pickforge Studio Brand v3 (frameless `#0A0A0B` monograph plates with outlined
  typography, 1-bit Bayer 4×4 Athena bust and portrait seals, and the studio colophon footer)
  and renamed the product to **Pickforge Talanton** (`pickforge-talanton` /
  `pickforge-talanton-core`, primary binary `talanton`, SARIF rule IDs
  `talanton/<metric>`).
- Preserved backward compatibility across the rename without silent data migration:
  `pickcheck` alias (kept at least 6 months and through `0.x` until `v1.0.0`; silent on
  `hook`, JSON, SARIF, and non-TTY), `.talanton.json` with read-only `.pickcheck.json`
  fallback, `~/.pickforge/talanton/` with untouched `~/.pickforge/pickcheck/` fallback,
  `TALANTON_*` / `PICKCHECK_*` environment variables, and dual-feed release archives so
  existing `pickcheck update` installs upgrade directly.
- Added standalone native installers (`scripts/install.sh` in POSIX `sh` for Linux/macOS
  and `scripts/install.ps1` in PowerShell for Windows) requiring no Node.js and no `sudo`,
  with manifest expiry, SHA-256, and `minisign` checks, plus `rust-linux-arm64` CI coverage
  (#109).
- Hardened `talanton update` (#86): signed `expires` timestamp on `update.json` (90-day
  window plus monthly `.github/workflows/refresh-update-manifest.yml`), 5-second timeout on
  `--version` probes, Windows `.prev` preservation on rollback, Unix `.prev` copy-fallback
  setuid/setgid stripping, and bounded lock wait on concurrent update notices.
- Added Shell (`.sh`, `.bash`) via `tree-sitter-bash` 0.25.1: function definitions
  (including attached redirects and heredocs), `if`/`elif`/`else`, loops (`for`, `select`,
  C-style `for`, `while`, `until`), `case` arms (excluding bare `*` wildcards), arithmetic
  ternaries, command lists (`&&`, `||`), and test/arithmetic boolean expressions (`&&`,
  `||`, `-a`, `-o`), with `languages.shell.limits` overrides (#55).
- Added Kotlin (`.kt`, `.kts`) via `tree-sitter-kotlin-sg` 0.4.1: functions, methods,
  secondary constructors, `init` blocks, getters/setters, lambdas, `if`/`else if`/`else`,
  `for`/`while`/`do-while`, `when` arms (including Kotlin 2.1 guards, excluding `else`),
  `try`/`catch`, labeled `break@`/`continue@`, and `&&`/`||`/`?:` (Elvis) sequences, with
  `languages.kotlin.limits` overrides (#55).
- Added Swift (`.swift`) via `tree-sitter-swift` 0.7.4: functions, methods,
  `init`/`deinit`, computed properties/accessors, `willSet`/`didSet` observers, closures,
  `if`/`else if`/`else`, `guard`, `for`/`while`/`repeat-while`, `switch` cases (excluding
  `default`), `do`/`catch`, ternaries, labeled `break`/`continue`, and `&&`/`||`/`??`
  sequences, with `languages.swift.limits` overrides (#55).
- Added Java (`.java`) via `tree-sitter-java` 0.23.5: concrete methods, constructors,
  record compact constructors, `static` initializers, lambdas, `if`/`else if`/`else`,
  `for`/enhanced `for`, `while`/`do-while`, `switch` statements and expressions (excluding
  `default`), `try`/`try`-with-resources/`catch`, ternaries, labeled `break`/`continue`,
  and `&&`/`||` sequences, with `languages.java.limits` overrides (#55).
- Added C# (`.cs`) via `tree-sitter-c-sharp` 0.24.0: concrete methods, constructors,
  destructors, operators, local functions, property/indexer accessors and expression-bodied
  members, lambdas, anonymous methods, `if`/`else if`/`else`, `for`/`foreach`/`while`/`do`,
  `switch` statements and expressions (excluding `default` and unguarded `_`),
  `try`/`catch`, ternaries, `goto`, and `&&`/`||`/`??`/`??=` sequences, with
  `languages.csharp.limits` overrides (#55).
- Added C (`.c`) and C++ (`.cc`, `.cpp`, `.cxx`, `.h`, `.hh`, `.hpp`, `.hxx`) via
  `tree-sitter-c` 0.24.2 and `tree-sitter-cpp` 0.23.4: functions, inline and out-of-line
  C++ methods/destructors/operators, lambdas, `if`/`else if`/`else`, `for`/range-`for`/
  `while`/`do`, `switch` `case` labels (excluding `default`), `try`/`catch`, ternaries,
  `goto`, and `&&`/`||` (plus C++ `and`/`or`) sequences, with `languages.c.limits` and
  `languages.cpp.limits` overrides (#55).
- Added Ruby (`.rb`) via `tree-sitter-ruby` 0.23.1: methods, singleton methods, stabby
  lambdas (`->`), `if`/`elsif`/`else`/`unless`, postfix `if`/`unless`/`while`/`until`/
  `rescue` modifiers, `for`/`while`/`until`, `case`/`when` and `case`/`in` pattern matching
  (excluding `else`), `begin`/`rescue`, ternaries, and `&&`/`||`/`and`/`or`/`&&=`/`||=`
  sequences, with `languages.ruby.limits` overrides (#55).
- Added PHP (`.php`) via `tree-sitter-php` 0.25.2: functions, concrete methods, anonymous
  and arrow functions, `if`/`elseif`/`else if`/`else`, `for`/`foreach`/`while`/`do`,
  `switch` cases and PHP 8 `match` arms (excluding `default`), `try`/`catch`, ternaries and
  Elvis `?:`, `goto`, and `&&`/`||`/`and`/`or`/`??`/`??=` sequences, with
  `languages.php.limits` overrides (#55).

## Validation

- <What was actually run, and where its evidence lives. Nothing aspirational.>

## Known limits

- On Unix, POSIX extended ACLs on the old binary are not preserved across `talanton update`
  atomic replacement (owner, group, and permission bits are preserved without
  setuid/setgid).
- In `tree-sitter-bash` 0.25.1, bare `for`, `while`, `until`, and `case` function bodies
  without enclosing `{ ... }` or `( ... )` do not produce a `function_definition` node and
  are not measured, and single `=` inside test expressions has lower precedence than
  `&&`/`||`/`-a`/`-o` (#55).
