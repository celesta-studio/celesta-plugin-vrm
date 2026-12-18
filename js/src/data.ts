// What `<Obj>` sends as its layer's data: plain values, with nothing of
// Celesta's, so the tests run without Celesta's packages. The plugin's
// program reads it (`Motion` in src/lib.rs).

/** The turn in degrees at a frame of the enclosing sequence. */
export interface ObjKeyframe {
  frame: number;
  value: number;
}

/** The motion `<Obj>` takes. */
export interface ObjMotion {
  /**
   * The turn about the model's upright axis, in degrees, counter-clockwise
   * seen from above: one number for the whole sequence, or keyframes on the
   * sequence's frames, linear between them and held before the first and
   * after the last.
   */
  rotation?: number | ObjKeyframe[];
}

/**
 * What the plugin reads: the turn's keys, in seconds. A type, not an
 * interface, so it is a JSON value `<PluginLayer>`'s `data` takes.
 */
export type ObjData = {
  rotation: { time: number; value: number }[];
};

/** The layer's data, or `undefined` when there is no motion. */
export function objData({ rotation }: ObjMotion, fps: number): ObjData | undefined {
  if (rotation === undefined) return undefined;
  if (typeof rotation === 'number') return { rotation: [{ time: 0, value: rotation }] };
  if (rotation.length === 0) return undefined;
  return {
    rotation: [...rotation].sort((a, b) => a.frame - b.frame).map((key) => ({ time: key.frame / fps, value: key.value })),
  };
}
