/**
 The subset options every font subset call in this package uses.
 
 STAT is dropped outright: hb-subset-wasm compiles HarfBuzz with
 `HB_NO_STYLE`, which removes the subset planner's STAT name-ID closure
 while STAT itself still passes through, so STAT's axis and axis-value
 entries end up pointing at pruned name records and Firefox's font
 sanitizer logs `STAT: Invalid nameID` console errors before discarding
 the table anyway. STAT is style-mapping metadata no browser renders from
 (fvar/gvar carry the variable axes), so shipping without it leaves
 the same browser rendering while removing the dangling references and
 Firefox's console errors. The subset is then nonconformant as a variable
 font, the tradeoff recorded with the full trace and alternatives in
 `doc/troubleshooting/hb-subset-stat-dangling-nameids.md`.
 
 @module
 */

import type { SubsetOptions, } from 'hb-subset-wasm';

/**
 Builds the options for one fatal-free `hb-subset-wasm` subset call.
 
 @param text - characters or codepoints to retain in the subset
 
 @returns options passed to `subset()`
 
 @example
 ```ts
 const options = fontSubsetOptions({ text: 'Hello' });
 ```
 */
export function fontSubsetOptions({
  text,
}: {
  readonly text: string;
},): SubsetOptions {
  return {
    text,
    layoutFeatures: '*',
    dropTables: ['STAT',],
  };
}
