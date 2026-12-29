# Talanton 0.7.1

Run `talanton setup` to configure Claude Code, Codex, Cursor, Grok, Pi, OMP, or OpenCode 2.
Preview changes with `talanton setup --all --dry-run`. The binary includes the adapters.

Preview removal with `talanton uninstall --dry-run`. The standalone installers record
the files they manage. Updates refresh both commands. Uninstall keeps personal data,
edited plugins and unrelated hooks. Legacy npm packages require explicit migration.

## Included changes

- `f2c61c3` `ci: fail when a change loosens the design check (#139)`
- `4272f53` `docs: record the principles and goals that settle open choices (#138)`
- `2ab7fa6` `ci: fail when terminal styling drifts from the shared design system (#137)`
- `69cc322` `docs(agents): point the design rule to the public catalogue (#135)`
- `3f3afcb` `feat(cli): upgrade pickforge-cli-ui and installers to v3.3.0 (#133)`
- `68fd544` `feat(cli): adopt pickforge-cli-ui v3.2 signature, interactive summary, and installer stages (#132)`
- `923a366` `docs(lessons): route review feedback by changed files (#131)`
- `ee51688` `feat(brand): distinguish Talanton with a check mark`
- `d269255` `feat(cli): manage native Talanton installs without losing agent settings`
- `904a238` `feat(cli): configure seven coding agents with talanton setup`
- `a2d5ffb` `feat(brand): use Athena for Talanton and release pages (#124)`
- `87dab58` `chore(action): update default version to 0.7.0 (#123)`
