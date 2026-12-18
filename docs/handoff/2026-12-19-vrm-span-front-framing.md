# VRM camera presets fit from the span's front

Devin's review of celesta-studio/celesta-plugin-vrm#4 found that
`camera="face"` cut off the top of the head. This changes how far back
every preset stands; it changes nothing else.

## The problem

A preset frames a vertical span `[y0, y1]` of the avatar at rest, 10%
larger, looking down −Z. It set the eye's distance from the head bone's
depth: `z = head.z + 1.1 (y1 − y0) / 2 / tan 15°`. That fits the span
only at the head bone's depth. Under perspective, a point nearer the
camera looks larger, and the head bone is near the middle of the head, so
the fringe and forehead were larger than the fit allowed for. On the
synthetic avatar the `face` eye was (0, 1.45, 0.616), and the box's top
front edge (y 1.6, z 0.1) landed at 109% of the half-height, past the top
of the canvas. `bust` had the same error, smaller: its top sat at 99% of
the half-height, at the canvas edge instead of inside the margin.

## The rule

The height fits from the span's front: the greatest z of the framing
points at `y0` or above.

`z = front + 1.1 (y1 − y0) / 2 / tan 15°`

- **`bust` and `face`:** the front of what reaches the spine (`bust`) or
  the neck (`face`) or above, so the face, the fringe, and the chest
  count, and the hands, feet, or a prop held below the span do not.
  The bounds' front (`bounds_max.z`) is not used for them: it is the
  frontmost point of the whole avatar and would pull every face and bust
  shot back for a toe or a hand.
- **`full`:** its span is the whole avatar, so its front is the bounds'
  front, from which it already fit the width.
- Every point of the span is then within the 10% margin vertically: a
  point's distance from the span's middle is at most half the span, and
  its depth from the eye at least the front's. The width of `bust` and
  `face` is still not fit, as before.

## Implementation

- `Framing` (`src/camera.rs`) holds `bust` and `face`, each a `Span` of
  `bottom` (the spine's y; the neck's, or without a neck the head's y less
  half the head-to-top distance) and `front`.
- `framing` (`src/model.rs`) finds them on the walk that finds the bounds.
  The walk itself is `rest_points`, which hands each skinned or placed
  vertex to a visitor as a one-point box, and an unskinned draw past
  `FRAMING_VISITS` as the box of its mesh's 8 placed corners; a box
  counts for a span when its top reaches the span's bottom, with its
  front. Without a visible vertex the bones are the points, as for the
  bounds.
- `face` without a neck starts from the bounds' top, unknown until the
  walk ends, so for those avatars `framing` walks a second time for its
  front. Avatars with a neck (nearly all) walk once.
- `preset` takes the span from `Framing` and fits from its front. The
  bottoms are found once, in `framing`, instead of in each frame.

## Eyes on the synthetic avatar

Its Body box is 0.1 deep in front at every height, so each span's front
is 0.1, and each eye moves back by 0.1:

| Preset | Before | After |
| --- | --- | --- |
| `full` | (0, 0.8, 3.2842047) | (0, 0.8, 3.3842047) |
| `bust` | (0, 1.3, 1.2315768) | (0, 1.3, 1.3315768) |
| `face` | (0, 1.45, 0.6157884) | (0, 1.45, 0.7157884) |

On a real avatar the change is the depth of the nose or fringe in front
of the head bone for `face`, and of the chest for `bust`.

## Renders

The synthetic avatar (`SyntheticVrm::avatar()`) drawn by Celesta's GPU
renderer, the plugin's provider answering in process, at frame 0, the
1920×1080 and 1080×1920 canvases drawn at density 0.5, on a dark
background. The before images are from `claude/amazing-kilby-3841ea`
(`5ba4291`).

| | Before | After |
| --- | --- | --- |
| `face`, 16:9 | ![](2026-12-19-vrm-span-front-framing/face-16x9-before.png) | ![](2026-12-19-vrm-span-front-framing/face-16x9-after.png) |
| `face`, 9:16 | ![](2026-12-19-vrm-span-front-framing/face-9x16-before.png) | ![](2026-12-19-vrm-span-front-framing/face-9x16-after.png) |
| `bust`, 16:9 | ![](2026-12-19-vrm-span-front-framing/bust-16x9-before.png) | ![](2026-12-19-vrm-span-front-framing/bust-16x9-after.png) |
| `bust`, 9:16 | ![](2026-12-19-vrm-span-front-framing/bust-9x16-before.png) | ![](2026-12-19-vrm-span-front-framing/bust-9x16-after.png) |
| `full`, 16:9 | ![](2026-12-19-vrm-span-front-framing/full-16x9-before.png) | ![](2026-12-19-vrm-span-front-framing/full-16x9-after.png) |
| `full`, 9:16 | ![](2026-12-19-vrm-span-front-framing/full-9x16-before.png) | ![](2026-12-19-vrm-span-front-framing/full-9x16-after.png) |

## Checks

- `camera::tests::each_preset_keeps_its_span_in_the_frame`: for each
  preset at 16:9 and 9:16, the Body box's corners and edge middles from
  the span's bottom to its top, projected through the frame's view and a
  perspective of its `yfov` and canvas aspect, land within the margin
  (|y| ≤ 1 / 1.1 in normalized device coordinates), the top and bottom
  front edges exactly on it; `full`'s within the canvas's width too. With
  the old rule it fails (`face`'s top lands at 1.085).
- `camera::tests::a_span_fits_from_its_own_front`: a quad held 0.6 in
  front of the hips moves the bounds' front and `full`, not `bust` or
  `face`; held in front of the face (z 0.3), both spans fit from it and it
  lands in the frame.
- `presets_frame_the_humanoid`, `face_without_a_neck_starts_half_the_head_below_it`
  (which checks the second walk's front), `data_as_vrm_sends_it`, and
  `model::tests::rest_frame_skins_to_the_identity` take the new eyes.
- `cargo test`, `cargo fmt --check`,
  `cargo clippy --all-targets --locked -- -D warnings`, and `pnpm test`.
