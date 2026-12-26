/**
 A line that lets only so many calls run at once.

 @module
 */

/**
 Number of places a line has, or a reader asked for a fresh number whenever the
 line is empty and a call joins.

 @example
 ```ts
 const places = () => 4;
 ```
 */
export type CallLinePlaces = number | (() => number | Promise<number>);

/**
 Makes a line with a number of places. Work joins it, runs when a place is free,
 and hands its place to the longest-waiting work when it ends, failed or not.
 A line given a reader asks it for its places each time a call joins an empty
 line, so limits that change while the program runs are read again then.

 @param places - calls that may run at once, or reader of that number

 @returns the function that runs work in the line

 @example
 ```ts
 const inLine = createCallLine(4);
 const answer = await inLine(async () => await askOnce());
 ```
 */
export function createCallLine(places: CallLinePlaces,): <const Answer,>(work: () => Promise<Answer>,) => Promise<Answer> {
  /**
   Calls running now, the starts waiting for one of them to end, the places
   last read, and a fresh read shared by calls joining while the line is empty.
   */
  const line: {
    running: number;
    readonly waiting: (() => void)[];
    places: number;
    reading: Promise<number> | undefined;
  } = {
    places: (typeof places) === 'number' ? places : 0,
    reading: undefined,
    running: 0,
    waiting: [],
  };
  return async function inLine<const Answer,>(work: () => Promise<Answer>,): Promise<Answer> {
    if (((typeof places) === 'function') && (line.running === 0)) {
      if (line.reading === undefined) {
        line.reading = (async function read(): Promise<number> {
          return await places();
        })();
      }
      try {
        line.places = await line.reading;
      }
      finally {
        line.reading = undefined;
      }
    }
    /**
     Places the line has for this call, at least one.
     */
    const placesHere = Math.max(
      1,
      Math.floor(line.places,),
    );
    if (line.running < placesHere)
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
