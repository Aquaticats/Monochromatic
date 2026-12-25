// The one way a check of the guest recipe's steps holds a claim.
//
// What:  counts every claim a check held, and throws, in the claim's own words, the moment one no longer holds.
// Why a module: the create step, the removal a failed create runs and the guest backend are held by check files, and
//        all must fail and count the same way, so none carries its own copy of this.

//region The claims held

/**
 Every claim the checks of this process have held so far, in the order they held them.
 */
export const claimsHeld: string[] = [];

/**
 Hold one claim, which throws and ends the check when it no longer holds.

 @param claim - what the check asserts, in the words a reader needs when it fails

 @param holds - whether it held

 @param subject - what the claim is about, named when it no longer holds; the create step when none names it

 @throws Error naming the claim that no longer holds

 @example
 ```ts
 hold({ claim: 'a create its bound kills is reported in the words the kill gave', holds: said.includes('ETIMEDOUT') });
 ```
 */
export function hold({
  claim,
  holds,
  subject = 'the create step',
}: {
  readonly claim: string;
  readonly holds: boolean;
  readonly subject?: string;
},): void {
  if (!holds) {
    throw new Error(`${subject} no longer holds: ${claim}`,);
  }
  claimsHeld.push(claim,);
  console.log(`held: ${claim}`,);
}

//endregion The claims held
