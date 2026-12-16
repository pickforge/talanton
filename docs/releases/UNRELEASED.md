# Talanton 0.7.1

Run `talanton setup` to configure Claude Code, Codex, Cursor, Grok, Pi, OMP, or OpenCode 2.
Preview changes with `talanton setup --all --dry-run`. The binary includes the adapters.

Preview removal with `talanton uninstall --dry-run`. The standalone installers record
the files they manage. Updates refresh both commands. Uninstall keeps personal data,
edited plugins and unrelated hooks. Legacy npm packages require explicit migration.

## Included changes

- `ee51688` `feat(brand): distinguish Talanton with a check mark`
- `d269255` `feat(cli): manage native Talanton installs without losing agent settings`
- `904a238` `feat(cli): configure seven coding agents with talanton setup`
- `a2d5ffb` `feat(brand): use Athena for Talanton and release pages (#124)`
- `87dab58` `chore(action): update default version to 0.7.0 (#123)`
