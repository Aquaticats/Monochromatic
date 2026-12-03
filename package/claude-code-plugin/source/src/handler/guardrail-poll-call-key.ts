/**
 Call identity for the guardrail's poll check.

 Two tool calls are the same call when they name the same tool and carry the same whole input,
 whatever the tool and whatever order an object's keys came in.

 @module
 */

import { createHash, } from 'node:crypto';

/**
 Rewrites a JSON value with every object's keys in sorted order,
 so equal inputs serialize to equal text.

 @param value - JSON value taken from a hook input

 @returns the same value with sorted keys at every depth

 @example
 ```ts
 sortedKeys({ b: 1, a: [{ d: 1, c: 2 }] }); // => { a: [{ c: 2, d: 1 }], b: 1 }
 ```
 */
function sortedKeys(value: unknown,): unknown {
  if (Array.isArray(value,))
    return value.map((item: unknown,) => sortedKeys(item,),);
  if (value === null || (typeof value) !== 'object')
    return value;
  return Object.fromEntries(
    Object.entries(value,)
      .toSorted(([left,], [right,],) => (left < right ? -1 : (left > right ? 1 : 0)),)
      .map(([key, item,],) => [key, sortedKeys(item,),],),
  );
}

/**
 Names a tool call by its tool and its whole input.

 @param call - tool name and tool input of one hook event
 @param call.toolName - tool the call names
 @param call.toolInput - whole input the call carries

 @returns hex digest equal for equal calls

 @example
 ```ts
 callKeyOf({ toolName: 'Read', toolInput: { file_path: '/a' } });
 ```
 */
function callKeyOf(
  { toolName, toolInput, }: { readonly toolName: string; readonly toolInput: unknown; },
): string {
  return createHash('sha256',)
    .update(`${toolName}\n${JSON.stringify(sortedKeys(toolInput,),)}`,)
    .digest('hex',);
}

export { callKeyOf, };
