import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  pinTsgolintBackend,
  TSGOLINT_PATH_ENVIRONMENT_VARIABLE,
} from '../dist/final/node/testing.mjs';

await describe({
  name: pinTsgolintBackend.name,
  children: [
    it({
      name: 'pins the repository tsgolint executable when the caller set no path',
      fn: async () => {
        /**
         Environment with no backend override, so the helper chooses one.
         */
        const pinned = await pinTsgolintBackend({ PATH: '/usr/bin', },);
        expect(pinned[TSGOLINT_PATH_ENVIRONMENT_VARIABLE],).toContain('/node_modules/.bin/tsgolint',);
        expect(pinned.PATH,).toBe('/usr/bin',);
      },
    },),
    it({
      name: 'keeps a caller-chosen backend path untouched',
      fn: async () => {
        /**
         Caller environment that already names the linter it wants.
         */
        const pinned = await pinTsgolintBackend({
          [TSGOLINT_PATH_ENVIRONMENT_VARIABLE]: '/custom/tsrs-lint',
        },);
        expect(pinned[TSGOLINT_PATH_ENVIRONMENT_VARIABLE],).toBe('/custom/tsrs-lint',);
      },
    },),
  ],
},);
