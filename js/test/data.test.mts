// What `<Obj>` sends as its layer's data.

import assert from 'node:assert/strict';
import { test } from 'vitest';

import { objData } from '../src/data.ts';

test('no_rotation_sends_no_data', () => {
  assert.equal(objData({}, 30), undefined);
  assert.equal(objData({ rotation: [] }, 30), undefined);
});

test('a_number_is_held_from_0_s', () => {
  assert.deepEqual(objData({ rotation: 45 }, 30), { rotation: [{ time: 0, value: 45 }] });
});

test('keys_are_sorted_and_in_seconds', () => {
  const data = objData(
    {
      rotation: [
        { frame: 60, value: 180 },
        { frame: 0, value: 0 },
        { frame: 15, value: 90 },
      ],
    },
    30,
  );
  assert.deepEqual(data, {
    rotation: [
      { time: 0, value: 0 },
      { time: 0.5, value: 90 },
      { time: 2, value: 180 },
    ],
  });
});

test('the_keys_given_are_left_as_they_are', () => {
  const rotation = [
    { frame: 30, value: 90 },
    { frame: 0, value: 0 },
  ];
  objData({ rotation }, 30);
  assert.deepEqual(rotation, [
    { frame: 30, value: 90 },
    { frame: 0, value: 0 },
  ]);
});
