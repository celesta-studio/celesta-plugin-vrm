//! The file format: Wavefront OBJ's geometry, read into one indexed triangle
//! mesh. It knows nothing of Celesta: replace it with your own format's code
//! or a library.
//!
//! It reads positions (`v`), texture coordinates (`vt`), normals (`vn`), and
//! faces (`f`), whose corners are `v`, `v/vt`, `v//vn`, or `v/vt/vn`, with
//! indices from 1 or, negative, counted back from the latest. A face of more
//! than three corners is split into a fan of triangles from its first. Other
//! statements (objects, groups, smoothing, materials, lines, points) are
//! skipped.

use std::collections::HashMap;
use std::fmt;

/// A triangle mesh: one vertex for each distinct corner, triangles counter-
/// clockwise from the side they face, texture coordinates from the image's
/// top-left (as glTF's and Celesta's are; OBJ's are from its bottom-left).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl Mesh {
    /// The least and greatest corners of the box holding every vertex.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut least = [f32::INFINITY; 3];
        let mut greatest = [f32::NEG_INFINITY; 3];
        for position in &self.positions {
            for axis in 0..3 {
                least[axis] = least[axis].min(position[axis]);
                greatest[axis] = greatest[axis].max(position[axis]);
            }
        }
        (least, greatest)
    }
}

/// Why a file could not be read, and on which line (from 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ObjError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ObjError {}

/// A face's corner: indices from 0 into the positions, texture coordinates,
/// and normals read so far.
type Corner = (usize, Option<usize>, Option<usize>);

/// Reads an OBJ file's text.
pub fn parse(text: &str) -> Result<Mesh, ObjError> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut mesh = Mesh::default();
    // Each distinct corner's vertex in `mesh`. A corner without a normal of
    // its own takes its face's, so it is one vertex only with corners of
    // faces facing the same way: the face normal's bits are part of its key.
    let mut vertices: HashMap<(Corner, Option<[u32; 3]>), u32> = HashMap::new();

    for (number, line) in text.lines().enumerate() {
        let line_number = number + 1;
        let error = |message: String| ObjError {
            line: line_number,
            message,
        };
        // `lines` leaves the `\r` of a CRLF line end; `#` starts a comment.
        let line = line.split('#').next().unwrap_or_default();
        let mut words = line.split_whitespace();
        let Some(statement) = words.next() else {
            continue;
        };
        let words: Vec<&str> = words.collect();
        match statement {
            "v" => positions.push(numbers(&words, 3, statement).map_err(error)?),
            "vn" => normals.push(numbers(&words, 3, statement).map_err(error)?),
            "vt" => {
                // `vt u [v [w]]`: v from the bottom, 0 when absent.
                let [u, v]: [f32; 2] = if words.len() == 1 {
                    let [u] = numbers(&words, 1, statement).map_err(error)?;
                    [u, 0.0]
                } else {
                    numbers(&words[..2.min(words.len())], 2, statement).map_err(error)?
                };
                uvs.push([u, 1.0 - v]);
            }
            "f" => {
                if words.len() < 3 {
                    return Err(error(format!(
                        "a face needs at least 3 corners, not {}",
                        words.len()
                    )));
                }
                let corners = words
                    .iter()
                    .map(|word| corner(word, [positions.len(), uvs.len(), normals.len()]))
                    .collect::<Result<Vec<Corner>, String>>()
                    .map_err(error)?;
                let face_normal = face_normal(&corners, &positions);
                for second in 1..corners.len() - 1 {
                    for index in [0, second, second + 1] {
                        let corner = corners[index];
                        let facing = corner.2.is_none().then(|| face_normal.map(f32::to_bits));
                        let vertex = *vertices.entry((corner, facing)).or_insert_with(|| {
                            let (position, uv, normal) = corner;
                            mesh.positions.push(positions[position]);
                            mesh.uvs.push(uv.map_or([0.0, 0.0], |uv| uvs[uv]));
                            mesh.normals
                                .push(normal.map_or(face_normal, |n| normals[n]));
                            (mesh.positions.len() - 1) as u32
                        });
                        mesh.indices.push(vertex);
                    }
                }
            }
            _ => {}
        }
    }
    if mesh.indices.is_empty() {
        return Err(ObjError {
            line: text.lines().count(),
            message: "the file has no faces".into(),
        });
    }
    Ok(mesh)
}

/// `count` finite numbers from `words`; more are allowed and skipped (a
/// vertex's optional `w` or color).
fn numbers<const N: usize>(
    words: &[&str],
    count: usize,
    statement: &str,
) -> Result<[f32; N], String> {
    if words.len() < count {
        return Err(format!(
            "{statement} needs {count} numbers, not {}",
            words.len()
        ));
    }
    let mut values = [0.0; N];
    for (value, word) in values.iter_mut().zip(words) {
        *value = word
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite())
            .ok_or_else(|| format!("{statement}: {word:?} is not a finite number"))?;
    }
    Ok(values)
}

/// One `v`, `v/vt`, `v//vn`, or `v/vt/vn` corner, against the counts of
/// positions, texture coordinates, and normals read so far.
fn corner(word: &str, counts: [usize; 3]) -> Result<Corner, String> {
    let mut parts = word.split('/');
    let index = |part: Option<&str>, count: usize, what: &str| -> Result<Option<usize>, String> {
        let Some(part) = part.filter(|part| !part.is_empty()) else {
            return Ok(None);
        };
        let number: i64 = part
            .parse()
            .map_err(|_| format!("{word:?}: {part:?} is not an index"))?;
        // 1 is the first, -1 the latest.
        let resolved = match number {
            1.. => number - 1,
            ..0 => count as i64 + number,
            0 => -1,
        };
        if resolved < 0 || resolved >= count as i64 {
            return Err(format!(
                "{word:?}: {what} {number} is not one of the {count} read so far"
            ));
        }
        Ok(Some(resolved as usize))
    };
    let position = index(parts.next(), counts[0], "position")?
        .ok_or_else(|| format!("{word:?}: a corner needs a position"))?;
    let uv = index(parts.next(), counts[1], "texture coordinate")?;
    let normal = index(parts.next(), counts[2], "normal")?;
    if parts.next().is_some() {
        return Err(format!("{word:?}: a corner has at most 3 indices"));
    }
    Ok((position, uv, normal))
}

/// The face's outward normal by Newell's method, which a polygon that is not
/// quite flat still gets one from; +Y for a face with no area.
fn face_normal(corners: &[Corner], positions: &[[f32; 3]]) -> [f32; 3] {
    let mut normal = [0.0f32; 3];
    for (index, &(current, _, _)) in corners.iter().enumerate() {
        let (a, b) = (
            positions[current],
            positions[corners[(index + 1) % corners.len()].0],
        );
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let length = normal.iter().map(|value| value * value).sum::<f32>().sqrt();
    if length > 0.0 && length.is_finite() {
        normal.map(|value| value / length)
    } else {
        [0.0, 1.0, 0.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRIANGLE: &str = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";

    #[test]
    fn a_triangle() {
        let mesh = parse(TRIANGLE).unwrap();
        assert_eq!(
            mesh.positions,
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        );
        assert_eq!(mesh.indices, [0, 1, 2]);
        assert_eq!(mesh.bounds(), ([0.0, 0.0, 0.0], [1.0, 1.0, 0.0]));
    }

    #[test]
    fn a_quad_is_two_triangles() {
        let mesh = parse("v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n").unwrap();
        assert_eq!(mesh.positions.len(), 4);
        assert_eq!(mesh.indices, [0, 1, 2, 0, 2, 3]);
    }

    #[test]
    fn corner_forms() {
        let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0.25 0.75\nvn 0 0 -1\n";
        for face in [
            "f 1 2 3",
            "f 1/1 2/1 3/1",
            "f 1//1 2//1 3//1",
            "f 1/1/1 2/1/1 3/1/1",
        ] {
            let mesh = parse(&format!("{text}{face}\n")).unwrap();
            assert_eq!(mesh.indices, [0, 1, 2], "{face}");
            let with_uv = face.contains("/1 ") && !face.contains("//");
            assert_eq!(
                mesh.uvs[0],
                if with_uv { [0.25, 0.25] } else { [0.0, 0.0] },
                "{face}"
            );
            // The file's normal where the corner names one, else the face's.
            let normal = if face.contains("/1/1") || face.contains("//") {
                -1.0
            } else {
                1.0
            };
            assert_eq!(mesh.normals[0], [0.0, 0.0, normal], "{face}");
        }
    }

    #[test]
    fn negative_indices() {
        let absolute = parse("v 0 0 0\nv 1 0 0\nv 0 1 0\nv 9 9 9\nf 1 2 3\n").unwrap();
        let relative = parse("v 0 0 0\nv 1 0 0\nv 0 1 0\nv 9 9 9\nf -4 -3 -2\n").unwrap();
        assert_eq!(relative, absolute);
    }

    #[test]
    fn crlf_and_comments_read_the_same() {
        let messy = "# a comment\r\nv 0 0 0 \r\nv\t1 0 0\r\n\r\nv 0 1 0 # top\r\no thing\r\ng group\r\ns 1\r\nusemtl red\r\nf 1 2 3\r\n";
        assert_eq!(parse(messy).unwrap(), parse(TRIANGLE).unwrap());
    }

    #[test]
    fn missing_normals_are_the_face_normal() {
        let mesh = parse(TRIANGLE).unwrap();
        assert_eq!(mesh.normals, [[0.0, 0.0, 1.0]; 3]);
        // Wound the other way, it faces the other way.
        let back = parse("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 3 2\n").unwrap();
        assert_eq!(back.normals, [[0.0, 0.0, -1.0]; 3]);
    }

    #[test]
    fn uvs_flip_to_top_left() {
        let mesh =
            parse("v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 0\nvt 1 0\nvt 0 1\nf 1/1 2/2 3/3\n").unwrap();
        assert_eq!(mesh.uvs, [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0]]);
    }

    #[test]
    fn shared_corners_are_one_vertex() {
        let mesh = parse("v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3\nf 1 3 4\n").unwrap();
        assert_eq!(mesh.positions.len(), 4);
    }

    #[test]
    fn faces_facing_apart_do_not_share_a_corner() {
        // Two faces of a box meeting at an edge, without normals: each
        // corner keeps its own face's normal, so the edge stays sharp.
        let mesh =
            parse("v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nv 1 0 -1\nv 1 1 -1\nf 1 2 3 4\nf 2 5 6 3\n")
                .unwrap();
        assert_eq!(mesh.positions.len(), 8);
        for (index, normal) in mesh.normals.iter().enumerate() {
            let expected = if index < 4 {
                [0.0, 0.0, 1.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            assert_eq!(*normal, expected, "vertex {index}");
        }
    }

    #[test]
    fn refuses_no_faces() {
        let error = parse("v 0 0 0\nv 1 0 0\n").unwrap_err();
        assert_eq!(error.to_string(), "line 2: the file has no faces");
    }

    #[test]
    fn refuses_an_index_out_of_range() {
        let error = parse("v 0 0 0\nv 1 0 0\nf 1 2 3\n").unwrap_err();
        assert_eq!(error.line, 3);
        assert!(error.message.contains("position 3"), "{error}");
        assert!(parse("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 0 1 2\n").is_err());
        assert!(parse("v 0 0 0\nv 1 0 0\nv 0 1 0\nf -4 1 2\n").is_err());
    }

    #[test]
    fn refuses_nan() {
        let error = parse("v 0 0 0\nv nan 0 0\nv 0 1 0\nf 1 2 3\n").unwrap_err();
        assert_eq!(error.line, 2);
        assert!(parse("v 0 0 0\nv inf 0 0\nv 0 1 0\nf 1 2 3\n").is_err());
    }

    #[test]
    fn refuses_a_face_of_two_corners() {
        assert_eq!(parse("v 0 0 0\nv 1 0 0\nf 1 2\n").unwrap_err().line, 3);
    }
}
