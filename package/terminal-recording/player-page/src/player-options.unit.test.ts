/**
 Unit coverage for the options passed to asciinema-player.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  playerOptions,
} from '../dist/final/node/index.mjs';

/**
 Example options used by the cases.
 */
const OPTIONS = playerOptions({
  theme: 'solarized-light',
  speed: 2,
  startAt: 1.5,
},);

await describe({
  name: playerOptions.name,
  children: [
    it({
      name: 'never carries an autoPlay or autoplay key',
      fn: async () => {
        expect('autoPlay' in OPTIONS,).toBe(false,);
        expect('autoplay' in OPTIONS,).toBe(false,);
      },
    },),
    it({
      name: 'passes the requested theme, speed and start time with preload on',
      fn: async () => {
        expect(OPTIONS,).toStrictEqual({
          preload: true,
          speed: 2,
          startAt: 1.5,
          theme: 'solarized-light',
          controls: 'auto',
          fit: 'width',
        },);
      },
    },),
    it({
      name: 'keeps the start time at zero for a fresh player',
      fn: async () => {
        expect(
          playerOptions({ theme: 'solarized-dark', speed: 1, startAt: 0, },).startAt,
        ).toBe(0,);
      },
    },),
  ],
},);
