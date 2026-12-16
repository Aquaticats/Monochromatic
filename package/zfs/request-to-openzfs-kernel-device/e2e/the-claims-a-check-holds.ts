// The one way a check of the guest recipe's steps holds a claim.
//
// What:  counts every claim a check held, and throws, in the claim's own words, the moment one no longer holds.
// Why a module: the create step and the removal a failed create runs are held by two check files, and both must fail
//        and count the same way, so neither carries its own copy of this.

//region The claims held

/**
 Every claim the checks of this process have held so far, in the order they held them.
 */
export const claimsHeld: string[] = [];

/**
 Hold one claim, which throws and ends the check when it no longer holds.

 @param claim - what the check asserts, in the words a reader needs when it fails

 @param holds - whether it held

 @throws Error naming the claim that no longer holds

 @example
 ```ts
 hold({ claim: 'a create its bound kills is reported in the words the kill gave', holds: said.includes('ETIMEDOUT') });
 ```
 */
export function hold({
  claim,
  holds,
}: {
  readonly claim: string;
  readonly holds: boolean;
},): void {
  if (!holds) {
    throw new Error(`the create step no longer holds: ${claim}`,);
  }
  claimsHeld.push(claim,);
  console.log(`held: ${claim}`,);
}

//endregion The claims held
