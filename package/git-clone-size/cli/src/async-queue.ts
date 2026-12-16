import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

/**
 One task's settlement, tagged with its pool index so the merge loop can remove
 it from the pending map whether it resolved or rejected.
 */
type LabeledSettlement<T,> =
  | {
    readonly index: number;
    readonly ok: true;
    readonly value: T
  }
    | {
      readonly index: number;
      readonly ok: false;
      readonly error: unknown
    };

/**
 Tags a task's settlement with its pool index, without `.then`, so the merge
 loop can identify which task settled and handle both outcomes.
 
 @param index - position of the task in the pool
 
 @param task - the task promise
 
 @returns the resolved value or rejection reason paired with its index
 
 @example
 ```ts
 const tagged = await labeled({ index: 0, task: Promise.resolve('x') });
 ```
 */
async function labeled<T,>(
  {
    index,
    task,
  }: {
    readonly index: number;
    readonly task: Promise<T>
  },
): Promise<LabeledSettlement<T>> {
  try {
    return {
      index,
      ok: true,
      value: await task,
    };
  }
  catch (error: unknown) {
    return {
      error,
      index,
      ok: false,
    };
  }
}

/**
 Yields the results of a fixed set of tasks in completion order (fastest
 first), so the consumer can react to each signal the instant it lands instead
 of blocking on the slowest probe.
 
 Each task that rejects is logged and skipped; the remaining tasks still settle
 and yield in order, so one failed task never rejects the merge or discards its
 siblings. A consumer that stops iterating early leaves the remaining tasks
 observed, with their rejections handled, and yields nothing further.
 
 @param tasks - task promises to merge
 
 @returns async generator of resolved values in settle order, skipping rejections
 
 @example
 ```ts
 for await (const value of mergeAsArrived({ tasks: [slow, fast] })) {
   // `fast` is yielded before `slow`
 }
 ```
 */
export async function* mergeAsArrived<T,>(
  { tasks, }: { readonly tasks: readonly Promise<T>[]; },
): AsyncGenerator<T> {
  /**
   Tagged logger naming the merge.
   */
  const rl = tagged({
    tag: mergeAsArrived.name,
    l: logger,
  },);
  /**
   Outstanding labeled tasks keyed by index; entries are removed as they settle.
   */
  const pending = new Map<number, Promise<LabeledSettlement<T>>>();
  for (const [index, task,] of tasks.entries()) {
    pending.set(
      index,
      labeled({
        index,
        task,
      },),
    );
  }
  while (pending.size > 0) {
    /* oxlint-disable eslint/no-await-in-loop -- intentional: race the outstanding tasks, yield the winner, then loop to race the remainder; this IS the merge-as-arrived semantics */
    /**
     The next task to settle, with its index for removal.
     */
    const settled = await Promise.race(pending.values(),);
    /* oxlint-enable eslint/no-await-in-loop */
    pending.delete(settled.index,);
    if (!settled.ok) {
      rl.debug(`task rejected (${String(settled.error,)}); skipping`,);
      continue;
    }
    yield settled.value;
  }
}
