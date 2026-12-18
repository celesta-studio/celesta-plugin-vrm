// The VRM plugin's demo: Seed-san in full view, relaxed, playing a VRM
// animation once (including its eye movement), nodding once and mouthing the
// vowels. Neither Seed-san nor the animation is in the repository, and the
// demo needs both: see README.md for where to download `Seed-san.vrm` and
// `test.vrma` into assets/. Build the plugin, then export it with the plugin
// folder:
//
//   pnpm install && pnpm build
//   celesta export --react demo.tsx seed-san.mp4 --plugin-dir dist
import { Composition, Rect, useCurrentFrame } from '@celesta.studio/react';
import { Vrm } from '@celesta-plugin/celesta-studio.vrm';

const VOWELS = ['a', 'i', 'u', 'e', 'o'] as const;

function Avatar() {
  const frame = useCurrentFrame();
  // A new vowel every 10 frames.
  const mouth = VOWELS[Math.floor(frame / 10) % VOWELS.length];
  return (
    <Vrm
      src="./assets/Seed-san.vrm"
      camera="full"
      expressions={{ relaxed: 0.3 }}
      mouth={mouth}
      // Needs ./assets/test.vrma (see README.md); the demo does not run without it.
      motion="./assets/test.vrma"
      // A nod from frame 60 to 90, on top of the animation: a negative
      // pitch looks down.
      tracks={{
        head: {
          pitch: [
            { frame: 60, value: 0 },
            { frame: 75, value: -15, easing: 'ease-in-out' },
            { frame: 90, value: 0, easing: 'ease-in-out' },
          ],
        },
      }}
    />
  );
}

export default function Root() {
  return (
    <Composition width={1920} height={1080} fps={30} durationInFrames={120}>
      <Rect width={1920} height={1080} fill="#26364a" />
      <Avatar />
    </Composition>
  );
}
