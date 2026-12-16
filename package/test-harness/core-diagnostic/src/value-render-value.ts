/**
 Value dispatch for the iterative one-line renderer: turns one value into
 render instructions for its kind.

 @module
 */

import {
  arrayLikeEntries,
  byteEntries,
  dateText,
  dateValue,
  enumerableKeys,
  functionText,
  mapEntries,
  numberText,
  regExpText,
  setEntries,
} from './value-entries.ts';
import {
  renderErrorInto,
} from './value-render-error.ts';
import {
  openContainer,
  pushListFrames,
  pushMapFrames,
  pushRecordFrames,
  type RenderState,
} from './value-render-frames.ts';
import {
  BYTE_KINDS,
  valueKind,
} from './value-kind.ts';

//region One-line value render

/**
 Renders one value into the shared state,
 pushing its instructions and any cycle entry onto the work stack.

 @param value - value to render

 @param state - shared walk state

 @mutates value - Rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates state - Pushes instructions, output text, and open entries.
 
 @example
 ```ts
 renderValueInto({ value: 1, state, });
 ```
 */
export function renderValueInto({
  value,
  state,
}: {
  readonly value: unknown;
  readonly state: RenderState;
},): void {
  if (value === null) {
    state.parts
      .push('null',);
    return;
  }
  if ((typeof value) === 'string') {
    state.parts
      .push(JSON.stringify(value,),);
    return;
  }
  if ((typeof value) === 'number') {
    state.parts
      .push(numberText(value,),);
    return;
  }
  if ((typeof value) === 'bigint') {
    state.parts
      .push(`${value.toString()}n`,);
    return;
  }
  if ((typeof value) === 'symbol') {
    state.parts
      .push(String(value,),);
    return;
  }
  if ((typeof value) === 'function') {
    state.parts
      .push(functionText({
        name: value.name,
      },),);
    return;
  }
  if (value === undefined) {
    state.parts
      .push('undefined',);
    return;
  }
  if ((typeof value) === 'boolean') {
    state.parts
      .push(value ? 'true' : 'false',);
    return;
  }
  if ((typeof value) !== 'object') {
    throw new Error(`unreachable: typeof ${typeof value} was not handled`,);
  }
  if (state.openSet
    .has(value,)) {
    state.parts
      .push('[Circular]',);
    return;
  }
  /**
   Kind of the value,
   read once so every dispatch below compares against one label.
   */
  const kind = valueKind(value,);
  if (kind === 'Array') {
    openContainer({
      state,
      value,
    },);
    pushListFrames({
      state,
      prefix: '[ ',
      entries: arrayLikeEntries(value,),
    },);
    return;
  }
  if (kind === 'Arguments') {
    openContainer({
      state,
      value,
    },);
    pushListFrames({
      state,
      prefix: 'Arguments[ ',
      entries: arrayLikeEntries(value,),
    },);
    return;
  }
  if (BYTE_KINDS.has(kind,)) {
    openContainer({
      state,
      value,
    },);
    pushListFrames({
      state,
      prefix: `${kind}[ `,
      entries: byteEntries(value,),
    },);
    return;
  }
  if (kind.endsWith('Array',)) {
    openContainer({
      state,
      value,
    },);
    pushListFrames({
      state,
      prefix: `${kind}[ `,
      entries: arrayLikeEntries(value,),
    },);
    return;
  }
  if (kind === 'Map') {
    openContainer({
      state,
      value,
    },);
    pushMapFrames({
      state,
      entries: mapEntries(value,),
    },);
    return;
  }
  if (kind === 'Set') {
    openContainer({
      state,
      value,
    },);
    pushListFrames({
      state,
      prefix: 'Set[ ',
      entries: setEntries(value,),
    },);
    return;
  }
  if (kind === 'Date') {
    state.parts
      .push(dateText(dateValue(value,),),);
    return;
  }
  if (kind === 'RegExp') {
    state.parts
      .push(regExpText(value,),);
    return;
  }
  if (Error.isError(value,)) {
    renderErrorInto({
      value,
      state,
    },);
    return;
  }
  if ((kind === 'String') || (kind === 'Number')
    || (kind === 'Boolean')) {
    openContainer({
      state,
      value,
    },);
    state.stack
      .push(
      {
        kind: 'text',
        text: ']',
      },
      {
        kind: 'value',
        value: (value as { readonly valueOf: () => unknown; }).valueOf(),
      },
      {
        kind: 'text',
        text: `[${kind}: `,
      }
      );
    return;
  }
  if ((kind === 'Promise') || (kind === 'WeakMap')
    || (kind === 'WeakSet')) {
    state.parts
      .push(`[${kind}]`,);
    return;
  }
  openContainer({
    state,
    value,
  },);
  pushRecordFrames({
    state,
    source: value,
    keys: enumerableKeys(value,),
  },);
}


//endregion One-line value render
