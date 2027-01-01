// The first failure a step arm keeps while its cleanup still runs.
//
// What:  runs one group of arms and returns what it threw, or null when it completed, so a step's pool and logs
//        are still cleaned up and the first failure is thrown after that.

//region The failure a step keeps

/**
 Run one group of arms and keep what it threw, or null when it completed.

 @param run - the arms to run, which may each wait for their guest commands

 @returns the thrown value, or null when the arms completed

 @example
 ```ts
 const failure: unknown = await caughtWhile(async function runTheArms(): Promise<void> { await step3Pool({ options, guest, }); });
 ```
 */
export async function caughtWhile(run: () => Promise<void>,): Promise<unknown> {
  try {
    await run();
  }
  catch (thrown) {
    return thrown;
  }
  return null;
}

//endregion The failure a step keeps
