# Hook mapping

Run `talanton setup` to choose agents. Run `talanton setup --all --dry-run` to
list the files that would change. Use `talanton setup --all` to configure all seven.
Restart the agents with `talanton` on their `PATH`.

| Agent | Default location |
|---|---|
| Claude Code | `~/.claude/settings.json` |
| Codex | `~/.codex/hooks.json` |
| Cursor | `~/.cursor/hooks.json` |
| Grok | `~/.grok/hooks/talanton.json` when it cannot reuse the default Claude Code hooks |
| Pi | `~/.pi/agent/extensions/talanton.ts` |
| OMP | `~/.omp/agent/extensions/talanton.ts` |
| OpenCode | `~/.config/opencode/plugins/talanton.js` |

Grok reads hooks from the default Claude Code directory. If you set
`CLAUDE_CONFIG_DIR` to another location, Grok needs its own hooks.
If you set up Grok first, preview `talanton setup --harness claude,grok --dry-run`
before adding Claude Code. Setup can deactivate its own duplicate Grok hooks.
It stops if a custom or legacy file needs manual changes.

Setup also reads `CODEX_HOME`, `PI_CODING_AGENT_DIR`, and `OPENCODE_CONFIG_DIR`.
OpenCode uses `$XDG_CONFIG_HOME/opencode` when only `XDG_CONFIG_HOME` is set.
Run setup again after updating Talanton to refresh the generated plugins.
Setup leaves modified plugins in place and reports the conflict.

Pi and OMP check edits on `tool_result` and request follow-up work on `agent_end`.
The bundled plugin targets OpenCode 2.5.1 and uses `execute.after` and `experimental.idle`.
It waits for shells and subagents in the same session. Edit feedback keeps the original
tool result. If a session closes during a check, the plugin warns and returns.
OpenCode 1 uses a different plugin API.

These adapters send events to `talanton hook codex` locally. They do not require a Codex installation.

## JSON hooks

Verified against live documentation on **2026-09-03**:

- [Claude Code hooks](https://docs.anthropic.com/en/docs/claude-code/hooks)
- [Codex hooks](https://developers.openai.com/codex/hooks)
- [Cursor hooks](https://cursor.com/docs/hooks)
- [Grok hooks](https://github.com/xai-org/grok-build/blob/main/crates/codegen/xai-grok-pager/docs/user-guide/10-hooks.md)

| Harness | Edited-file event | Completion event | Violation result |
|---|---|---|---|
| Claude Code | `PostToolUse` for `Edit`, `Write`, `MultiEdit` | `Stop` | `decision: "block"` JSON |
| Codex | `PostToolUse` for `apply_patch`, `Edit`, `Write` | `Stop` | `decision: "block"` JSON |
| Cursor | `afterFileEdit` with top-level `file_path` | `stop` with `status: "completed"` | edit annotation on stderr; stop `followup_message` JSON |
| Grok | `post_tool_use` for edit tools | `stop` | edit annotation on stderr; stop exit 2 with reason on stderr |

## Limitations

Codex exposes an `apply_patch` command string instead of a stable edited-file field, so
that event checks all functions touched in the Git diff. Unrelated working-tree edits are
included in that check. Post-tool hooks cannot undo edits that already ran.

Cursor and Grok post-edit hooks are passive: immediate findings go to hook output instead
of agent instructions. Their completion hooks still block and force a correction pass.

Automatic findings always use the compact report: totals, at most 20 failing or unverified
paths, an omitted count, and a scoped command for full details. Passing functions are never
printed.

A run with no violations never blocks and prints nothing to stdout. When unverified files
exist (such as a file too deeply nested to measure), it writes one
`note: UNVERIFIED <file>  <reason>` line per file to stderr, up to 20, plus
`note: ... <n> more files` for the rest. This applies to every harness on both edit and
completion events.

All harnesses share one stop loop guard. Counters are keyed by the sanitized, length-capped
session or conversation ID under `~/.pickforge/talanton/` (or existing
`~/.pickforge/pickcheck/` when no `talanton` directory exists yet, with no silent
migration), overridden by `TALANTON_HOME` or `PICKCHECK_HOME`. The hook blocks the first
`hook.max_blocks` consecutive failing Stop events. Later failing Stop events print
`UNRESOLVED` on stderr and leave the counter set; only a clean Stop resets it. A missing
ID uses the `unkeyed` counter. Working-directory fallbacks check each harness's workspace
field or environment variable before the process directory.

## Sessions

Hooks scope the gate to the active agent session, as defined in "Hook sessions" in
[`docs/spec.md`](spec.md).

- **Anchor and file log:** The first event of a session in a repository records `HEAD` as
  the anchor. Every event records the edited file plus all currently changed or untracked
  files. During an unfinished merge, cherry-pick, revert, or rebase, an event records only
  the edited file and unmerged files.
- **Check scope:** `Stop` checks the diff from the merge base of the anchor and `HEAD` to
  the working tree, restricted to recorded files. Post-edit events check the edited file.
  Every file the names diff lists with a post-image is checked, even without line hunks.
  Units are compared against the base; violations in untouched units count only when `new`,
  `worsened`, or `unmatched`, so pre-existing debt left alone is never reported.
- **Special paths:** Editing a file outside the repository checks the whole file with no
  base. Editing a file absent from any diff checks the whole file with no base (so
  violations are `new`), unless the index tracks it as a plain file, in which case it is
  compared against the base so clean filters cannot hide changes. This covers ignored
  files, nested repositories, submodules, skip-worktree entries, and links. A changed link
  in the diff (including a pure rename) is checked whole with no base because Git diffs the
  link text, not its target. Changed non-file entries (nested repos, submodules, dangling
  links) are skipped. Unedited files outside the diff are never checked.
- **Commits and Git budget:** Commits made during the session stay in scope; commits
  brought in by a merge or rebase count only where they touch a recorded file. A post-edit
  or `Stop` event with one violating file runs at most 9 Git commands (10 when the edited
  file is absent from the diff), plus 2 per additional violating file. A config change adds
  2 only for files that violate under the working-tree config alone. An unfinished merge,
  cherry-pick, revert, or rebase adds 1.

Violations are compared against the session base. `hook.fail_on` lists blocking statuses
(default `["new", "worsened", "unmatched"]`). Non-blocking violations appear as `WARN` in
a block reason and never block on their own. To block on every violation in scope:

```json
{"hook": {"fail_on": ["new", "worsened", "unmatched", "improved", "unchanged"]}}
```

When any `.talanton.json` or `.pickcheck.json` that a hook reads differs from the base, or
the diff changes one, hooks scan twice: once with base-commit configs and once with
working-tree configs. Either scan can block, and the block reason opens with a note naming
which config side triggered it. Loosening a config cannot bypass the gate, while a stricter
working-tree config still takes effect. `hook.max_blocks` always comes from the base.
Config comparisons follow links (covering ignored configs, skip-worktree entries, and
changed link targets) and compare parsed JSON so line-ending changes do not count as diffs.

Session state lives in `sessions/` under the state directory: one
`<session>.<key hash>.anchor` file and one append-only `<session>.<key hash>.files` log
per session and repository. The key hash covers the raw session ID and repository root.
Anchors are written to a temporary file and published with a hard link so readers never see
a partial file. Starting a new session prunes other sessions' state files older than 30
days and touches nothing else. Events refresh the modification time of anchors older than
one day so active sessions are not pruned.

Session tracking never fails a hook. If the state directory is unwritable, the anchor or
log is unusable, or a session step fails (including a Git command or an unreadable base
config, even for `hook.max_blocks` alone), the hook writes one `note:` line to stderr and
falls back to non-session behavior. Non-blocking session runs emit the same
`note: UNVERIFIED` lines as non-session runs. Failed stderr writes are ignored. A session
started in a symlinked working directory and continued in its physical directory shares one
anchor.

Outside Git, without `HEAD`, or without a session ID, hooks run in non-session mode. If the
anchor no longer resolves or shares no merge base with `HEAD`, hooks also fall back and
prepend a note to the block reason (or write it to stderr when not blocking).

A file modified and committed by a shell command before the next hook event is not
attributed to the session. Installers can close this gap by forwarding shell tool events to
the hook, since every event records changed files.

Claude Code's `stop_hook_active` input field is ignored on purpose. The local counter is
the loop guard for every harness, even when a Stop event follows another Stop hook
continuation.
