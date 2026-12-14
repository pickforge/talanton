<p align="center">
  <img src="docs/assets/branding/talanton-lockup-horizontal.svg" alt="Pickforge Talanton: complexity gate for coding agents" width="100%">
</p>

# Pickforge Talanton

A local complexity gate for coding agents. **Talanton** measures every function an agent
changes with tree-sitter across JavaScript, TypeScript, TSX, Svelte, Dart, Rust,
Python, Go, Shell, Kotlin, Swift, Java, C#, C, C++, Ruby, and PHP, without external
linters. Its hooks block completion while any changed function exceeds configured limits,
up to a retry cap.

Pickforge Talanton is part of [Pickforge Studio](https://pickforge.dev).

Pickforge Talanton was formerly named **PickCheck** (and before 0.3.0, `complexity-gate`).
The `pickcheck` CLI alias, `.pickcheck.json` fallback, and `~/.pickforge/pickcheck/` state
directory remain supported during the `0.x` compatibility window. See
[Renamed from PickCheck](#renamed-from-pickcheck).

## Install

To have your coding agent run the setup, send it the
[AI installation guide](INSTALL_WITH_AGENT.md). It directs the agent to install the
binary, pick integrations, configure hooks and plugins, update agent instructions, and
verify the install.

### Standalone native installer (no Node.js, no `sudo`)

**Linux and macOS:**

```sh
curl -fsSL https://pickforge.dev/talanton/install.sh | sh
```

**Windows (PowerShell):**

```powershell
irm https://pickforge.dev/talanton/install.ps1 | iex
```

Both installers fetch `update.json` and `update.json.minisig` over HTTPS, check manifest
expiry (or exact version match when `--version` / `-Version` / `TALANTON_VERSION` is set),
verify the downloaded archive's byte size, SHA-256 checksum, and `--version` output, and
install both `talanton` and the `pickcheck` compatibility alias into a user-writable
directory (`~/.local/bin` on Unix, `%LOCALAPPDATA%\Pickforge\Talanton\bin` on Windows).

When `minisign` is on `PATH`, the installers verify `update.json.minisig` against the
built-in Ed25519 public key. When `minisign` is absent, they warn and fall back to HTTPS
manifest, byte-size, and SHA-256 verification. Set `TALANTON_REQUIRE_SIGNATURE=1` (or pass
`--require-signature` on Unix / `-RequireSignature` on Windows) to require `minisign` and
fail if it is missing. Once installed, `talanton update` verifies Ed25519 signatures
natively without `minisign`.

### Set up your agents

Check `talanton setup --help` first. Version 0.7.0 predates this command.
To try it before release, run `cargo build --locked -p pickforge-talanton` in this
checkout and put its `target/debug` directory first on your agent's `PATH`.

Choose Claude Code, Codex, Cursor, Grok, Pi, OMP, or OpenCode 2 in the terminal:

```sh
talanton setup
```

To preview the files for all seven agents, run `talanton setup --all --dry-run`.
Run `talanton setup --all` to apply the plan. For a subset, use
`talanton setup --harness claude,codex`. Restart the selected agents with
`talanton` on their `PATH`. See [hook locations and behavior](docs/hooks.md).

### Self-update and building from source

Run `talanton update --check` to check now. Run `talanton update` to upgrade.
Release builds check at most once a day during normal use and never upgrade automatically.
Hooks stay offline. The installer records each executable and its backup so the updater
can refresh both commands without replacing unrelated files.

To install the binary by hand, download your platform archive from
[GitHub Releases](https://github.com/pickforge/talanton/releases), verify its checksum,
and put `talanton` on `PATH`. To build from source:

```sh
cargo install --git https://github.com/pickforge/talanton --package pickforge-talanton --locked
```

To bring an older standalone install under installer management, review both commands
and their backups. Run the downloaded installer with `--migrate` or `-Migrate` on Windows.
This moves the old regular files into a separate `talanton-originals.*` directory
before installing. Keep that directory until you have verified the new commands.
Symlinks still block installation. Use a different directory for a package-managed copy.

### Migrate an old npm installation

Install the native release in an empty directory. Set `TALANTON_BIN_DIR` if the default
directory contains an old launcher. Verify the new executable by its full path.
Check which copy runs with `command -v talanton` or `Get-Command talanton` on Windows.
Only then remove the old global package with its original package manager.
For example, use `npm uninstall -g @pickforge/pickcheck` only if you installed that package.
Review any old agent plugins before enabling their replacements. Talanton never runs npm.

### Uninstall

Version 0.7.0 predates this command. Preview with `talanton uninstall --dry-run`.
Run `talanton uninstall` to confirm, or use `--yes` in a script.
Use the same directory overrides as setup. Passing `--home` removes only that home's
integrations and keeps the installed commands.
Talanton removes only recorded binaries, backups and unchanged integrations.
It keeps modified plugins, unrelated hooks, project files, session data and PATH settings.
Review any remaining custom hooks that still invoke Talanton.

## Quickstart

```sh
talanton check src                             # check a directory
talanton check --changed                       # only functions touched by the Git diff
talanton check --changed --verbose src/auth.ts # details for one failing file
talanton check --base origin/main              # everything since the branch forked
talanton check --base origin/main --fail-on new,worsened,unmatched  # fail only on new or worse debt
talanton check --format json .                 # machine-readable report
talanton check --format sarif --base origin/main  # SARIF 2.1.0 for GitHub Code Scanning
talanton explain src/auth.ts:42                # where one function's cognitive score comes from
talanton tests --base origin/main              # test lines per source line, against the merge base
talanton doctor --coverage                     # config chain, grammars, unclassified syntax
```

`check` exits `0` when clean, `1` on violations, and `2` on usage or runtime errors.
Unsupported extensions report as `UNVERIFIED` without failing.

- `--changed` prints a summary capped at 20 paths and requires a Git repository with `HEAD`.
- `--base <ref>` diffs from the merge base of `<ref>` and `HEAD`, matching a pull request diff.
  Each violation is compared against the base and labeled `new`, `worsened`, `unmatched`,
  `improved`, or `unchanged`. `--fail-on` selects which statuses fail; others print as `WARN`.
- Use the printed `DETAILS` command to inspect one failing file.
- Explicit paths print detailed output by default; pass `--summary` for compact output.

### GitHub Action

Run the pull request gate in GitHub Actions and upload inline annotations to Code Scanning:

```yaml
name: Pickforge Talanton

on:
  pull_request:

permissions:
  actions: read
  contents: read
  security-events: write

jobs:
  complexity:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - uses: pickforge/pickcheck@v0.6.0
```

`fetch-depth: 0` is required so Git can resolve the pull request merge base.
The action installs a pinned, SHA-256-verified release binary, runs
`talanton check --base <pr-base> --fail-on new,worsened,unmatched --format sarif`,
uploads the SARIF 2.1.0 file, and exits with Talanton's exit code. Set
`upload-sarif: 'false'` to generate the SARIF file without uploading to Code Scanning.

### Hooks

Hooks check edited files during a turn and can block completion while changed functions
exceed limits. `talanton setup` configures JSON hooks for Claude Code, Codex, Cursor, and
Grok. It installs local extensions for Pi and OMP and a local plugin for OpenCode.

A Stop event blocks at most `hook.max_blocks` times in a row (default `3`). Hooks compare
session edits against the commit where the session began, so committing mid-session does
not hide a change. Only `new`, `worsened`, and `unmatched` violations block by default
(`hook.fail_on`). See [`docs/hooks.md`](docs/hooks.md) for field mappings and limits.

<p align="center">
  <img src="docs/assets/branding/talanton-stop-hook-mock.svg" alt="Pickforge Talanton: Stop hook diptych showing Athena and annotated cognitive complexity trace" width="100%">
</p>

### Test budget

Coding agents add tests faster than production code. `talanton tests` counts non-blank
lines in test files (`tests.patterns`) and other supported source files, then reports their
ratio.

Set `"tests": {"budget": {"max_ratio": 1.5}}` in `.talanton.json` to exit `1` when test
lines exceed 1.5 per source line. With `--base <ref>`, it also measures the merge base and
reports `new`, `worsened`, `improved`, or `unchanged`; `--fail-on` selects failing statuses,
matching `check`. Counting is per file, so inline Rust unit tests count as source. This
metric measures size only, not test quality.

## CLI reference

| Command | Does |
|---|---|
| `talanton check [paths]` | Measures functions in files and directories. `--changed` and `--base <ref>` restrict checks to a Git diff. |
| `talanton explain <file>[:<line>]` | Lists each line that contributes to a function's cognitive score. |
| `talanton tests [path]` | Counts test lines against source lines and enforces `tests.budget.max_ratio`. |
| `talanton hook claude\|codex\|cursor\|grok` | Runs as a native harness hook, reading the event JSON from stdin. |
| `talanton init` | Writes the effective config to `.talanton.json` in the current directory; refuses to overwrite an existing file. |
| `talanton doctor` | Prints the config chain and loaded grammars; `--coverage` lists unclassified syntax kinds. |
| `talanton update` | Installs the latest release after checking its signature and expiry; `--check` only reports. Talanton never updates automatically. |
| `talanton uninstall` | Preview with `--dry-run`. Confirm at the prompt or pass `--yes` in a script. |
| `talanton setup` | Choose agents, preview changes with `--dry-run`, or configure every agent with `--all`. |

## Metrics

Each function is measured independently. A violation occurs when `value > limit`.

| Metric | Measures | Default limit |
|---|---|---|
| `cognitive` | Cognitive complexity: control-flow breaks weighted by nesting | 15 |
| `complexity` | Cyclomatic complexity: 1 + decision points | off (`null`) |
| `depth` | Deepest control-flow nesting | 4 |
| `lines` | Significant lines, excluding blanks and comments | 100 |
| `params` | Declared parameters | 6 |
| `bool_ops` | Short-circuit operators in one expression | 3 |
| `widget_depth` | Dart `build` methods: nested widget constructors | 7 |

A `null` limit disables that check. Set `"complexity": 15` in `limits` to re-enable the
cyclomatic gate. Test files are exempt from `lines` only. Per-language counting rules live
in [`docs/spec.md`](docs/spec.md).

## Renamed from PickCheck

PickCheck became **Pickforge Talanton**. Existing installs keep working with no silent data
migration:

| Surface | Previous (`PickCheck`) | New (`Pickforge Talanton`) | Compatibility |
|---|---|---|---|
| Binary | `pickcheck` | `talanton` | `pickcheck` alias kept at least 6 months and through `0.x` until `v1.0.0` (silent on `hook`, JSON, SARIF, and non-TTY) |
| Standalone installer | none | `curl -fsSL https://pickforge.dev/talanton/install.sh \| sh` / `irm https://pickforge.dev/talanton/install.ps1 \| iex` | Installs both `talanton` and `pickcheck` |
| Agent setup | `pickcheck-install` | `talanton setup` | Existing PickCheck hook commands still work. |
| Cargo packages | `pickcheck`, `pickcheck-core` | `pickforge-talanton`, `pickforge-talanton-core` | Updated on release |
| Repo config | `.pickcheck.json` | `.talanton.json` | `.pickcheck.json` still read as fallback; `.talanton.json` wins if both exist (with a `note:`) |
| User config | `~/.config/pickcheck/config.json` | `~/.config/talanton/config.json` | Read as fallback when Talanton config is absent |
| Hook and update state | `~/.pickforge/pickcheck/`, `PICKCHECK_HOME` | `~/.pickforge/talanton/`, `TALANTON_HOME` | Existing `~/.pickforge/pickcheck/` stays untouched when `~/.pickforge/talanton/` does not exist |
| Env opt-out | `PICKCHECK_NO_UPDATE_CHECK` | `TALANTON_NO_UPDATE_CHECK` | Both respected |

Existing `pickcheck update` binaries (`v0.6.0+`) upgrade across the rename through signed
compatibility bridge archives published in the same `update.json`.

### Historical note: renamed from `complexity-gate` (0.3.0)

Releases before 0.3.0 shipped under `complexity-gate` (`@pickforge/complexity-gate`,
`.complexity-gate.json`, `~/.pickforge/complexity-gate/`). Pre-0.3.0 names are not read or
migrated automatically. Review legacy hooks and packages before enabling a replacement.

## Configuration

Run `talanton init` to write `.talanton.json`. Config layers resolve in order: built-in
defaults, user config, nearest repo config, then `--config`. Later values win. See
[`docs/spec.md`](docs/spec.md) for defaults and per-language overrides.

## Architecture

| Path | Role |
|---|---|
| `crates/core` | `pickforge-talanton-core`: tree-sitter parsing, per-language metrics, config, Git diffs, and base pairing. |
| `crates/cli` | `pickforge-talanton` (`talanton` and `pickcheck` alias): commands, reports, harness hooks, self-update, and session state. |
| `scripts/install.sh`, `scripts/install.ps1` | Standalone POSIX `sh` and PowerShell installers (no Node.js, no `sudo`). |
| `config.default.json` | Built-in defaults: limits, test patterns, ignore globs, and hook policy. |

## Privacy

- Complexity checks run locally and need no external analysis service.
- The standalone installers download `update.json`, `update.json.minisig`, and the release
  archive from GitHub over HTTPS, verify byte size and SHA-256, and verify the Ed25519
  signature when `minisign` is installed (or require it with `TALANTON_REQUIRE_SIGNATURE=1`
  / `--require-signature` / `-RequireSignature`).
- `talanton setup` uses local files and makes no network requests.
- Release binaries check GitHub at most once a day for a newer release. GitHub sees your IP
  address and a `talanton/<version>` user agent, and nothing about your code. Hooks and CI
  never check. Set `TALANTON_NO_UPDATE_CHECK=1` to disable it.
- `talanton update` installs a release only when its manifest has a valid, unexpired Ed25519
  signature from the built-in public key, keeping the previous binary as `talanton.prev`.
- Nothing is written into the checked repository except by `init`.
- Hook loop counters and session state live in `~/.pickforge/talanton/` (or an existing
  `~/.pickforge/pickcheck/`).
- Git runs with external diff, textconv, fsmonitor, and hooks disabled.

## Development

```sh
cargo test --workspace --locked --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo run -- check crates
cargo llvm-cov --workspace --locked --fail-under-lines 97
scripts/fuzz.sh
```

## License

MIT. See [LICENSE](LICENSE).

---

<p align="center">
  <a href="https://pickforge.dev">
    <img src="docs/assets/branding/pickforge-studio-footer.svg" alt="Pickforge Studio" width="100%">
  </a>
</p>
