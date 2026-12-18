// The plugin's component, imported by entries as
// `@celesta-plugin/example.obj`. `<Obj>` draws a Wavefront OBJ model
// (`.obj`) as one layer: plugin content for plugin `example.obj`, which the
// plugin's program (src/lib.rs) turns into a 3D scene. The layer is
// 1280x720, plugin.json's component `aspect`.
//
// Like everything in a composition, the layer depends only on the frame: its
// `time` is the enclosing sequence's, and the turn is keyframed on it.

import * as React from 'react';

import { PluginLayer, useVideoConfig } from '@celesta.studio/react';
import type { AssetInput, CommonProps } from '@celesta.studio/react';

import { objData } from './data.ts';
import type { ObjMotion } from './data.ts';

export { objData } from './data.ts';
export type { ObjData, ObjKeyframe, ObjMotion } from './data.ts';

// `rotation` is the model's turn (ObjMotion), not the layer's 2D rotation
// that the other components' CommonProps give.
export interface ObjProps extends Omit<CommonProps, 'rotation'>, ObjMotion {
  /** The model: an .obj file. */
  src: AssetInput;
}

export function Obj({ src, rotation, ...common }: ObjProps): React.ReactElement {
  const { fps } = useVideoConfig();
  const data = objData({ rotation }, fps);
  return React.createElement(PluginLayer, {
    ...common,
    plugin: 'example.obj',
    assets: { model: src },
    ...(data ? { data } : {}),
  });
}
