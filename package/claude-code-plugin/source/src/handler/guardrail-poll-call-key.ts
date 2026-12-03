/**
 Call identity for the guardrail's poll check.

 Two tool calls are the same call when they name the same tool and carry the same whole input,
 whatever the tool and whatever order an object's keys came in.
 A Bash call whose `description` differs is therefore another call:
 the owner's answer of 2026-12-02 makes the whole input the identity,
 and the description is part of it.

 @module
 */

import { createHash, } from 'node:crypto';

import { isReadonlyRecord, } from './guardrail-file-change.ts';

//region Keys

/**
 Orders the keys of one object at every depth,
 so two equal inputs serialize to the same text.

 @param value - JSON value taken from a hook input

 @returns the same value with every object's keys in sorted order

 @example
 ```ts
 sortedKeysOf({ b: 1, a: [{ d: 1, c: 2 }] }); // => { a: [{ c: 2, d: 1 }], b: 1 }
 ```
 */
function sortedKeysOf(value: unknown,): unknown {
  if (Array.isArray(value,)) {
    return value.map(function sortedItem(item: unknown,): unknown {
      return sortedKeysOf(item,);
    },);
  }
  if (!isReadonlyRecord(value,))
    return value;
  /**
   The object's entries, smallest key first.
   */
  const entries = Object.entries(value,)
    .toSorted(function byKey(
      left: [
        string,
        unknown
      ],
      right: [
        string,
        unknown
      ],
    ): number {
      if (left[0] < right[0])
        return -1;
      return (left[0] > right[0]) ? 1 : 0;
    },);
  return Object.fromEntries(entries.map(function sortedEntry(entry: [
    string,
    unknown
  ],): [
    string,
    unknown
  ] {
    return [
      entry[0],
      sortedKeysOf(entry[1],),
    ];
  },),);
}

//endregion Keys

//region Identity

/**
 Names one tool call by its tool and its whole input.

 @param toolName - tool the call names

 @param toolInput - whole input the call carries

 @returns hex digest that is equal for equal calls and different otherwise

 @example
 ```ts
 callKeyOf({ toolName: 'Read', toolInput: { file_path: '/a' } });
 ```
 */
function callKeyOf({
  toolName,
  toolInput,
}: {
  readonly toolName: string;
  readonly toolInput: unknown;
},): string {
  return createHash('sha256',)
    .update(`${toolName}\n${JSON.stringify(sortedKeysOf(toolInput,),)}`,)
    .digest('hex',);
}

//endregion Identity

export { callKeyOf, };
