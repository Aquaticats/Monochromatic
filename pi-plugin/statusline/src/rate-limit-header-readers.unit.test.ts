import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { normalizeHeaders, } from '../dist/final/node/index.mjs';

await describe({
  name: normalizeHeaders.name,
  children: [
    it({
      name: 'keeps a __proto__ header as an own property on a null-prototype record',
      fn: async () => {
        const normalized = normalizeHeaders(Object.fromEntries([
          [
            '__proto__',
            'stored',
          ],
          [
            'X-Codex-Primary-Used-Percent',
            '50',
          ],
        ],),);

        expect(Object.getPrototypeOf(normalized,),).toBeNull();
        expect(Object.hasOwn(normalized, '__proto__',),).toBe(true,);
        expect(Reflect.get(
          normalized,
          '__proto__',
        ),).toBe('stored',);
        expect(normalized['x-codex-primary-used-percent'],).toBe('50',);
        expect(Reflect.get(
          normalized,
          'toString',
        ),).toBeUndefined();
        expect(Reflect.get(
          {},
          'stored',
        ),).toBeUndefined();
      },
    },),
  ],
},);
