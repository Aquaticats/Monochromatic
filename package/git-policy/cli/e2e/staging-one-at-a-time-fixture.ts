/**
 Runs staging commands one after another on one queue.

 Native Git takes the shared index's `index.lock` for `git add`,
and a forwarded index writer that finds a foreign lock ends as native Git does,
so two adds of disjoint paths still must not overlap each other.

 @module
 */

//region Queue

/**
 Tail of the queue that runs staging commands one at a time.
 */
export type StagingQueue = {
  tail: Promise<void>;
};

/**
 Runs one staging command after the previous staging command settled.

 @param queue - shared staging queue

 @param command - staging command to run

 @example
 ```ts
 await runInStagingOrder({ queue, command: async () => {} });
 ```
 */
export async function runInStagingOrder({
  queue,
  command,
}: Readonly<{
  queue: StagingQueue;
  command: () => Promise<void>;
}>,): Promise<void> {
  /**
   Turn of this staging command.
   */
  const previous = queue.tail;
  /**
   Releases the next staging command once this one settled.
   */
  const turn = Promise.withResolvers<void>();
  queue.tail = turn.promise;
  await previous;
  /**
   Releases the next staging command when this scope ends.
   */
  using _released = {
    [Symbol.dispose](): void {
      turn.resolve();
    },
  };
  await command();
}

//endregion Queue
