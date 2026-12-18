//! A sample content plugin: draws a Wavefront OBJ model (`.obj`) as a 3D
//! scene, turned about its upright axis by the keyframes its component sends.
//!
//! What the layer gives the plugin:
//!
//! - `assets`: `model`, the absolute path of the `.obj` file;
//! - `time`: seconds on the layer's clock;
//! - `data`: `{ rotation }`, optional: keyframes `{ time, value }` of the
//!   turn in degrees, linear between keyframes and held before the first and
//!   after the last (`js/src/data.ts` writes it).
//!
//! A frame depends on nothing else, as Celesta requires.
//!
//! The scene follows glTF's conventions: right-handed, +Y up, the camera
//! looking down its −Z, matrices column-major, and triangles counter-
//! clockwise from the side they face. The model is moved so the middle of
//! its bounds is the origin, and the camera stands back far enough to see
//! all of it at any turn.

use celesta_plugin::{
    AlphaMode, Camera, ContentFrame, ContentProvider, CustomMaterial, DirectionalLight, DrawInfo,
    DrawState, Geometry, Lights, Material, MaterialKind, ModelId, Opened, PluginError, Projection,
    SceneFrame, SceneModel, SceneShader, SpaceInputs,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

pub mod obj;

/// The plugin's id, as plugin.json and its layers name it.
pub const PLUGIN: &str = "example.obj";

/// The name the component gives the model's file in the layer's `assets`.
pub const MODEL_ASSET: &str = "model";

/// The layer's size in pixels: 16:9, as plugin.json's component `aspect`.
pub const CANVAS: [f32; 2] = [1280.0, 720.0];

/// The camera's vertical field of view, in radians.
const YFOV: f32 = 0.6;

/// The direction from the model to the camera: in front, a little above and
/// to the right, so three of a box's sides show.
const VIEW_FROM: [f32; 3] = [0.5, 0.45, 1.0];

/// The model's color, linear RGB: a light grey-blue.
const COLOR: [f32; 3] = [0.62, 0.68, 0.78];

type Matrix = [f32; 16];

const IDENTITY: Matrix = [
    1.0, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, 1.0, 0.0, //
    0.0, 0.0, 0.0, 1.0,
];

// ---------------------------------------------------------------------------
// What the component sends

/// A keyframe: `value` degrees at `time` seconds on the layer's clock.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Key {
    time: f64,
    value: f64,
}

/// The layer's `data`. Unknown keys are refused, so a misspelt one says so
/// instead of being ignored.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Motion {
    #[serde(default)]
    rotation: Vec<Key>,
}

impl Motion {
    fn read(data: &Value) -> Result<Self, PluginError> {
        if data.is_null() {
            return Ok(Self::default());
        }
        let mut motion: Self = serde_json::from_value(data.clone())
            .map_err(|error| failed(format!("the layer's data: {error}")))?;
        if motion
            .rotation
            .iter()
            .any(|key| !key.time.is_finite() || !key.value.is_finite())
        {
            return Err(failed(
                "the layer's data: rotation keys must be finite numbers",
            ));
        }
        motion.rotation.sort_by(|a, b| a.time.total_cmp(&b.time));
        Ok(motion)
    }

    /// The turn at `time`, in degrees.
    fn degrees_at(&self, time: f64) -> f64 {
        let keys = &self.rotation;
        let Some(first) = keys.first() else {
            return 0.0;
        };
        let after = keys.partition_point(|key| key.time <= time);
        if after == 0 {
            return first.value;
        }
        if after == keys.len() {
            return keys[after - 1].value;
        }
        let (a, b) = (keys[after - 1], keys[after]);
        a.value + (b.value - a.value) * (time - a.time) / (b.time - a.time)
    }
}

// ---------------------------------------------------------------------------
// Geometry

fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|index| {
        let (column, row) = (index / 4, index % 4);
        (0..4).map(|k| a[k * 4 + row] * b[column * 4 + k]).sum()
    })
}

fn translation([x, y, z]: [f32; 3]) -> Matrix {
    let mut matrix = IDENTITY;
    matrix[12..15].copy_from_slice(&[x, y, z]);
    matrix
}

/// A turn of `degrees` about +Y: counter-clockwise seen from above.
fn rotation_y(degrees: f64) -> Matrix {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (sin, cos) = (sin as f32, cos as f32);
    let mut matrix = IDENTITY;
    (matrix[0], matrix[2], matrix[8], matrix[10]) = (cos, -sin, sin, cos);
    matrix
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn normalize(a: [f32; 3]) -> [f32; 3] {
    let length = dot(a, a).sqrt();
    a.map(|value| value / length)
}

/// The view from `eye` looking at the origin with +Y up.
fn look_at_origin(eye: [f32; 3]) -> Matrix {
    let z = normalize(eye);
    let x = normalize(cross([0.0, 1.0, 0.0], z));
    let y = cross(z, x);
    let mut view = IDENTITY;
    for (row, axis) in [x, y, z].into_iter().enumerate() {
        for (column, value) in axis.into_iter().enumerate() {
            view[column * 4 + row] = value;
        }
        view[12 + row] = -dot(axis, eye);
    }
    view
}

// ---------------------------------------------------------------------------
// The scene

/// `lit.wgsl`'s `Params`.
fn material_params(color: [f32; 3]) -> Vec<u8> {
    [color[0], color[1], color[2], 1.0]
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn scene_model(mesh: obj::Mesh) -> SceneModel {
    SceneModel {
        canvas: CANVAS,
        textures: Vec::new(),
        geometries: vec![Geometry {
            positions: mesh.positions,
            normals: mesh.normals,
            uvs: mesh.uvs,
            indices: mesh.indices,
            ..Default::default()
        }],
        skins: Vec::new(),
        shaders: vec![SceneShader {
            name: Some("example.obj lit".into()),
            wgsl: include_str!("lit.wgsl").into(),
            ..Default::default()
        }],
        materials: vec![Material {
            alpha_mode: AlphaMode::Opaque,
            double_sided: true,
            cast_shadow: false,
            receive_shadow: false,
            kind: MaterialKind::Custom(CustomMaterial {
                shader: 0,
                params: material_params(COLOR),
                textures: Vec::new(),
                outline: None,
                requires_tangents: false,
            }),
        }],
        draws: vec![DrawInfo {
            geometry: 0,
            material: 0,
            skin: None,
        }],
        deformers: Vec::new(),
        color_output: Default::default(),
    }
}

/// One white light from above, in front, and to the right, and a flat
/// ambient a little blue.
fn lights() -> Lights {
    let mut ambient = [[0.0; 3]; 9];
    ambient[3] = [0.25, 0.25, 0.28];
    Lights {
        directional: vec![DirectionalLight {
            direction: [-0.35, -0.8, -0.5],
            color: [1.0; 3],
            intensity: 0.85,
        }],
        ambient,
    }
}

/// What a model keeps between frames: where its middle is, and how far the
/// camera stands from it.
struct Model {
    centre: [f32; 3],
    distance: f32,
}

impl Model {
    fn new(mesh: &obj::Mesh) -> Self {
        let (least, greatest) = mesh.bounds();
        let centre = std::array::from_fn(|axis| (least[axis] + greatest[axis]) / 2.0);
        // The sphere around the bounds holds the model at any turn; the
        // camera stands where that sphere fills the view's height, then a
        // little further back. A model of one point still gets a camera.
        let radius = (0..3)
            .map(|axis| (greatest[axis] - least[axis]) / 2.0)
            .map(|half| half * half)
            .sum::<f32>()
            .sqrt()
            .max(1e-3);
        Self {
            centre,
            distance: 1.1 * radius / (YFOV / 2.0).sin(),
        }
    }

    fn camera(&self) -> Camera {
        let eye = normalize(VIEW_FROM).map(|value| value * self.distance);
        Camera {
            view: look_at_origin(eye),
            projection: Projection::Perspective {
                yfov: YFOV,
                near: self.distance / 100.0,
                far: self.distance * 10.0,
            },
        }
    }
}

// ---------------------------------------------------------------------------
// The provider

fn failed(message: impl Into<String>) -> PluginError {
    PluginError::Failed {
        plugin: PLUGIN.into(),
        message: message.into(),
    }
}

/// The plugin's [`ContentProvider`]: what its program serves, and what tests
/// can call in-process.
#[derive(Default)]
pub struct ObjProvider {
    models: HashMap<ModelId, Model>,
    next: u64,
}

impl ContentProvider for ObjProvider {
    fn open(
        &mut self,
        plugin: &str,
        assets: &BTreeMap<String, PathBuf>,
    ) -> Result<Opened, PluginError> {
        if plugin != PLUGIN {
            return Err(PluginError::UnknownPlugin(plugin.to_owned()));
        }
        let path = assets
            .get(MODEL_ASSET)
            .ok_or_else(|| failed(format!("the layer gives no \"{MODEL_ASSET}\" asset")))?;
        let text = std::fs::read_to_string(path)
            .map_err(|error| failed(format!("could not read {}: {error}", path.display())))?;
        let mesh =
            obj::parse(&text).map_err(|error| failed(format!("{}: {error}", path.display())))?;
        let model = Model::new(&mesh);
        self.next += 1;
        let id = ModelId(self.next);
        self.models.insert(id, model);
        Ok(Opened {
            model: id,
            content: scene_model(mesh).into(),
            notices: Vec::new(),
        })
    }

    fn frame(
        &mut self,
        model: ModelId,
        time: f64,
        data: &Value,
        _space: Option<&SpaceInputs>,
    ) -> Result<ContentFrame, PluginError> {
        let opened = self
            .models
            .get(&model)
            .ok_or(PluginError::UnknownModel(model))?;
        let motion = Motion::read(data)?;
        let world = multiply(
            &rotation_y(motion.degrees_at(time)),
            &translation(opened.centre.map(|value| -value)),
        );
        Ok(SceneFrame {
            canvas: None,
            camera: Some(opened.camera()),
            lights: Some(lights()),
            shadow: None,
            bounds: None,
            time,
            draws: vec![DrawState {
                index: 0,
                visible: true,
                world,
                morph_weights: Vec::new(),
                center: None,
                overrides: Default::default(),
                params: None,
            }],
            skins: Vec::new(),
        }
        .into())
    }

    fn close(&mut self, model: ModelId) {
        self.models.remove(&model);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use celesta_plugin::ContentModel;
    use serde_json::json;

    /// A 2 m cube whose middle is at (10, 0, 0).
    const CUBE: &str = "\
v 9 -1 -1\nv 11 -1 -1\nv 11 1 -1\nv 9 1 -1\n\
v 9 -1 1\nv 11 -1 1\nv 11 1 1\nv 9 1 1\n\
f 1 4 3 2\nf 5 6 7 8\nf 1 2 6 5\nf 4 8 7 3\nf 1 5 8 4\nf 2 3 7 6\n";

    /// Where `matrix` takes the point `p`.
    fn transform(matrix: &Matrix, p: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|row| {
            (0..3).map(|k| matrix[k * 4 + row] * p[k]).sum::<f32>() + matrix[12 + row]
        })
    }

    fn near(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4)
    }

    /// The file holding `text`, and the assets naming it.
    fn asset(text: &str) -> (tempfile::TempDir, BTreeMap<String, PathBuf>) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("model.obj");
        std::fs::write(&path, text).unwrap();
        (directory, BTreeMap::from([(MODEL_ASSET.to_owned(), path)]))
    }

    fn opened(provider: &mut ObjProvider, text: &str) -> (ModelId, SceneModel) {
        let (_directory, assets) = asset(text);
        let opened = provider.open(PLUGIN, &assets).unwrap();
        let ContentModel::Scene(model) = opened.content else {
            panic!("an OBJ model is a scene");
        };
        (opened.model, model)
    }

    fn scene(frame: ContentFrame) -> SceneFrame {
        let ContentFrame::Scene(frame) = frame else {
            panic!("an OBJ model is a scene");
        };
        frame
    }

    fn degrees(data: Value, time: f64) -> f64 {
        Motion::read(&data).unwrap().degrees_at(time)
    }

    #[test]
    fn opens_only_its_own_plugin() {
        let (_directory, assets) = asset(CUBE);
        let error = ObjProvider::default().open("other", &assets).unwrap_err();
        assert!(matches!(error, PluginError::UnknownPlugin(_)), "{error}");
    }

    #[test]
    fn needs_a_model_asset_it_can_read() {
        let mut provider = ObjProvider::default();
        let error = provider.open(PLUGIN, &BTreeMap::new()).unwrap_err();
        assert!(error.to_string().contains("\"model\" asset"), "{error}");
        let missing = BTreeMap::from([(MODEL_ASSET.to_owned(), PathBuf::from("/no/such.obj"))]);
        let error = provider.open(PLUGIN, &missing).unwrap_err();
        assert!(error.to_string().contains("/no/such.obj"), "{error}");
        let (_directory, assets) = asset("v 0 0 0\n");
        let error = provider.open(PLUGIN, &assets).unwrap_err();
        assert!(error.to_string().contains("no faces"), "{error}");
    }

    #[test]
    fn the_model_is_one_lit_draw() {
        let (_, model) = opened(&mut ObjProvider::default(), CUBE);
        assert_eq!(model.canvas, CANVAS);
        assert_eq!(model.geometries[0].indices.len(), 36);
        assert_eq!(model.draws.len(), 1);
        let MaterialKind::Custom(material) = &model.materials[0].kind else {
            panic!("the model is drawn with lit.wgsl");
        };
        assert_eq!(material.params.len(), 16);
        assert!(model.materials[0].double_sided);
    }

    #[test]
    fn the_model_is_centred_and_framed() {
        let mut provider = ObjProvider::default();
        let (id, _) = opened(&mut provider, CUBE);
        let frame = scene(provider.frame(id, 0.0, &Value::Null, None).unwrap());
        // The cube's middle is moved to the origin.
        assert!(near(
            transform(&frame.draws[0].world, [10.0, 0.0, 0.0]),
            [0.0; 3]
        ));
        // The camera sees the sphere around it (radius √3) in its height.
        let camera = frame.camera.expect("a model drawn alone has a camera");
        let view = camera.view;
        let Projection::Perspective { yfov, .. } = camera.projection else {
            panic!("a perspective camera");
        };
        let distance = -transform(&view, [0.0; 3])[2];
        assert!(3f32.sqrt() / distance < (yfov / 2.0).sin(), "{distance}");
    }

    #[test]
    fn rotation_is_linear_between_keys_and_held_outside() {
        let data =
            json!({ "rotation": [{ "time": 1.0, "value": 0.0 }, { "time": 2.0, "value": 90.0 }] });
        assert_eq!(degrees(data.clone(), 0.0), 0.0);
        assert_eq!(degrees(data.clone(), 1.5), 45.0);
        assert_eq!(degrees(data.clone(), 3.0), 90.0);
        // 90° about +Y takes +X to −Z.
        let mut provider = ObjProvider::default();
        let (id, _) = opened(&mut provider, CUBE);
        let world = scene(provider.frame(id, 2.0, &data, None).unwrap()).draws[0].world;
        assert!(near(transform(&world, [11.0, 0.0, 0.0]), [0.0, 0.0, -1.0]));
    }

    #[test]
    fn unsorted_keys_are_sorted() {
        let sorted =
            json!({ "rotation": [{ "time": 0.0, "value": 0.0 }, { "time": 1.0, "value": 30.0 }] });
        let unsorted =
            json!({ "rotation": [{ "time": 1.0, "value": 30.0 }, { "time": 0.0, "value": 0.0 }] });
        assert_eq!(degrees(sorted, 0.5), degrees(unsorted, 0.5));
    }

    #[test]
    fn no_data_is_no_turn() {
        assert_eq!(degrees(Value::Null, 5.0), 0.0);
        assert_eq!(degrees(json!({}), 5.0), 0.0);
        assert_eq!(
            degrees(json!({ "rotation": [{ "time": 2.0, "value": 15.0 }] }), 0.0),
            15.0
        );
    }

    #[test]
    fn refuses_data_it_does_not_know() {
        assert!(Motion::read(&json!({ "rotaton": [] })).is_err());
        assert!(Motion::read(&json!({ "rotation": [{ "time": 0.0 }] })).is_err());
        assert!(Motion::read(&json!({ "rotation": 5 })).is_err());
    }

    #[test]
    fn a_time_gives_the_same_frame_again() {
        let mut provider = ObjProvider::default();
        let (id, _) = opened(&mut provider, CUBE);
        let data =
            json!({ "rotation": [{ "time": 0.0, "value": 0.0 }, { "time": 4.0, "value": 360.0 }] });
        let first = provider.frame(id, 1.3, &data, None).unwrap();
        provider.frame(id, 3.0, &data, None).unwrap();
        provider.frame(id, 0.2, &data, None).unwrap();
        assert_eq!(provider.frame(id, 1.3, &data, None).unwrap(), first);
    }

    #[test]
    fn the_sample_model_faces_out() {
        let mesh = obj::parse(include_str!("../models/cube.obj")).unwrap();
        for triangle in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|corner| mesh.positions[triangle[corner] as usize]);
            let ab = std::array::from_fn(|axis| b[axis] - a[axis]);
            let ac = std::array::from_fn(|axis| c[axis] - a[axis]);
            let centroid = std::array::from_fn(|axis| (a[axis] + b[axis] + c[axis]) / 3.0);
            assert!(dot(cross(ab, ac), centroid) > 0.0, "{triangle:?} faces in");
        }
    }

    #[test]
    fn closed_models_are_unknown() {
        let mut provider = ObjProvider::default();
        let (id, _) = opened(&mut provider, CUBE);
        provider.close(id);
        let error = provider.frame(id, 0.0, &Value::Null, None).unwrap_err();
        assert!(matches!(error, PluginError::UnknownModel(_)), "{error}");
    }
}
