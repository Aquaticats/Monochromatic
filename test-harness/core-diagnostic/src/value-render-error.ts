/**
 Iterative rendering of error-like values into the shared render state.

 @module
 */

import {
  readPropertyOutcome,
} from './harness-frames.ts';
import {
  enumerableKeys,
  messageText,
} from './value-entries.ts';
import {
  openContainer,
  pushRecordFrames,
  type RenderState,
} from './value-render-frames.ts';

//region One-line value render

/**
 Renders an error as `Name: message` plus its own enumerable keys.

 @param value - error-like value to render

 @param state - shared walk state

 @mutates value - `name` and `message` reads and key reads may invoke getters or proxy traps.

 @mutates state - Pushes instructions or output text.
 
 @example
 ```ts
 renderErrorInto({ value: new Error('boom',), state, });
 ```
 */
export function renderErrorInto({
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
  },)
    .value;
  /**
   Error message read defensively,
   falling back to a marker when the field is absent or unprintable.
   */
  const message = readPropertyOutcome({
    source: value,
    key: 'message',
  },)
    .value;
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
    state.parts
      .push(head,);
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
  state.stack
    .push({
      kind: 'text',
      text: `${head} `,
    },);
}

//endregion One-line value render
