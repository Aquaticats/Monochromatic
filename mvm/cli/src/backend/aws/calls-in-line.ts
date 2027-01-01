/**
 A line that lets only so many calls run at once.

 @module
 */

/**
 Makes a line with a number of places. Work joins it, runs when a place is free,
 and hands its place to the longest-waiting work when it ends, failed or not.

 @param places - calls that may run at once

 @returns the function that runs work in the line

 @example
 ```ts
 const inLine = createCallLine(4);
 const answer = await inLine(async () => await askOnce());
 ```
 */
export function createCallLine(places: number,): <const Answer,>(work: () => Promise<Answer>,) => Promise<Answer> {
  /**
   Calls running now, and the starts waiting for one of them to end.
   */
  const line: {
    running: number;
    readonly waiting: (() => void)[];
  } = {
    running: 0,
    waiting: [],
  };
  return async function inLine<const Answer,>(work: () => Promise<Answer>,): Promise<Answer> {
    if (line.running < places)
      line.running += 1;
    else {
      // oxlint-disable-next-line promise/avoid-new -- the place is handed over by the call that ends, which is a callback
      await new Promise<void>(function wait(resolve,) {
        line.waiting
          .push(resolve,);
      },);
    }
    /**
     Hands this call's place on when the call ends, failed or not.
     */
    using _place = {
      [Symbol.dispose](): void {
        /**
         The longest-waiting start, which takes this call's place.
         */
        const longestWaiting = line.waiting
          .shift();
        if (longestWaiting === undefined)
          line.running -= 1;
        else
          longestWaiting();
      },
    };
    return await work();
  };
}
