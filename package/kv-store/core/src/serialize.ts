import { logger as defaultLogger, } from '@monochromatic-dev/logger-core/ts';

import { hasCycle, } from './has-cycle.ts';
import type { Serializer, } from './types.ts';

/**
 Max characters for value previews in log messages.
 */
const DEFAULT_LOG_LIMIT = 100;

/**
 Named-parameter options for value serialization with cycle handling.
 
 @example
 ```ts
 const opts: SerializeOptions = {
   value: { x: 1 },
   serializer: JSON.stringify,
   lossyForCircular: true,
 };
 ```
 */
export type SerializeOptions = {
  /**
   Input data to serialize.
   */
  readonly value: unknown;
  /**
   Serialization function that converts a value to a string.
   */
  readonly serializer: Serializer;
  /**
   When `true`, cyclic graphs are decycled and persisted lossy
   instead of throwing. When `false`, throws `TypeError` on cycles.
   */
  readonly lossyForCircular: boolean;
};

/**
 Copy a possibly cyclic value, replacing each back-edge with a `[Circular *path]` marker.
 
 Map entries and Set members are copied into real Map and Set instances so serializers that
 support both containers keep them; plain objects and arrays are copied as objects and arrays.
 
 @param value - value being copied
 
 @param seenObjects - objects on the current ancestor path, mapped to their path labels
 
 @param path - labels from the root to the value being copied, for the marker text
 
 @returns decycled copy of the value
 */
function decycleValue({
  value,
  seenObjects,
  path,
}: Readonly<{
  value: unknown;
  seenObjects: WeakMap<object, readonly string[]>;
  path: readonly string[];
}>,): unknown {
  if (((typeof value) !== 'object') || (value === null))
    return value;

  /**
   Path recorded for this object when it is already an ancestor of the value being copied.
   */
  const existingPath = seenObjects.get(value,);
  if (existingPath !== undefined)
    return `[Circular *${existingPath.join('.')}]`;

  seenObjects.set(
    value,
    path,
  );

  /**
   Copy of the value rebuilt without its back-edges.
   */
  let copy: unknown = undefined;
  if (value instanceof Map) {
    /**
     Copy of the Map carrying decycled keys and values.
     */
    const mapCopy = new Map<unknown, unknown>();
    for (const [key, entryValue,] of value) {
      mapCopy.set(
        decycleValue({
          value: key,
          seenObjects,
          path: [
            ...path,
            `key:${String(key,)}`,
          ],
        },),
        decycleValue({
          value: entryValue,
          seenObjects,
          path: [
            ...path,
            String(key,),
          ],
        },),
      );
    }
    copy = mapCopy;
  }
  else if (value instanceof Set) {
    /**
     Copy of the Set carrying decycled members.
     */
    const setCopy = new Set<unknown>();
    /**
     Position of the Set member being walked, used for its path label.
     */
    let index = 0;
    for (const member of value) {
      setCopy.add(
        decycleValue({
          value: member,
          seenObjects,
          path: [
            ...path,
            String(index,),
          ],
        },),
      );
      index += 1;
    }
    copy = setCopy;
  }
  else if (Array.isArray(value)) {
    /**
     Copy of the array carrying decycled elements.
     */
    const arrayCopy: unknown[] = [];
    for (const [index, child,] of value.entries()) {
      arrayCopy.push(
        decycleValue({
          value: child,
          seenObjects,
          path: [
            ...path,
            String(index,),
          ],
        },),
      );
    }
    copy = arrayCopy;
  }
  else {
    /**
     Copy of the plain object carrying decycled properties.
     */
    const objectCopy: Record<string, unknown> = {};
    for (const [key, child,] of Object.entries(value)) {
      /**
       Decycled child stored as an own data property, so `__proto__` never
       reaches the prototype setter.
       */
      const copiedChild = decycleValue({
        value: child,
        seenObjects,
        path: [
          ...path,
          key,
        ],
      },);
      Reflect.defineProperty(
        objectCopy,
        key,
        {
          configurable: true,
          enumerable: true,
          value: copiedChild,
          writable: true,
        },
      );
    }
    copy = objectCopy;
  }
  seenObjects.delete(value,);
  return copy;
}

/**
 Serialize a value for storage, handling cyclic graphs based on configuration.
 
 Cycles are detected with {@link hasCycle}. When the value contains circular
 references and `lossyForCircular` is `true`, the value is decycled (lossy)
 and a warning is logged. When `lossyForCircular` is `false`, a `TypeError`
 is thrown instead.
 
 Internal helper shared by both store variants; not part of the package public API.
 
 @param options - serialization configuration
 
 @returns serialized string representation
 
 @throws TypeError when value has cycles and `lossyForCircular` is `false`
 
 @example
 Acyclic value:
 ```ts
 const serialized = serializeValue({
   value: { x: 1 },
   serializer: JSON.stringify,
   lossyForCircular: true,
 });
 // '{"x":1}'
 ```
 
 @example
 Cyclic value with lossy allowed:
 ```ts
 const obj: Record<string, unknown> = { a: 1 };
 obj.self = obj;
 const serialized = serializeValue({
   value: obj,
   serializer: JSON.stringify,
   lossyForCircular: true,
 });
 // Logs warning, returns decycled serialization
 ```
 
 @example
 Cyclic value with lossy disallowed:
 ```ts
 const obj: Record<string, unknown> = {};
 obj.self = obj;
 serializeValue({
   value: obj,
   serializer: JSON.stringify,
   lossyForCircular: false,
 });
 // throws TypeError
 ```
 */
export function serializeValue(options: SerializeOptions,): string {
  /**
   Inputs destructured from options for direct use inside the function body.
   */
  const {
    value,
    serializer,
    lossyForCircular,
  } = options;

  if (hasCycle(value,)) {
    /**
     Cycle-stripped copy of value used so the serializer cannot blow the stack.
     */
    const decycled = decycleValue({
      value,
      seenObjects: new WeakMap(),
      path: [],
    },);
    /**
     Serialised representation of the decycled value.
     */
    const serialized = serializer(decycled,);
    if (!lossyForCircular) {
      throw new TypeError(
        `Cannot store value perfectly because it has cycles: ${
          serialized.slice(
            0,
            DEFAULT_LOG_LIMIT,
          )
        }`,
      );
    }
    defaultLogger.warn(
      `Value has cycles, storing decycled version: ${
        serialized.slice(
          0,
          DEFAULT_LOG_LIMIT,
        )
      }`,
    );
    return serialized;
  }
  return serializer(value,);
}
