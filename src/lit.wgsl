// The model's material, written against Celesta's scene material interface:
// one color, lit by the frame's main light and its ambient light. Celesta
// declares `frame`, `draw`, `params`, `Fragment`, and `ambient_light` before
// this code.

// `material_params` in `lib.rs`: 16 bytes.
struct Params {
    // The surface's linear RGB; `a` unused.
    color: vec4f,
};

// The model is drawn from both sides (an OBJ file says nothing of which
// faces are closed), so a back face is lit as the side it shows.
fn material_fragment(fragment: Fragment) -> vec4f {
    let n = select(-fragment.normal, fragment.normal, fragment.front_facing);
    // Black when the frame has no lights.
    let light = frame.lights[0];
    let diffuse = max(dot(n, light.to_light.xyz), 0.0) * light.color.rgb;
    return vec4f(params.color.rgb * (diffuse + ambient_light(n)), 1.0);
}
