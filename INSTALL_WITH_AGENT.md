# Install Pickforge Talanton

You are an AI coding agent. Install **Pickforge Talanton** (`talanton`) for the user.
Run the installation and verification steps rather than only listing commands.

Pickforge Talanton was formerly named PickCheck (and before 0.3.0, `complexity-gate`).
Existing `pickcheck` hooks, `.pickcheck.json` files, and `~/.pickforge/pickcheck/` state
keep working during the `0.x` compatibility window. Never move or delete user data silently.
If an older package exists, follow [the migration guide](README.md#migrate-an-old-npm-installation).
Verify the native binary first. Leave package and hook removal to the user.

## Choose integrations

Supported harnesses: Claude Code, Codex, Pi, OMP, Grok, Cursor, and OpenCode 2.

If the user named harnesses, use that list. Otherwise, detect installed harnesses on the
machine and ask one short question listing them. Let the user pick a comma-separated list,
`all`, or `none` (CLI binary only).

Do not enable declined integrations. Keep existing settings and hooks intact.

## Install

### Step 1: Install the standalone native binary (no Node.js, no `sudo`)

Install for the current user. Never use `sudo`.

**Linux and macOS:**

```sh
curl -fsSL https://pickforge.dev/talanton/install.sh | sh
```

**Windows (PowerShell):**

```powershell
irm https://pickforge.dev/talanton/install.ps1 | iex
```

This installs `talanton` and the `pickcheck` compatibility alias into a user-writable
directory (`~/.local/bin` on Unix, `%LOCALAPPDATA%\Pickforge\Talanton\bin` on Windows)
without Node.js. Both installers fetch `update.json` and `update.json.minisig` over HTTPS,
check expiry, verify byte size, SHA-256, and `--version`, and verify the Ed25519 signature
when `minisign` is on `PATH`. If `minisign` is absent, they warn and fall back to HTTPS
manifest, byte-size, and SHA-256 checks; set `TALANTON_REQUIRE_SIGNATURE=1` (or pass
`--require-signature` / `-RequireSignature`) to fail instead.

### Step 2: Configure the selected agents

Skip this step if the user chose `none`. Run `talanton setup --help` first.
If the command is missing, report the installed version and leave the agents unchanged.
Version 0.7.0 predates native setup.

Use the selected names in place of `claude,codex`. Valid names are `claude`, `codex`,
`cursor`, `grok`, `pi`, `omp`, and `opencode`. Use `--all` only if the user chose all seven.

```sh
talanton setup --harness claude,codex --dry-run
talanton setup --harness claude,codex
```

Check the planned paths before applying changes. If setup reports a conflict, stop and
report the path. Do not remove existing plugins or replace user settings.
Restart the selected agents with `talanton` on their `PATH`.

## Add agent instructions

If the user wants Pickforge Talanton used on every coding and review task, append the block
below to their chosen project or global instruction file without altering existing text. If
they did not specify project or global scope, ask before editing.

```md
Use Pickforge Talanton (`talanton`) for every coding and code-review task. Run
`talanton check --changed` before completion. Fix every `FAIL` without
raising limits or hiding branches. Report every `UNVERIFIED` file instead of
estimating its complexity.
```

## Verify

Run these commands inside a Git repository:

```sh
talanton --version
talanton doctor
talanton check --changed
```

`talanton check --changed` requires a Git `HEAD`. If it reports violations, run the
printed scoped `--verbose` command on one file at a time.

If you configured agents, repeat the preview. Confirm that no further writes are planned.
Check that the agents load the [configured hooks or extensions](docs/hooks.md).
Do not print unrelated settings or secrets.

Report the installed version, enabled harnesses, instruction-file scope, and verification
results. On failure, report the exact failed step and any paths already written.
