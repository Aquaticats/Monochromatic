// The one way the guest backend check and its parts hold a claim.
//
// What:  calls the shared claim holder under the guest backend's own name, so a claim that no longer holds names the
//        guest backend that lost it.
// Why a module: the check is split into sibling files that each hold claims, and every one of them must name the same
//        subject and count into the shared list the check prints at the end.

import { hold as holdAClaim, } from './the-claims-a-check-holds.ts';

//region Claims about the guest backend

/**
 Hold one claim about the guest backend, which throws and ends the check when it no longer holds.

 @param claim - what the check asserts, in the words a reader needs when it fails

 @param holds - whether it held

 @throws Error naming the guest backend and the claim that no longer holds

 @example
 ```ts
 hold({ claim: 'a run with MVM_BACKEND=ovh gets ovh', holds: resolved.kind === 'ovh' });
 ```
 */
export function hold({
  claim,
  holds,
}: {
  readonly claim: string;
  readonly holds: boolean;
},): void {
  holdAClaim({
    claim,
    holds,
    subject: 'the guest backend',
  },);
}

//endregion Claims about the guest backend
