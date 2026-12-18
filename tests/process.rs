//! The plugin as Celesta runs it: Celesta's plugin host finds it through a
//! plugin folder, starts its program, and gets the same answers as the
//! provider gives in-process; and Celesta's GPU renderer draws what the
//! program answers.

use celesta_composition::{
    AssetLocation, BlendMode, EvaluatedTransform, Layer, LayerContent, Point, Rational,
    ResolvedAsset, Scene, Time,
};
use celesta_gpu_renderer::{Color, GpuFrame, GpuRenderError, GpuRenderOptions, GpuRenderer};
use celesta_plugin::{ContentFrame, ContentModel, ContentProvider, PROTOCOL_VERSION};
use celesta_plugin_host::PluginHost;
use plugin::{CANVAS, MODEL_ASSET, ObjProvider, PLUGIN};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The sample model.
fn model() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("models/cube.obj")
}

/// A plugin folder holding this build's program, with the least manifest
/// Celesta accepts.
fn plugin_directory() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let plugin = directory.path().join(PLUGIN);
    std::fs::create_dir(&plugin).unwrap();
    // A manifest names files inside its folder only.
    let program = Path::new(env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))));
    let name = program.file_name().unwrap().to_str().unwrap();
    std::fs::copy(program, plugin.join(name)).unwrap();
    let (os, arch) = celesta_plugin_host::platform();
    std::fs::write(
        plugin.join("celesta-plugin.json"),
        serde_json::json!({
            "id": PLUGIN,
            "version": env!("CARGO_PKG_VERSION"),
            "protocol": PROTOCOL_VERSION,
            "celesta": format!("={}", celesta_plugin_host::CELESTA_VERSION),
            "executable": { format!("{os}-{arch}"): name },
        })
        .to_string(),
    )
    .unwrap();
    directory
}

#[test]
fn the_process_answers_as_the_provider_does() {
    let directory = plugin_directory();
    let mut host = PluginHost::discover(&[directory.path().to_path_buf()]);
    let mut provider = ObjProvider::default();
    let assets = BTreeMap::from([(MODEL_ASSET.to_owned(), model())]);
    let remote = host.open(PLUGIN, &assets).unwrap();
    let local = provider.open(PLUGIN, &assets).unwrap();
    assert!(
        matches!(remote.content, ContentModel::Scene(_)),
        "{:?}",
        remote.content
    );
    assert_eq!(remote.content, local.content);
    assert_eq!(remote.notices, local.notices);
    let (remote, local) = (remote.model, local.model);
    let data = serde_json::json!({
        "rotation": [{ "time": 0.0, "value": 0.0 }, { "time": 2.0, "value": 180.0 }],
    });
    // Out of order, as a renderer may ask.
    for time in [2.0, 0.0, 1.0, 2.0] {
        let frame = host.frame(remote, time, &data, None).unwrap();
        assert!(matches!(frame, ContentFrame::Scene(_)), "{frame:?}");
        assert_eq!(frame, provider.frame(local, time, &data, None).unwrap());
    }
}

#[test]
fn the_process_says_what_is_wrong_with_a_file() {
    let directory = plugin_directory();
    let mut host = PluginHost::discover(&[directory.path().to_path_buf()]);
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), "v 0 0 0\nf 1 2 3\n").unwrap();
    let assets = BTreeMap::from([(MODEL_ASSET.to_owned(), file.path().to_path_buf())]);
    let error = host.open(PLUGIN, &assets).unwrap_err();
    assert!(error.to_string().contains("line 2"), "{error}");
}

/// A scene of one layer, the plugin's, at its own size.
fn scene(time: f64) -> Scene {
    let path = model().to_str().unwrap().to_owned();
    Scene {
        width: CANVAS[0] as u32,
        height: CANVAS[1] as u32,
        frame_rate: Rational::new(30, 1),
        time: Time::ZERO,
        fonts: Vec::new(),
        layers: vec![Layer {
            id: "model".into(),
            transform: EvaluatedTransform {
                anchor: Point { x: 0.0, y: 0.0 },
                ..EvaluatedTransform::default()
            },
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            effects: Default::default(),
            content: LayerContent::Plugin {
                plugin: PLUGIN.into(),
                assets: BTreeMap::from([(
                    MODEL_ASSET.to_owned(),
                    ResolvedAsset {
                        id: "cube".into(),
                        location: AssetLocation::File { path },
                    },
                )]),
                time,
                data: serde_json::json!({
                    "rotation": [{ "time": 0.0, "value": 0.0 }, { "time": 1.0, "value": 90.0 }],
                }),
            },
        }],
        shaders: Vec::new(),
    }
}

fn pixel(frame: &GpuFrame, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * frame.width() + x) * 4) as usize;
    frame.pixels()[offset..offset + 4].try_into().unwrap()
}

/// The GPU renderer, or `None` (the test skipped) on a computer without a
/// GPU, unless `CELESTA_REQUIRE_GPU=1` says there must be one, as on CI.
fn renderer() -> Option<GpuRenderer> {
    match GpuRenderer::new(GpuRenderOptions {
        background: Color::rgba(0, 0, 0, 0),
        ..GpuRenderOptions::default()
    }) {
        Ok(renderer) => Some(renderer),
        Err(GpuRenderError::RequestAdapter(error)) => {
            assert!(
                std::env::var("CELESTA_REQUIRE_GPU").as_deref() != Ok("1"),
                "GPU tests require an adapter: {error}"
            );
            eprintln!("skipping GPU test because no adapter is available: {error}");
            None
        }
        Err(error) => panic!("could not initialize GPU renderer: {error}"),
    }
}

#[test]
fn the_renderer_draws_the_model() {
    let Some(renderer) = renderer() else {
        return;
    };
    let directory = plugin_directory();
    let mut renderer =
        renderer.with_content_provider(PluginHost::discover(&[directory.path().to_path_buf()]));
    let (middle_x, middle_y) = (CANVAS[0] as u32 / 2, CANVAS[1] as u32 / 2);
    for time in [0.0, 0.5, 1.0] {
        let frame = renderer.render(&scene(time)).unwrap();
        // The model is in the middle, lit, and the corners are empty.
        let middle = pixel(&frame, middle_x, middle_y);
        assert_eq!(middle[3], 255, "at {time} s");
        assert!(
            middle[..3].iter().any(|&channel| channel > 40),
            "{middle:?} at {time} s"
        );
        assert_eq!(pixel(&frame, 2, 2), [0; 4], "at {time} s");
        assert_eq!(
            pixel(&frame, frame.width() - 3, frame.height() - 3),
            [0; 4],
            "at {time} s"
        );
    }
}
