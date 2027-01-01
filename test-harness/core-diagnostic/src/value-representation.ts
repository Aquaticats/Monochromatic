/**
 Public one-line render entry point and the value entry reader re-exports
 used by the failure difference walker in `value-difference.ts`.

 Value kinds and comparison roles live in `value-kind.ts`;
 side summaries for kind mismatches live in `value-side-summary.ts`.

 @module
 */

import {
  renderValueInner,
} from './value-render-walk.ts';

export {
  UNREPRESENTABLE,
  arrayLikeEntries,
  byteEntries,
  enumerableKeys,
  mapEntries,
  setEntries,
} from './value-entries.ts';

//region One-line value render

/**
 Renders one value on a single line,
 never throwing and never containing a line break,
 so one difference stays one log line.

 Strings quote and escape,
 zero keeps its sign,
 cycles mark `[Circular]`,
 and a getter that throws renders `[unrepresentable]`.

 @param value - value to render

 @returns Single-line rendering

 @mutates value - Rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @example
 ```ts
 renderValue({ naps: 2, },); // '{ naps: 2 }'
 renderValue('a\nb',);       // '"a\\nb"'
 ```
 */
export function renderValue(value: unknown,): string {
  try {
    return renderValueInner(value,);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return '[unrepresentable]';
  }
}

//endregion One-line value render
