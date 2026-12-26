# Celesta VRM plugin

A [Celesta](https://github.com/celesta-studio/Celesta) content plugin that
draws VRM 1.0 avatars (`.vrm`) as 3D scenes. Like every plugin, it is a
program of its own: Celesta starts it and talks to it over standard input
and output (`celesta_plugin::serve`). Compositions put an avatar in a scene
with its component, `<Vrm>`, imported as `@celesta-plugin/celesta-studio.vrm`.

It draws the avatar with MToon, lit glTF metallic-roughness PBR, and unlit
materials, expressions, eyes following a gaze target, a camera framed from
the humanoid, and its reference light, and reports the model's usage terms
as notices. VRM animation clips (`.vrma`) and keyframed bone tracks move
it, its node constraints follow, and its spring bones swing on a fixed
60 Hz clock, so any frame is the same however it is reached. How it works,
what it leaves out, and where it differs from UniVRM:
[`docs/handoff/`](docs/handoff/), starting with
[`2026-11-03-plugin-vrm.md`](docs/handoff/2026-11-03-plugin-vrm.md) and
[`2026-11-03-plugin-vrm-motion.md`](docs/handoff/2026-11-03-plugin-vrm-motion.md).
Those notes were written while the plugin lived in Celesta's repository,
as `plugins/vrm`; their paths are that repository's.

## Using it

Install it from the Celesta plugin registry for a project:

```sh
celesta plugin add celesta-studio.vrm
```

or for every project with `celesta plugin install --global celesta-studio.vrm`. Then:

```tsx
import { Vrm } from '@celesta-plugin/celesta-studio.vrm';

<Vrm src="./avatar.vrm" camera="bust" lookAt="camera" expressions={{ happy: 0.4 }} mouth="a" />
```

Up to Celesta 0.12.1 the plugin was built in Celesta's repository as
`vrm`, imported as `@celesta-plugin/vrm`. That id stays in the registry, so
a project that locks it keeps working with Celesta 0.12, but it gets no new
versions. To move a project to this one, run `celesta plugin remove vrm`
and `celesta plugin add celesta-studio.vrm`, and import `<Vrm>` from
`@celesta-plugin/celesta-studio.vrm`; the props are the same.

The component's props, and what it throws, are in its Agent Skill,
[`skills/celesta-vrm/SKILL.md`](skills/celesta-vrm/SKILL.md), and in
Celesta's user guide.

## Opening files

- A `.vrm` is a binary glTF file with the `VRMC_vrm` 1.0 extension, its
  buffers inside the file.
- A VRM 0.x file (the `VRM` extension) is refused with a message saying so:
  convert it to VRM 1.0 with UniVRM or the VRM Add-on for Blender.
- A file without `VRMC_vrm`, or whose humanoid lacks a bone VRM 1.0
  requires, is refused, naming what is wrong. As in UniVRM, the
  extensions' `specVersion` is not checked: a file is read as 1.0
  whatever its version says.

## Develop

You need [Rust](https://rustup.rs), and [Node.js](https://nodejs.org) 24
or later and [pnpm](https://pnpm.io) (`mise install` installs the versions
`mise.toml` names).

```sh
pnpm install
cargo test                                  # the program's tests, through Celesta's plugin host and renderer
cargo fmt --check                           # rustfmt and clippy, as CI runs them
cargo clippy --all-targets -- -D warnings
pnpm test                                   # type-checks <Vrm> and the demos, and runs the module's tests
pnpm build                                  # builds the plugin folder Celesta loads, dist/celesta-studio.vrm
```

The program depends on Celesta's crates from crates.io (`celesta-plugin`,
and `celesta-composition` for keyframed tracks), and its tests on
`celesta-plugin-host` and `celesta-gpu-renderer`. To try a change of
Celesta's that is not released yet, add a `[patch.crates-io]` table naming
a Celesta checkout's `crates/*` in `.cargo/config.toml`, which Git ignores.

The tests draw through Celesta's GPU renderer. Without a GPU adapter the
GPU tests return early; `CELESTA_REQUIRE_GPU=1` makes them fail instead.
CI on Linux installs Mesa's software renderer and sets it, so there they
run.

`pnpm build` runs
[`@celesta.studio/plugin-build`](https://www.npmjs.com/package/@celesta.studio/plugin-build):
it builds the program with Cargo, type-checks `<Vrm>` against the `react`
and `@celesta.studio/*` packages `package.json` installs and bundles it,
and writes the manifest from `plugin.json`, into `dist/celesta-studio.vrm/`. Celesta loads
it from `--plugin-dir dist`, `CELESTA_PLUGIN_PATH`, or a folder added in
the app's Plugins tab; choose **Reload Plugins** and allow the plugin when
it asks.

## The demos

[`demo.tsx`](demo.tsx) shows Seed-san in full view, playing a three-second
VRM clip once and holding its last pose for one second, with a nod and
mouth shapes added separately. The clip moves the right arm, eyes, and
facial expressions. It needs two files in `assets/`, which Git ignores:

- `Seed-san.vrm` (VRM Public License 1.0), from
  [vrm-c/vrm-specification](https://github.com/vrm-c/vrm-specification)'s
  `samples/Seed-san/vrm`.
- `test.vrma`, the VRM animation the plugin's tests use, from
  [pixiv/three-vrm](https://github.com/pixiv/three-vrm)'s
  `packages/three-vrm-animation/examples/models`. To try another `.vrma`,
  change the demo's `motion` path.

```sh
pnpm build
celesta export --react demo.tsx seed-san.mp4 --plugin-dir dist
```

[`demo-space.tsx`](demo-space.tsx) puts two avatars in one `<Scene3D>`, one
walking a circle around the other, so that it passes in front of it and
behind it. It reads the same `Seed-san.vrm`:

```sh
celesta export --react demo-space.tsx space.png --frame 45 --plugin-dir dist
```

Without a model at hand, the avatar the tests run on can stand in for one in
`demo-space.tsx` (`demo.tsx` also needs `test.vrma`). This writes it (a few
coloured boxes with a humanoid skeleton) where the demos look:

```sh
mkdir -p assets
cargo run --example synthetic-avatar -- assets/Seed-san.vrm
```

## VRM animation clips

`<Vrm src="./avatar.vrm" motion="./wave.vrma" />` plays one VRMA clip
(`VRMC_vrm_animation` 1.0) once from frame 0 of its sequence, then holds
the last pose. Use `motions` instead for loops and timed transitions
(`fadeIn`, linear unless `fadeInEasing` names a keyframe easing); giving
both props throws. A clip's gaze plays unless you set `lookAt` to direct
the eyes yourself. No clips are in the repository, and none may be
committed: keep them in `assets/` (ignored by Git) or next to your
composition. Two sources:

- `test.vrma`, from [pixiv/three-vrm](https://github.com/pixiv/three-vrm)'s
  `packages/three-vrm-animation/examples/models` (MIT, © pixiv Inc.): a
  short clip, the one the tests and the demo use.
- VRoid Project's VRMA motion pack, free on BOOTH (pixiv): seven
  motion-capture clips. Its terms allow free use, commercial use included,
  but not redistributing the files, and ask for the credit
  「キャラクターアニメーション: ピクシブ株式会社 VRoidプロジェクト」 where a work
  using them is published.

## Tests and sample models

Every test runs on a small VRM 1.0 avatar built in code
([`src/synthetic.rs`](src/synthetic.rs)), so no model is committed. Other
crates can build it too with the `synthetic` feature.

Tests that also check real avatars read them from the folder
`CELESTA_VRM_SAMPLES_DIR` names, which holds `Seed-san.vrm`,
`VRM1_Constraint_Twist_Sample.vrm`,
`VRMC_materials_mtoon_UV_Animation_Test.vrm`, and `test.vrma`. Without the
variable they print `skipped: CELESTA_VRM_SAMPLES_DIR is not set` and pass.
Never commit those files.

## The code

| Path | What it is |
| --- | --- |
| `plugin.json` | The plugin's id (`celesta-studio.vrm`), version, the Celesta versions it works with (`celesta`), its license, its component module and Cargo package, its skill, and the component the desktop app's Add menu offers. `@celesta.studio/plugin-build` writes Celesta's manifest from it. |
| `src/main.rs` | The program Celesta starts: `VrmProvider` served with `celesta_plugin::serve`. |
| `src/provider.rs` | `VrmProvider`, the `ContentProvider`: opens avatars, answers frames from the layer's data. |
| `src/model.rs`, `src/geometry.rs`, `src/mtoon.rs`, `src/pbr.rs` | The avatar as a 3D scene: meshes, skins, morphs, and MToon, PBR, and unlit materials (`mtoon.wgsl`, `pbr.wgsl`). |
| `src/expressions.rs`, `src/look_at.rs`, `src/camera.rs` | Expressions, gaze, and the camera and lights. |
| `src/vrma.rs`, `src/motion.rs`, `src/tracks.rs`, `src/constraints.rs`, `src/springs.rs`, `src/stepping.rs` | Motion: VRMA clips, their timing, bone tracks, node constraints, and spring bones on a fixed clock. |
| `src/materials.rs`, `src/texture_cache.rs` | `materials.rs` writes the model's images, still encoded, to an on-disk cache (`CELESTA_VRM_TEXTURE_CACHE`); `texture_cache.rs` keeps that cache bounded. |
| `src/synthetic.rs` | The avatar the tests build in code (the `synthetic` feature). |
| `js/src/index.ts` | `<Vrm>`: a `<PluginLayer>` naming the plugin, the model file, and the layer's data (`vrmData`). |
| `skills/celesta-vrm/` | The Agent Skill that tells agents how to use `<Vrm>`. |
| `tests/` | The program as Celesta runs it (`process.rs`), drawn by the GPU renderer (`render.rs`, `mtoon.rs`), and real avatars (`samples.rs`). |

## Publish

`publish.yml` publishes the plugin to the Celesta plugin registry when a
tag `v<version>` is pushed. The registry accepts it once
`celesta-studio.vrm` is registered on the registry's website to this
repository and `.github/workflows/publish.yml` (Trusted Publishing, under
the `celesta-studio` publisher); until then a tag fails with a 403 after the
builds. Its versions are its own, apart from Celesta's: the first is
0.1.0. The Celesta versions it works with are its `celesta` range.

1. Set the same version in `plugin.json`, `Cargo.toml`, and `package.json`
   (`pnpm build` checks `plugin.json` against `Cargo.toml`), commit, and
   push a matching tag:

   ```sh
   git tag v0.1.0
   git push origin v0.1.0
   ```

The workflow checks the tag against the three versions, builds the plugin
on Linux, macOS (Apple silicon), and Windows, for x86-64 and arm64 but
macOS, one archive for each, and hands them to
[celesta-studio/publish-plugin-action](https://github.com/celesta-studio/publish-plugin-action),
which attests them and sends them to the registry with the workflow's
GitHub OIDC token. A version is published once; publish a fix as a new
version.

## Moving to a new Celesta release

A plugin works with the Celesta versions its `celesta` range names, and
Celesta skips one whose range leaves it out. The range is
`>=0.12.1, <0.14.0`: Celesta 0.12 from 0.12.1, and 0.13 with its
pre-releases, but no 0.14 pre-release. (Celesta places a pre-release by
version order, but `<0.14.0` leaves out 0.14.0's own.)
`tests/plugin_json.rs` checks this.

The upper bound goes one minor release past the crates the plugin is built
with, so that the plugin still loads in that release's first alpha. Before
moving it, run the tests against Celesta's `main` (see
[Develop](#develop)), then change the range in `plugin.json` and that test,
and publish a new version. Once the new Celesta is released, raise the
`celesta-*` crates in `Cargo.toml` and the `@celesta.studio/*` packages in
`package.json` together (`pnpm build` fails if the range leaves either
out), run `cargo update`, `pnpm install`, the tests, and `pnpm build`, and
publish a new version.

## License

MIT OR Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE). Code ported from
[UniVRM](https://github.com/vrm-c/UniVRM) (MIT) carries UniVRM's notice.
