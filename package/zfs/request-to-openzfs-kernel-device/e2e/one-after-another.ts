// Running one asynchronous step per item, strictly one after another.

/**
 Run one asynchronous step for every item, each waiting for the one before it to finish.

 @param items - the items, in the order they run

 @param run - the asynchronous step for one item

 @example
 ```ts
 await oneAfterAnother({ items: ['a', 'b'], run: async function step(item) { console.log(item); } });
 ```
 */
export async function oneAfterAnother<T,>({
  items,
  run,
}: {
  readonly items: readonly T[];
  readonly run: (item: T,) => Promise<void>;
},): Promise<void> {
  await items.reduce(
    async function previousThenOne(
      previous: Promise<void>,
      item: T,
    ): Promise<void> {
      await previous;
      await run(item,);
    },
    Promise.resolve(),
  );
}
