import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  pinTypeAwareBackend,
  TYPE_AWARE_BACKEND_ENVIRONMENT_VARIABLE,
} from '../dist/final/node/testing.mjs';

await describe({
  name: pinTypeAwareBackend.name,
  children: [
    it({
      name: 'pins the repository tsrs-lint executable when the caller set no path',
      fn: async () => {
        /**
         Environment with no backend override, so the helper chooses one.
         */
        const pinned = await pinTypeAwareBackend({ PATH: '/usr/bin', },);
        expect(pinned[TYPE_AWARE_BACKEND_ENVIRONMENT_VARIABLE],).toContain('/node_modules/.bin/tsrs-lint',);
        expect(pinned.PATH,).toBe('/usr/bin',);
      },
    },),
    it({
      name: 'keeps a caller-chosen backend path untouched',
      fn: async () => {
        /**
         Caller environment that already names the linter it wants.
         */
        const pinned = await pinTypeAwareBackend({
          [TYPE_AWARE_BACKEND_ENVIRONMENT_VARIABLE]: '/custom/tsrs-lint',
        },);
        expect(pinned[TYPE_AWARE_BACKEND_ENVIRONMENT_VARIABLE],).toBe('/custom/tsrs-lint',);
      },
    },),
  ],
},);
