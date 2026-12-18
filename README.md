# Celesta content plugin template

A starting point for a [Celesta](https://github.com/celesta-studio/Celesta)
content plugin: a program that draws a layer of a composition, as 2D
meshes or a 3D scene, and a component that puts that layer in a
composition.

It comes as a working plugin, `example.obj`, whose `<Obj>` component draws
a [Wavefront OBJ](https://en.wikipedia.org/wiki/Wavefront_.obj_file) model
(`.obj`) as a 3D scene, turned by keyframes, read in plain Rust. It has
tests that run the program through Celesta's own plugin host and GPU
renderer, and CI on Linux, macOS, and Windows. It is built with
[`@celesta.studio/plugin-build`](https://www.npmjs.com/package/@celesta.studio/plugin-build).

## Make it yours

1. Create a repository from this template (**Use this template** on GitHub).
2. Rename it. `pnpm build` checks that `plugin.json` and `Cargo.toml`
   agree, and `cargo test` that `plugin.json`'s `id` is `PLUGIN`:

   | File | What to change |
   | --- | --- |
   | `plugin.json` | `id`: `<your GitHub login>.<name>`, lowercase (the registry takes only ids under your login). `cargoPackage`: the new Cargo package's name. `license`, and `components` (see [The code](#the-code)). |
   | `src/lib.rs` | `PLUGIN`: the new `id`. |
   | `Cargo.toml` | `name`, such as `celesta-plugin-acme-gltf`. `description` and `repository`. |
   | `package.json` | `name`, as `Cargo.toml`'s. |
   | `js/src/index.ts` | The `plugin` the component's layer names: the new `id`. |
   | `skills/` | The skill's folder and its `name`, and `skills` in `plugin.json` (see [The skill](#the-skill)). |
   | `LICENSE-MIT` | The copyright holder. Use another license if you like, and say so in `plugin.json`'s `license` (an SPDX expression) and `Cargo.toml`. |

   Then run `cargo test` once, which updates `Cargo.lock` for the new
   name, and commit it.
3. Write your plugin: open your format and answer frames in `src/lib.rs`,
   and send what your component's props say from `js/src/` (see
   [The code](#the-code)).

## Develop

You need [Rust](https://rustup.rs), and [Node.js](https://nodejs.org) 24
or later and [pnpm](https://pnpm.io) (`mise install` installs the versions
`mise.toml` names).

```sh
pnpm install
cargo test                                  # the program's tests, through Celesta's plugin host and renderer
cargo fmt --check                           # rustfmt and clippy, as CI runs them
cargo clippy --all-targets -- -D warnings
pnpm test                                   # type-checks the component module and runs its tests
pnpm build                                  # builds the plugin folder Celesta loads
```

The render test draws with the GPU. Without one it is skipped with a
message; CI on Linux installs Mesa's software renderer and sets
`CELESTA_REQUIRE_GPU=1`, so there it runs.

### Try it in Celesta

`pnpm build` runs
[`@celesta.studio/plugin-build`](https://www.npmjs.com/package/@celesta.studio/plugin-build):
it builds the program with Cargo, type-checks the component module against
the `react` and `@celesta.studio/*` packages `package.json` installs and
bundles it, and writes the manifest from `plugin.json`, into the plugin
folder `dist/<id>/`. Celesta loads it from `--plugin-dir dist`,
`CELESTA_PLUGIN_PATH`, or a folder added in the app's Plugins tab. Then, in
Celesta, choose **Reload Plugins**, allow the plugin when it asks, and add
an **OBJ model** from the Add menu; or export [`demo.tsx`](demo.tsx):

```sh
celesta export --react demo.tsx demo.mp4 --plugin-dir dist
```

## The code

| Path | What it is |
| --- | --- |
| `plugin.json` | The plugin's id, version, the Celesta versions it works with (`celesta`), its license, its component module and Cargo package, its skills, and the components the desktop app's Add menu offers. `@celesta.studio/plugin-build` writes Celesta's manifest, `celesta-plugin.json`, from it. |
| `package.json` | The build (`pnpm build`) and the component module's tests (`pnpm test`), and the `react` and `@celesta.studio/*` packages the module is type-checked against. |
| `src/main.rs` | The program Celesta starts. It serves the plugin with `celesta_plugin::serve` until Celesta closes its standard input. |
| `src/lib.rs` | The plugin: `ObjProvider`, a `ContentProvider`, which opens a model and answers each frame. |
| `src/obj.rs` | The file format, which knows nothing of Celesta. Replace it with your own format's code or a library. |
| `src/lit.wgsl` | The model's material: WGSL against Celesta's scene material interface. |
| `js/src/index.ts` | The component, `<Obj>`: a `<PluginLayer>` naming the plugin, the model file, and the layer's data. |
| `js/src/data.ts` | What the component sends as the layer's data, apart from Celesta, so its tests import it alone. |
| `skills/example-obj/` | An Agent Skill that tells agents how to use the component. |
| `models/cube.obj` | The sample model, for the tests and the demo. |
| `tests/process.rs` | The plugin as Celesta sees it: the plugin host starts the program from a plugin folder and gets the provider's answers, and the GPU renderer draws them. |
| `tests/plugin_json.rs` | `plugin.json`'s `id` is `PLUGIN`. The build checks the rest of `plugin.json`. |

A content plugin has two parts:

- **The component** (`js/`) puts a layer in a composition with
  `<PluginLayer>` from `@celesta.studio/react`: `plugin` is the plugin's
  id, `assets` the files the program reads by name (`model` here), and
  `data` the JSON the program gets with each frame. The other props place
  the layer, as any layer's do. The build bundles the component into the
  plugin folder, leaving its `react` and `@celesta.studio/*` imports to the
  Celesta that loads it. Entries import it as `@celesta-plugin/<id>`.
- **The program** (`src/`) answers Celesta over standard input and output.
  `ContentProvider::open` reads the layer's assets and returns the model's
  fixed part: 2D meshes, or a 3D scene (geometry, materials, textures);
  `frame` returns the model at a time, as the layer's data says: where
  each draw is, the camera, and the lights. A frame must depend only on
  the model, the time, and the data: Celesta asks in any order, and asks
  again for a frame it has had. `close` forgets a model.

A component in `plugin.json`'s `components` is offered in the desktop
app's Add menu. `"src": "model"` asks for a file of the `extensions` it
lists and writes `src`; `aspect` is the layer's width over its height,
which must be the shape the program's canvas has (16:9, `CANVAS` in
`src/lib.rs`).

Celesta's user guide describes content plugins in
[Write a plugin](https://celesta.natsuneko.cat/en/docs/plugin-development/).
The program's types are documented in the
[`celesta-plugin`](https://docs.rs/celesta-plugin) crate. Celesta's own
[`examples/plugins`](https://github.com/celesta-studio/Celesta/tree/main/examples/plugins)
show 2D meshes (`flag`) and a toon-shaded scene with an outline
(`turntable`).

### The skill

A plugin can bring [Agent Skills](https://celesta.natsuneko.cat/en/docs/plugin-registry/#agent-skills)
for the agents that write compositions with it. Each folder `skills`
lists in `plugin.json` holds a `SKILL.md` whose front matter gives `name`,
the folder's name (lowercase letters, digits, and `-`), and `description`,
each on one line. Say what the component draws, its props, and its errors.

## Publish

`publish.yml` publishes the plugin to the Celesta plugin registry when you
push a tag `v<version>`.

1. Sign in to the registry with GitHub, claim your publisher name, and
   register the plugin's id to this repository and the workflow file
   `.github/workflows/publish.yml`. The repository must be public: every
   archive carries a GitHub build attestation, which the registry checks.
2. Set the same version in `plugin.json`, `Cargo.toml`, and
   `package.json` (`pnpm build` checks `plugin.json` against `Cargo.toml`),
   commit, and push a matching tag:

   ```sh
   git tag v0.1.0
   git push origin v0.1.0
   ```

The workflow checks the tag against the three versions, builds the plugin
on Linux (x86-64), macOS (Apple silicon), and Windows (x86-64), one archive
for each (`celesta-plugin-build --registry` writes it to
`dist/archives/<id>/<target>.zip`),
and hands them to
[celesta-studio/publish-plugin-action](https://github.com/celesta-studio/publish-plugin-action),
which attests them and sends them to the registry with the workflow's
GitHub OIDC token: there is no secret to set up. A version is published
once; publish a fix as a new version (a re-run of a published version skips
it).

Users then install it for every project with
`celesta plugin install --global <id>`.

To build for fewer or more targets, change `PLUGIN_TARGETS` and the build
job's `matrix` in `publish.yml` together: the publish job checks that every
target in `PLUGIN_TARGETS` was built.

## Moving to a new Celesta release

A plugin works with the Celesta versions its `celesta` range names, and
Celesta skips one whose range leaves it out. Before 1.0 a range covers one
minor release (`>=0.12.0, <0.13.0`). For the next one, raise the
`celesta-*` crates in `Cargo.toml`, the `@celesta.studio/*` packages in
`package.json`, and the range in `plugin.json` together (`pnpm build`
fails until the range covers both), run `cargo update`, `pnpm install`,
the tests, and `pnpm build`, and publish a new version. Features
Celesta adds in a release, such as placing a plugin's scene in a shared 3D
space (`<Scene3D>`), are in its crates from that release on.

## License

MIT OR Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE).
