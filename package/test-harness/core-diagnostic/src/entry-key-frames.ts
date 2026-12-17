/**
 Key-build instruction types and the stack helpers shared by the iterative
 canonical key walk.

 @module
 */

//region Canonical entry key

/**
 Instruction on the iterative key-building stack.
 */
export type KeyFrame =
  | {
    readonly kind: 'evaluate';
    readonly value: unknown;
  }
    | {
      readonly kind: 'evaluateProperty';
      readonly source: object;
      readonly key: string | symbol;
    }
    | {
      readonly kind: 'combineList';
      readonly container: object;
      readonly prefix: string;
      readonly count: number;
    }
    | {
      readonly kind: 'combineMap';
      readonly container: object;
      readonly count: number;
    }
    | {
      readonly kind: 'combineSet';
      readonly container: object;
      readonly count: number;
    }
    | {
      readonly kind: 'combineRecord';
      readonly container: object;
      readonly keyCount: number;
    };

/**
 Removes a finished container from the open stack and its index map.

 @param container - container whose children finished keying

 @param openStack - containers currently being keyed

 @param openIndex - position of each open container

 @mutates openStack - Pops the container.

 @mutates openIndex - Drops the container's entry.
 
 @example
 ```ts
 closeContainer({ container, openStack, openIndex, });
 ```
 */
export function closeContainer({
  container,
  openStack,
  openIndex,
}: {
  readonly container: object;
  readonly openStack: object[];
  readonly openIndex: Map<object, number>;
},): void {
  openStack.pop();
  openIndex.delete(container,);
}

/**
 Removes the last count finished keys, keeping their evaluation order.

 @param results - finished child keys in evaluation order

 @param count - how many trailing keys belong to this container

 @returns Keys in evaluation order

 @mutates results - Removes the consumed keys.
 
 @example
 ```ts
 takeResults({ results, count: 1, });
 ```
 */
export function takeResults({
  results,
  count,
}: {
  readonly results: string[];
  readonly count: number;
},): string[] {
  return results.splice(
    results.length - count,
    count,
  );
}

/**
 Joins finished keys as adjacent key/value pairs.

 @param results - finished child keys in evaluation order

 @param pairCount - number of key/value pairs to consume

 @param separator - text placed between each key and value

 @returns One joined text per pair in evaluation order

 @mutates results - Removes the consumed keys.
 
 @example
 ```ts
 pairResults({ results, pairCount: 1, separator: '=', });
 ```
 */
export function pairResults({
  results,
  pairCount,
  separator,
}: {
  readonly results: string[];
  readonly pairCount: number;
  readonly separator: string;
},): string[] {
  /**
   Finished child keys, alternating key and value.
   */
  const values = takeResults({
    results,
    count: pairCount * 2,
  },);
  /**
   Joined key/value pair texts in evaluation order.
   */
  const pairs: string[] = [];
  for (let index = 0; index < pairCount; index += 1) {
    pairs.push(`${values[index * 2] ?? ''}${separator}${values[(index * 2) + 1] ?? ''}`,);
  }
  return pairs;
}

/**
 Adds one container to the open stack with its cycle position.

 @param value - container about to be keyed

 @param openStack - containers currently being keyed

 @param openIndex - position of each open container

 @mutates openStack - Pushes the container.

 @mutates openIndex - Records the container's position.
 
 @example
 ```ts
 openContainer({ value, openStack, openIndex, });
 ```
 */
export function openContainer({
  value,
  openStack,
  openIndex,
}: {
  readonly value: object;
  readonly openStack: object[];
  readonly openIndex: Map<object, number>;
},): void {
  openIndex.set(
    value,
    openStack.length,
  );
  openStack.push(value,);
}


//endregion Canonical entry key
