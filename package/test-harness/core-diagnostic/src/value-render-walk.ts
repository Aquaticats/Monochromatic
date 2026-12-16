/**
 Iterative one-line value renderer driver: executes render instructions from
 a work stack so a deep value never overflows the call stack.

 @module
 */

import {
  readPropertyOutcome,
} from './harness-frames.ts';
import {
  UNREPRESENTABLE,
} from './value-entries.ts';
import type {
  RenderFrame,
  RenderState,
} from './value-render-frames.ts';
import {
  renderValueInto,
} from './value-render-value.ts';

//region One-line value render

/**
 Iterative worker behind {@link renderValue},
 carrying the container stack so a self-referential value marks its cycle
 instead of recursing forever and a deep spine never overflows the call stack.

 @param value - value to render

 @returns Single-line rendering

 @mutates value - Rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 
 @example
 ```ts
 renderValueInner({ a: 1, },);
 ```
 */
export function renderValueInner(value: unknown,): string {
  /**
   Shared walk state for one render invocation.
   */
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

  while (state.stack
    .length
    > 0) {
    /**
     Next instruction to execute, when the work stack is not empty.
     */
    const frame = state.stack
      .pop();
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
      /**
       Innermost active property boundary that catches this render failure.
       */
      const boundary = state.boundaries
        .at(-1,);
      if (boundary === undefined)
        throw error;
      state.stack
        .length = boundary.stackLength;
      state.parts
        .length = boundary.partsLength;
      while (state.openStack
        .length
        > boundary.openDepth) {
        /**
         Container popped while unwinding to the property boundary.
         */
        const opened = state.openStack
          .pop();
        if (opened !== undefined)
          state.openSet
            .delete(opened,);
      }
      state.boundaries
        .pop();
      state.parts
        .push(UNREPRESENTABLE,);
    }
  }

  return state.parts
    .join('',);
}

/**
 Processes one instruction on the iterative render stack.
 
 @param frame - instruction to execute

 @param state - shared walk state

 @mutates state - Pushes instructions, output text, open entries, and boundaries.

 @mutates frame - Value frames may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 */
function processRenderFrame({
  frame,
  state,
}: {
  readonly frame: RenderFrame;
  readonly state: RenderState;
},): void {
  if (frame.kind === 'text') {
    state.parts
      .push(frame.text,);
    return;
  }
  if (frame.kind === 'closeBoundary') {
    state.boundaries
      .pop();
    return;
  }
  if (frame.kind === 'popOpen') {
    state.openStack
      .pop();
    state.openSet
      .delete(frame.value,);
    return;
  }
  if (frame.kind === 'propertyValue') {
    /**
     Defensive property read separating an unreadable getter from a readable value.
     */
    const read = readPropertyOutcome({
      source: frame.source,
      key: frame.key,
    },);
    if (!read.readable) {
      state.parts
        .push(UNREPRESENTABLE,);
      return;
    }
    state.stack
      .push({
        kind: 'boundedValue',
        value: read.value,
      },);
    return;
  }
  if (frame.kind === 'boundedValue') {
    state.boundaries
      .push({
        stackLength: state.stack
          .length,
        partsLength: state.parts
          .length,
        openDepth: state.openStack
          .length,
      },);
    state.stack
      .push({ kind: 'closeBoundary', },);
  }
  renderValueInto({
    value: frame.value,
    state,
  },);
}


//endregion One-line value render
