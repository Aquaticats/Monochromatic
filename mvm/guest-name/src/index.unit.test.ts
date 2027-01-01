/**
 Exercise the built name checker at both the path and command boundaries.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isVmNameChar, validateName, } from '../dist/final/node/index.mjs';

await describe({
  name: 'local virtual machine names',
  children: [
    it({
      name: 'accepts one letter or digit first and punctuation after it',
      fn: async () => {
        for (const name of ['a', 'Z', '0', 'z_-A9', 'Local-machine_1', '9_',])
          expect(() => validateName(name,),).not.toThrow();
        for (const c of ['a', 'B', '5', '_', '-',])
          expect(isVmNameChar(c,),).toBe(true,);
      },
    },),
    it({
      name: 'requires exactly one allowed character in a name body',
      fn: async () => {
        for (const c of ['', 'ab', 'x/', '/', '\\', '.', '\n', '\0', 'é',])
          expect(isVmNameChar(c,),).toBe(false,);
      },
    },),
    it({
      name: 'keeps the command diagnostic for empty names, punctuation, path syntax and shell separators',
      fn: async () => {
        for (const name of ['', '-option', '_private', '.', '..', '../guest', 'a/b', String.raw`a\b`, 'a b', 'a.b',
          'x\n', 'g\0x', 'a;echo', 'bad|name', "guest'", 'g"', 'xé', 'é',]) {
          expect(() => validateName(name,),).toThrow(
            `invalid VM name: ${name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)`,
          );
        }
      },
    },),
  ],
},);
