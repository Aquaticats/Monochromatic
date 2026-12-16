/**
 Render instruction stack types and the instruction builders shared by the
 iterative one-line value renderer.

 @module
 */

//region Render frames

/**
 Instruction on the iterative render stack.
 */
export type RenderFrame =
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
export type RenderState = {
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
 Opens one container so a child pointing back at it reads `[Circular]`,
 and schedules its close after the container's children.

 @param state - shared walk state

 @param value - container being rendered

 @mutates state - Adds the container to the open stack and pushes its close instruction.

 @mutates value - Key and entry reads may invoke proxy traps.
 
 @example
 ```ts
 openContainer({ state, value, });
 ```
 */
export function openContainer({
  state,
  value,
}: {
  readonly state: RenderState;
  readonly value: object;
},): void {
  state.openStack
    .push(value,);
  state.openSet
    .add(value,);
  state.stack
    .push({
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
 
 @example
 ```ts
 pushListFrames({ state, prefix: '[ ', entries: [1,], });
 ```
 */
export function pushListFrames({
  state,
  prefix,
  entries,
}: {
  readonly state: RenderState;
  readonly prefix: string;
  readonly entries: readonly unknown[];
},): void {
  state.stack
    .push({
      kind: 'text',
      text: ' ]',
    },);
  for (let index = entries.length - 1; index >= 0; index -= 1) {
    state.stack
      .push({
        kind: 'value',
        value: entries[index],
      },);
    if (index > 0)
      state.stack
        .push({
          kind: 'text',
          text: ', ',
        },);
  }
  state.stack
    .push({
      kind: 'text',
      text: prefix,
    },);
}

/**
 Pushes instructions rendering a map body in execution order.

 @param state - shared walk state

 @param entries - map to render

 @mutates state - Pushes the map bracket, keys, values, and separators onto the stack.

 @mutates entries - Key and value rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 
 @example
 ```ts
 pushMapFrames({ state, entries: new Map(), });
 ```
 */
export function pushMapFrames({
  state,
  entries,
}: {
  readonly state: RenderState;
  readonly entries: ReadonlyMap<unknown, unknown>;
},): void {
  /**
   Snapshot of the map entries in iteration order.
   */
  const pairs = [...entries,];
  state.stack
    .push({
      kind: 'text',
      text: ' }',
    },);
  for (let index = pairs.length - 1; index >= 0; index -= 1) {
    /**
     One map entry to render, when the index is in range.
     */
    const pair = pairs[index];
    if (pair !== undefined) {
      state.stack
        .push(
        {
          kind: 'value',
          value: pair[1],
        },
        {
          kind: 'text',
          text: ' => ',
        },
        {
          kind: 'value',
          value: pair[0],
        }
        );
    }
    if (index > 0)
      state.stack
        .push({
          kind: 'text',
          text: ', ',
        },);
  }
  state.stack
    .push({
      kind: 'text',
      text: 'Map{ ',
    },);
}

/**
 Pushes instructions rendering a record body in execution order.

 @param state - shared walk state

 @param source - record holding the properties

 @param keys - own enumerable keys to render

 @mutates state - Pushes the braces, keys, property reads, and separators onto the stack.

 @mutates source - Property and key reads may invoke getters or proxy traps.
 
 @example
 ```ts
 pushRecordFrames({ state, source: {}, keys: [], });
 ```
 */
export function pushRecordFrames({
  state,
  source,
  keys,
}: {
  readonly state: RenderState;
  readonly source: object;
  readonly keys: readonly (string | symbol)[];
},): void {
  state.stack
    .push({
      kind: 'text',
      text: ' }',
    },);
  for (let index = keys.length - 1; index >= 0; index -= 1) {
    /**
     One record key to render, when the index is in range.
     */
    const key = keys[index];
    if (key !== undefined) {
      state.stack
        .push(
        {
          kind: 'propertyValue',
          source,
          key,
        },
        {
          kind: 'text',
          text: ': ',
        },
        {
          kind: 'value',
          value: key,
        }
        );
    }
    if (index > 0)
      state.stack
        .push({
          kind: 'text',
          text: ', ',
        },);
  }
  state.stack
    .push({
      kind: 'text',
      text: '{ ',
    },);
}
