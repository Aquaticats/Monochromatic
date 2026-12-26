/**
 Runs independent work items in a pool of at most the given number of workers, keeping their results in the items'
 order.

 The pool imports nothing, so a workflow step can use it with the runner's Node beside sibling modules that do the same.

 @module
 */

//region The pool

/**
 What names a pool that has not failed yet.
 */
const NO_FAILURE: unique symbol = Symbol('bounded-pool/no-failure',);

/**
 Runs each item with at most `atOnce` calls to `run` in flight, and returns what each answered in the items' order.

 A failing item stops the pool taking further items; the items already running finish, and the first failure is thrown.

 @param items - the work, in the order it is claimed

 @param atOnce - how many workers may run at once, a whole number of at least one

 @param run - what runs one item

 @returns each item's answer, in the order of `items`

 @throws Error when `atOnce` is not a whole number of at least one, or the first error an item threw

 @example
 ```ts
 await runInBoundedPool({
   items: ['a', 'b'],
   atOnce: 2,
   run: async (item) => item.toUpperCase(),
 }); // ['A', 'B']
 ```
 */
export async function runInBoundedPool<Item, Result>({
  items,
  atOnce,
  run,
}: {
  readonly items: readonly Item[];
  readonly atOnce: number;
  readonly run: (
    item: Item,
    index: number,
  ) => Promise<Result>;
},): Promise<readonly Result[]> {
  if ((!Number.isInteger(atOnce,)) || (atOnce < 1)) {
    throw new Error(`the pool needs a whole number of workers of at least one, not ${String(atOnce,)}`,);
  }
  /**
   What each item answered, filled at its own index so completion order does not reorder them.
   */
  const results: Result[] = [];
  /**
   The next item to claim.
   */
  const next = { index: 0, };
  /**
   The first error an item threw, or {@link NO_FAILURE} while none has.
   */
  let failure: { readonly error: unknown; } | typeof NO_FAILURE = NO_FAILURE;
  /**
   Claims and runs items until none are left or one fails.
   */
  async function worker(): Promise<void> {
    /* oxlint-disable eslint/no-await-in-loop -- one worker awaits its item before it claims the next, while other workers run theirs. */
    while (failure === NO_FAILURE) {
      /**
       The index this worker claims.
       */
      const { index, } = next;
      next.index += 1;
      if (index >= items.length) return;
      /**
       The item at that index.
       */
      const item = items[index];
      if (item === undefined) continue;
      try {
        results[index] = await run(
          item,
          index,
        );
      }
      catch (error) {
        failure = { error, };
        throw error;
      }
    }
    /* oxlint-enable eslint/no-await-in-loop */
  }
  await Promise.allSettled(Array.from(
    { length: Math.min(
      atOnce,
      items.length,
    ), },
    function startWorker() {
      return worker();
    },
  ),);
  if (failure !== NO_FAILURE) throw failure.error;
  return results;
}

//endregion The pool
