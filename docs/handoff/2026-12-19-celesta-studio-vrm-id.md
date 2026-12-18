# The plugin id becomes `celesta-studio.vrm` (2026-12-19)

The plugin moved here from Celesta's repository as `vrm`. The registry
takes a dotless id only from Celesta's own repository
(registry.celesta.studio's `src/routes/publish.ts`), so this repository
could not publish `vrm`. The plugin is now `celesta-studio.vrm`, a dotted
id under the `celesta-studio` publisher, as `celesta-studio.mmd` and
`celesta-studio.inochi2d` are.

## What changed

- `plugin.json`'s `id`, `PLUGIN` in `src/lib.rs`, and the `plugin` that
  `<Vrm>`'s `<PluginLayer>` names.
- The module is imported as `@celesta-plugin/celesta-studio.vrm`;
  `pnpm build` writes `dist/celesta-studio.vrm`.
- README.md, the skill, the demos, and the tests' tsconfig use the new
  names. The skill's description still matches the old import, so an agent
  finds it in a project that has not moved.
- Its versions start again at 0.1.0 (tag `v0.1.0`): under a new id, and
  released apart from Celesta, it has no reason to follow Celesta's
  version. The `celesta` range (`>=0.12.1, <0.13.0`) says which Celesta
  versions it works with.

The older notes in this folder keep `vrm`: they describe the plugin as it
was in Celesta's repository.

## Projects on `vrm`

`vrm` 0.12.1 stays in the registry and keeps working with Celesta 0.12, but
gets no new versions. A project moves with `celesta plugin remove vrm`,
`celesta plugin add celesta-studio.vrm`, and the new import; the props are
the same.

## Left to do

- Register `celesta-studio.vrm` on the registry's website to this repository
  and `.github/workflows/publish.yml` (Trusted Publishing) before the first
  tag.

## Checks

`cargo test` (374 unit tests and the integration tests), `cargo fmt
--check`, `pnpm test` (24 tests), and `pnpm build`, which wrote
`dist/celesta-studio.vrm`.
