/**
 The wait a case stops waiting for when its scope ends.

 A case bounds the wait it gives a program it started, and a bound that is still counting holds the file's own process open
 after the case's suites have passed, which spends a worker's place in the package's suite for a wait that already
 answered. The signal here is the one such a wait is armed with: the case's scope ends it, whichever way the wait ended,
 so the timer behind it goes with the scope and never with the season the case's file ends.

 A `using` is what does it: the program's own end, the bound itself, and a throw for another reason all leave the scope
 through the same abandonment. What the bound says when it is the bound that ended the wait belongs to the case that armed
 it, which is why this signal carries no sentence of its own.

 This is a test helper of this package, and nothing in the package's own code calls it.
 */

/**
 The wait a case stops waiting for when its scope ends: the signal its sleep is armed with, and the end of that sleep.

 @returns the signal a bounded wait is armed with, and the disposal that abandons it

 @example
 ```ts
 using theWait = aWaitACaseStopsWaitingFor();
 await Promise.race([theProgramEnding, sleep(boundMilliseconds, undefined, { signal: theWait.signal })]);
 ```
 */
export function aWaitACaseStopsWaitingFor(): Disposable & { readonly signal: AbortSignal; } {
  /**
   The signal the wait is armed with, and the abandonment that ends it.
   */
  const abandoned = new AbortController();
  return {
    signal: abandoned.signal,
    [Symbol.dispose](): void {
      abandoned.abort();
    },
  };
}
