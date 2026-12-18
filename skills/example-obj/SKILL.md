---
name: example-obj
description: Draw a Wavefront OBJ model (.obj) as a 3D layer in a Celesta video, turned by keyframes. Use when a project imports `@celesta-plugin/example.obj` (Obj) or uses a .obj file.
---

# OBJ models for Celesta (`@celesta-plugin/example.obj`)

The `example.obj` plugin draws a Wavefront OBJ model as a 3D layer: one
light grey-blue surface, lit from above, seen from the front and a little
above and to the right, with the whole model in view at any turn.

```tsx
import { Obj } from '@celesta-plugin/example.obj';

<Obj src="./models/cube.obj" x={0} y={0} width={1280} />;
```

## Props

- `src`: the `.obj` file. Its positions, texture coordinates, normals, and
  faces are read; materials (`mtllib`, `usemtl`), lines, and points are not.
- `rotation`: the turn about the model's upright axis, in degrees,
  counter-clockwise seen from above. One number holds for the whole
  sequence; keyframes `{ frame, value }` on the sequence's frames are linear
  between them and held before the first and after the last.
- The other props place the layer, as any layer's do. The layer is
  1280x720: give `width`, or `width` and `height` at 16:9.

```tsx
<Obj
  src="./models/cube.obj"
  rotation={[
    { frame: 0, value: 0 },
    { frame: 90, value: 360 },
  ]}
/>
```

## Errors

A file that cannot be read, has no faces, names a vertex it has not
defined, or holds a number that is not finite is refused, and the layer's
error names the file and the line.
