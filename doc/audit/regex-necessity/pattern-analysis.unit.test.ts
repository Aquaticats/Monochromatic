import {
  describe,
  expect,
  it,
} from '../../../package/test-harness/core/dist/final/neutral/index.mjs';

import {
  deriveSketch,
  splitPattern,
  tokenize,
} from './pattern-analysis.mjs';

await describe({
  name: 'pattern-analysis',
  children: [
    it({
      name: 'keeps a named capture group in the capture sketch',
      fn: () => {
        /**
         Named capture group shape from the git-dates slug pattern.
         */
        const pattern = String.raw`/github\.com[:/](?<slug>[^/]+\/[^/.]+)(?:\.git)?$/u`;
        /**
         Split pattern body and flags ready for analysis.
         */
        const { body, flags, dynamic, } = splitPattern(pattern,);
        /**
         Derived replacement sketch for the pattern.
         */
        const derived = deriveSketch({
          atoms: tokenize(body,),
          flags,
          dynamic,
        },);
        expect(derived.shape,).toBe('capture',);
        expect(derived.sketch,).toContain('The pattern captures',);
        expect(derived.sketch,).toContain('(slug)',);
      },
    },),
  ],
},);
