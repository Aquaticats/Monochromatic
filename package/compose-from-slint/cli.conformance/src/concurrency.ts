/**
 Runs one asynchronous step over items with a bounded number in flight and keeps their results in input order.
 */

/**
 Runs one async step over items with a bounded number in flight.

 @param items - the items

 @param limit - most at once

 @param step - what to run per item

 @returns results in item order

 @example
 ```ts
 await mapWithConcurrency({ items: variants, limit: 3, step: draw });
 ```
 */
export async function mapWithConcurrency<T, R>({
  items,
  limit,
  step,
}: {
  readonly items: readonly T[];
  readonly limit: number;
  readonly step: (item: T,) => Promise<R>;
},): Promise<R[]> {
  /**
   Results indexed like the input.
   */
  const results: R[] = Array.from({ length: items.length, },);
  /**
   Next input index to hand to a worker.
   */
  const state = { next: 0, };
  /**
   One worker that takes items until none are left.
   */
  async function work(): Promise<void> {
    /* oxlint-disable eslint/no-await-in-loop -- one worker runs its items one at a time; concurrency is across workers. */
    while (state.next < items.length) {
      /**
       Index this worker took.
       */
      const index = state.next;
      state.next += 1;
      /**
       Item at that index.
       */
      const item = items[index];
      if (item === undefined) throw new Error(`no item at index ${String(index)}`,);
      results[index] = await step(item,);
    }
    /* oxlint-enable eslint/no-await-in-loop */
  }
  await Promise.all(Array.from(
    { length: Math.min(
      limit,
      items.length,
    ), },
    function startWorker() {
      return work();
    },
  ),);
  return results;
}
