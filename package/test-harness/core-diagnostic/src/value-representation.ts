/**
 One-line renders and enumerable-key reads for the failure difference
 walker in `value-difference.ts`.

 Value kinds and comparison roles live in `value-kind.ts`;
 side summaries for kind mismatches live in `value-side-summary.ts`.

 @module
 */

import {
  readPropertyOutcome,
} from './harness-frames.ts';
import {
  BYTE_KINDS,
  valueKind,
} from './value-kind.ts';

/**
 Marker rendered in place of a value whose read or rendering throws,
 so one hostile getter or proxy trap never derails the failure formatter.
 */
export const UNREPRESENTABLE = '[unrepresentable]';

//region One-line value render

/**
 Instruction on the iterative render stack.
 */
type RenderFrame =
  | {
    readonly kind: 'value';
    readonly value: unknown;
  }
  | {
    readonly kind: 'boundedValue';
    readonly value: unknown;
  }
  | {
    readonly kind: 'text';
    readonly text: string;
  }
  | {
    readonly kind: 'propertyValue';
    readonly source: object;
    readonly key: string | symbol;
  }
  | {
    readonly kind: 'popOpen';
    readonly value: object;
  }
  | {
    readonly kind: 'closeBoundary';
  };

/**
 Mutable walk state shared by the iterative render loop.
 */
type RenderState = {
  readonly parts: string[];
  readonly stack: RenderFrame[];
  readonly openStack: object[];
  readonly openSet: Set<object>;
  readonly boundaries: {
    readonly stackLength: number;
    readonly partsLength: number;
    readonly openDepth: number;
  }[];
};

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
    return UNREPRESENTABLE;
  }
}

/**
 Iterative worker behind {@link renderValue},
 carrying the container stack so a self-referential value marks its cycle
 instead of recursing forever and a deep spine never overflows the call stack.

 @param value - value to render

 @returns Single-line rendering

 @mutates value - Rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 */
function renderValueInner(value: unknown,): string {
  const state: RenderState = {
    parts: [],
    stack: [
      {
        kind: 'value',
        value,
      },
    ],
    openStack: [],
    openSet: new Set(),
    boundaries: [],
  };

  while (state.stack.length > 0) {
    const frame = state.stack.pop();
    if (frame === undefined)
      continue;
    try {
      processRenderFrame({
        frame,
        state,
      },);
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      const boundary = state.boundaries[state.boundaries.length - 1];
      if (boundary === undefined)
        throw error;
      state.stack.length = boundary.stackLength;
      state.parts.length = boundary.partsLength;
      while (state.openStack.length > boundary.openDepth) {
        const opened = state.openStack.pop();
        if (opened !== undefined)
          state.openSet.delete(opened,);
      }
      state.boundaries.pop();
      state.parts.push(UNREPRESENTABLE,);
    }
  }

  return state.parts.join('',);
}

/**
 Processes one instruction on the iterative render stack.
 
 @param frame - instruction to execute

 @param state - shared walk state

 @mutates state - Pushes instructions, output text, open entries, and boundaries.

 @mutates frame.value - Value frames may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 */
function processRenderFrame({
  frame,
  state,
}: {
  readonly frame: RenderFrame;
  readonly state: RenderState;
},): void {
  if (frame.kind === 'text') {
    state.parts.push(frame.text,);
    return;
  }
  if (frame.kind === 'closeBoundary') {
    state.boundaries.pop();
    return;
  }
  if (frame.kind === 'popOpen') {
    state.openStack.pop();
    state.openSet.delete(frame.value,);
    return;
  }
  if (frame.kind === 'propertyValue') {
    const read = readPropertyOutcome({
      source: frame.source,
      key: frame.key,
    },);
    if (!read.readable) {
      state.parts.push(UNREPRESENTABLE,);
      return;
    }
    state.stack.push({
      kind: 'boundedValue',
      value: read.value,
    },);
    return;
  }
  if (frame.kind === 'boundedValue') {
    state.boundaries.push({
      stackLength: state.stack.length,
      partsLength: state.parts.length,
      openDepth: state.openStack.length,
    },);
    state.stack.push({ kind: 'closeBoundary', },);
  }
  renderValueInto({
    value: frame.value,
    state,
  },);
}

/**
 Renders one value into the shared state,
 pushing its instructions and any cycle entry onto the work stack.

 @param value - value to render

 @param state - shared walk state

 @mutates value - Rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates state - Pushes instructions, output text, and open entries.
 */
function renderValueInto({
  value,
  state,
}: {
  readonly value: unknown;
  readonly state: RenderState;
},): void {
  if (value === null) {
    state.parts.push('null',);
    return;
  }
  if ((typeof value) === 'string') {
    state.parts.push(JSON.stringify(value,),);
    return;
  }
  if ((typeof value) === 'number') {
    state.parts.push(numberText(value,),);
    return;
  }
  if ((typeof value) === 'bigint') {
    state.parts.push(`${value.toString()}n`,);
    return;
  }
  if ((typeof value) === 'symbol') {
    state.parts.push(String(value,),);
    return;
  }
  if ((typeof value) === 'function') {
    state.parts.push(functionText({
      name: value.name,
    },),);
    return;
  }
  if (value === undefined) {
    state.parts.push('undefined',);
    return;
  }
  if ((typeof value) === 'boolean') {
    state.parts.push(value ? 'true' : 'false',);
    return;
  }
  if ((typeof value) !== 'object') {
    throw new Error(`unreachable: typeof ${typeof value} was not handled`,);
  }
  if (state.openSet.has(value,)) {
    state.parts.push('[Circular]',);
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
    state.parts.push(dateText(dateValue(value,),),);
    return;
  }
  if (kind === 'RegExp') {
    state.parts.push(regExpText(value,),);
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
    state.stack.push({ kind: 'text', text: ']', },);
    state.stack.push({
      kind: 'value',
      value: (value as { readonly valueOf: () => unknown; }).valueOf(),
    },);
    state.stack.push({ kind: 'text', text: `[${kind}: `, },);
    return;
  }
  if ((kind === 'Promise') || (kind === 'WeakMap')
    || (kind === 'WeakSet')) {
    state.parts.push(`[${kind}]`,);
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

/**
 Opens one container so a child pointing back at it reads `[Circular]`,
 and schedules its close after the container's children.

 @param state - shared walk state

 @param value - container being rendered

 @mutates state - Adds the container to the open stack and pushes its close instruction.

 @mutates value - Key and entry reads may invoke proxy traps.
 */
function openContainer({
  state,
  value,
}: {
  readonly state: RenderState;
  readonly value: object;
},): void {
  state.openStack.push(value,);
  state.openSet.add(value,);
  state.stack.push({
    kind: 'popOpen',
    value,
  },);
}

/**
 Pushes instructions rendering a list body in execution order.

 @param state - shared walk state

 @param prefix - opening bracket text

 @param entries - entries to render

 @mutates state - Pushes the bracket, entries, and separators onto the stack.

 @mutates entries - Entry rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 */
function pushListFrames({
  state,
  prefix,
  entries,
}: {
  readonly state: RenderState;
  readonly prefix: string;
  readonly entries: readonly unknown[];
},): void {
  state.stack.push({ kind: 'text', text: ' ]', },);
  for (let index = entries.length - 1; index >= 0; index -= 1) {
    state.stack.push({
      kind: 'value',
      value: entries[index],
    },);
    if (index > 0)
      state.stack.push({ kind: 'text', text: ', ', },);
  }
  state.stack.push({ kind: 'text', text: prefix, },);
}

/**
 Pushes instructions rendering a map body in execution order.

 @param state - shared walk state

 @param entries - map to render

 @mutates state - Pushes the map bracket, keys, values, and separators onto the stack.

 @mutates entries - Key and value rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 */
function pushMapFrames({
  state,
  entries,
}: {
  readonly state: RenderState;
  readonly entries: ReadonlyMap<unknown, unknown>;
},): void {
  const pairs = [...entries,];
  state.stack.push({ kind: 'text', text: ' }', },);
  for (let index = pairs.length - 1; index >= 0; index -= 1) {
    const pair = pairs[index];
    if (pair !== undefined) {
      state.stack.push({
        kind: 'value',
        value: pair[1],
      },);
      state.stack.push({ kind: 'text', text: ' => ', },);
      state.stack.push({
        kind: 'value',
        value: pair[0],
      },);
    }
    if (index > 0)
      state.stack.push({ kind: 'text', text: ', ', },);
  }
  state.stack.push({ kind: 'text', text: 'Map{ ', },);
}

/**
 Pushes instructions rendering a record body in execution order.

 @param state - shared walk state

 @param source - record holding the properties

 @param keys - own enumerable keys to render

 @mutates state - Pushes the braces, keys, property reads, and separators onto the stack.

 @mutates source - Property and key reads may invoke getters or proxy traps.
 */
function pushRecordFrames({
  state,
  source,
  keys,
}: {
  readonly state: RenderState;
  readonly source: object;
  readonly keys: readonly (string | symbol)[];
},): void {
  state.stack.push({ kind: 'text', text: ' }', },);
  for (let index = keys.length - 1; index >= 0; index -= 1) {
    const key = keys[index];
    if (key !== undefined) {
      state.stack.push({
        kind: 'propertyValue',
        source,
        key,
      },);
      state.stack.push({ kind: 'text', text: ': ', },);
      state.stack.push({
        kind: 'value',
        value: key,
      },);
    }
    if (index > 0)
      state.stack.push({ kind: 'text', text: ', ', },);
  }
  state.stack.push({ kind: 'text', text: '{ ', },);
}

/**
 Renders an error as `Name: message` plus its own enumerable keys.

 @param value - error-like value to render

 @param state - shared walk state

 @mutates value - `name` and `message` reads and key reads may invoke getters or proxy traps.

 @mutates state - Pushes instructions or output text.
 */
function renderErrorInto({
  value,
  state,
}: {
  readonly value: object;
  readonly state: RenderState;
},): void {
  /**
   Error name read defensively,
   falling back to the label every error-like value can claim.
   */
  const label = readPropertyOutcome({
    source: value,
    key: 'name',
  },).value;
  /**
   Error message read defensively,
   falling back to a marker when the field is absent or unprintable.
   */
  const message = readPropertyOutcome({
    source: value,
    key: 'message',
  },).value;
  /**
   Head rendering naming the error class and its message.
   */
  const head = `${(typeof label) === 'string'
    ? label
    : 'Error'}: ${messageText(message,)}`;
  /**
   Own enumerable keys, which chai's deep equality compares on errors
   alongside the name and message.
   */
  const carried = enumerableKeys(value,);
  if (carried.length === 0) {
    state.parts.push(head,);
    return;
  }
  openContainer({
    state,
    value,
  },);
  pushRecordFrames({
    state,
    source: value,
    keys: carried,
  },);
  state.stack.push({ kind: 'text', text: `${head} `, },);
}

/**
 Renders a number,
 keeping the sign of zero and naming the non-finite spellings so `+0`
 against `-0` and `NaN` against `1` read apart.

 @param value - number to render

 @returns Number text

 @example
 ```ts
 numberText(-0,); // '-0'
 ```
 */
function numberText(value: number,): string {
  if (Object.is(
    value,
    -0,
  ))
    return '-0';
  if (value === 0)
    return '+0';
  return String(value,);
}

/**
 Renders a function by name so two named functions with one body read apart
 from one anonymous function.

 @param name - function name read; absent where the function is anonymous

 @returns `[Function: name]` or `[Function]`

 @example
 ```ts
 functionText({ name: 'go', },); // '[Function: go]'
 ```
 */
function functionText({ name, }: { readonly name?: string; },): string {
  return (name !== undefined) && (name !== '')
    ? `[Function: ${name}]`
    : '[Function]';
}

/**
 The indexed entries of an array-like value (array, arguments object,
 or typed array),
 read through one guarded view so the dispatch never casts inline.

 @param value - array-like value read

 @returns Entries by index

 @mutates value - `Array.from` may invoke an iterator or proxy trap.

 @example
 ```ts
 arrayLikeEntries([1, 2,],); // [1, 2]
 ```
 */
export function arrayLikeEntries(value: object,): readonly unknown[] {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'Array', 'Arguments', or a typed-array class, all array-like at runtime
  return Array.from(value as ArrayLike<unknown>,);
}

/**
 The bytes an `ArrayBuffer` or `DataView` holds,
 read through one guarded view so byte renders and byte diffs agree.

 @param value - byte-bearing value read

 @returns Byte values

 @mutates value - Buffer reads may invoke proxy traps.

 @example
 ```ts
 byteEntries(new Uint8Array([1,],),); // [1]
 ```
 */
export function byteEntries(value: object,): readonly number[] {
  if (value instanceof DataView)
    return [...new Uint8Array(
      value.buffer,
      value.byteOffset,
      value.byteLength,
    )];
  if (value instanceof ArrayBuffer)
    return [...new Uint8Array(value,)];
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'ArrayBuffer' or 'DataView'; the instanceof guards above catch same-realm values and this covers cross-realm ones
  return [...new Uint8Array(value as ArrayBuffer,)];
}

/**
 The entries of a kind-confirmed `Map`,
 read through one guarded view so the dispatch never casts inline.

 @param value - map value read

 @returns Map entries

 @mutates value - Map reads may invoke proxy traps.

 @example
 ```ts
 mapEntries(new Map([[1, 'a',],],),); // Map { 1 => 'a' }
 ```
 */
export function mapEntries(value: object,): ReadonlyMap<unknown, unknown> {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'Map'
  return value as ReadonlyMap<unknown, unknown>;
}

/**
 The items of a kind-confirmed `Set`,
 read through one guarded view so the dispatch never casts inline.

 @param value - set value read

 @returns Set items

 @mutates value - Set iteration may invoke proxy traps.

 @example
 ```ts
 setEntries(new Set([1,],),); // [1]
 ```
 */
export function setEntries(value: object,): readonly unknown[] {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'Set'
  return [...(value as ReadonlySet<unknown>)];
}

/**
 A kind-confirmed `Date`,
 read through one guarded view so date rendering never casts inline.

 @param value - date value read

 @returns Date view

 @mutates value - Later `toJSON` may invoke a user hook.
 */
function dateValue(value: object,): Date {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'Date'
  return value as Date;
}

/**
 Renders a kind-confirmed `RegExp` as its literal,
 through one guarded view so the dispatch never casts inline.

 @param value - regular expression read

 @returns `/source/flags` rendering

 @mutates value - Source and flags reads may invoke proxy traps.
 */
function regExpText(value: object,): string {
  /* oxlint-disable typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'RegExp' */
  /**
   Kind-confirmed expression,
   read once so the source and flags below cannot disagree.
   */
  const pattern = value as RegExp;
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  return `/${pattern.source}/${pattern.flags}`;
}

/**
 Renders a date by its ISO text,
 naming `Invalid Date` where no time exists.

 @param value - date to render

 @returns Date rendering

 @mutates value - `toJSON` may invoke a user hook.

 @example
 ```ts
 dateText(new Date(0,),); // '1970-01-01T00:00:00.000Z'
 ```
 */
function dateText(value: Date,): string {
  /**
   ISO text of the date,
   absent exactly when the date holds no valid time.
   */
  const json = value.toJSON();
  return json ?? 'Invalid Date';
}

/**
 Prints an error message field,
 keeping an absent or non-string message visible as a marker.

 @param message - message field read

 @returns Message text or marker

 @mutates message - `String` conversion may invoke `Symbol.toPrimitive`, `toString`, or `valueOf`.
 */
function messageText(message: unknown,): string {
  if ((typeof message) === 'string')
    return message;
  if (((typeof message) === 'number') || ((typeof message) === 'boolean')
    || ((typeof message) === 'bigint'))
    return String(message,);
  return message === undefined
    ? '<no message>'
    : '<unprintable message>';
}

/**
 The own enumerable string and symbol keys of a record,
 in the order chai's deep equality compares them.
 Non-enumerable keys stay out since deep equality ignores them.

 @param value - record to read

 @returns Own enumerable keys

 @mutates value - `Reflect.ownKeys` and the enumerability read may invoke proxy traps.

 @example
 ```ts
 enumerableKeys({ a: 1, },); // ['a']
 ```
 */
export function enumerableKeys(value: object,): (string | symbol)[] {
  /**
   Enumerable own keys in `Reflect.ownKeys` order,
   filtered through `propertyIsEnumerable` so hidden keys drop out.
   */
  const keys: (string | symbol)[] = [];
  for (const key of Reflect.ownKeys(value,)) {
    if (Object.prototype
      .propertyIsEnumerable
      .call(
      value,
      key,
      ))
      keys.push(key,);
  }
  return keys;
}

//endregion One-line value render
