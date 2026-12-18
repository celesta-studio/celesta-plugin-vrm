// The plugin's demo: the sample model making one turn in three seconds,
// then holding still for one. Build the plugin, then export it with the
// plugin folder:
//
//   pnpm install && pnpm build
//   celesta export --react demo.tsx demo.mp4 --plugin-dir dist
import { Composition, Rect } from '@celesta.studio/react';
import { Obj } from '@celesta-plugin/example.obj';

export default function Root() {
  return (
    <Composition width={1280} height={720} fps={30} durationInFrames={120}>
      <Rect width={1280} height={720} fill="#26364a" />
      <Obj
        src="./models/cube.obj"
        width={1280}
        rotation={[
          { frame: 0, value: 0 },
          { frame: 90, value: 360 },
        ]}
      />
    </Composition>
  );
}
