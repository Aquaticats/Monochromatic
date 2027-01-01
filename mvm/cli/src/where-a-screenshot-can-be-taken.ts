/**
 The one sentence that says which machines give a picture of their screen, for
 every command that is asked for one elsewhere.

 @module
 */

//region Refusal

/**
 Words for a screenshot of a machine whose backend takes none.

 @param name - machine the caller named

 @returns sentence naming the backends that take one

 @example
 ```ts
 throw new Error(noScreenshotOf('dev-01',),);
 ```
 */
export function noScreenshotOf(name: string,): string {
  return `screenshots are taken only of guests on this machine (--backend libvirt), machines under Hyper-V on the Windows computer (--backend hyper-v) and Windows machines under UTM on the Mac (--backend utm): a rented machine's screen is not reachable from here, and ${name} was named on another backend`;
}

//endregion Refusal
