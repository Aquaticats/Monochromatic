/**
 What one request observed while it looked for a member to answer it.
 @module
 */

import type { AssistantMessageEvent, } from '@earendil-works/pi-ai';
import type { FailureAnswer, } from './completion-failure-message.ts';
import type { Admission, } from './member-admission.ts';
import type { Member, } from './model-pools.ts';
import type { ProviderRetryWindow, } from './provider-window-wait.ts';

//region The observations one request keeps

/**
 A terminal error event, the only failure a pool can hand back.
 */
export type TerminalError = Extract<AssistantMessageEvent, { type: 'error'; }>;

/**
 The failures and skips one logical request recorded before it settles.

 Held apart by kind, because the pool's answer is not simply the last thing that happened: a policy
 stop outranks a later refusal, and a request whose members were all passed over owes no member's
 error at all. One request fills this in while it tries its members, so its entries are written.
 */
export type PoolObservations = {
  /**
   Attributed policy stop the pool set aside, kept apart from later refusals so a rate limit cannot
   replace it.
   */
  policyStop?: TerminalError;
  /**
   Last refusal the pool set aside, a 429 or a transient provider failure, as it arrived.
   */
  lastRefusal?: TerminalError;
  /**
   Every member this request asked that answered it could not complete the request, in the order the
   pool asked them, with what each said.

   Kept apart from {@link lastRefusal} because one member's sentence of that kind is no failure Pi
   can act on and no member's own answer may stand for every member's: when every asked member
   answered this way, the pool raises one failure naming each of them
   (`completion-failure-message.ts`).
   */
  completionFailures: FailureAnswer[];
  /**
   Member that refused this request for its size, with the window it publishes, or absent when none
   did. The refusal's own text is not kept: the pool raises its own failure so Pi reads the event as
   the overflow it is, and Pi's recovery needs the wording rather than the member's.
   */
  sizeRefusal?: {
    readonly label: string;
    readonly window: number
  };
  /**
   Named reasons that registered members were not admitted, each naming its member and its state.
   */
  admissionStops: string[];
  /**
   Provider-reported windows this request could not ask a member inside, one per such member.

   Only these can end while a request waits: the pool asks the member whose window ends first once it
   has ended, and reports the others, so a request whose able members are all inside a window is not
   refused on its own account (see the pool's order and refusal policy).
   */
  retryWindows: ProviderRetryWindow[];
  /**
   Whether every named reason was the request's size, so no member was left out for another cause.

   Starts true and stays true only while every stop is about size, because a stop for a provider's
   hold or a local ceiling means the size is not the only thing standing in the request's way.
   */
  everyStopTooLarge: boolean;
};

//endregion The observations one request keeps

//region Recording one member's admission

/**
 Record what one member's admission decided, and say whether the pool asks that member now.

 A member the pool holds after a failure that named no time is set aside to be asked last, and a
 member it cannot ask is named in the request's stops: one for a request's size or a local ceiling,
 and, separately, the provider's own window when that is what stopped it, because only a window a
 provider named can end while the request waits.

 @param admission - decision the member's admission reached

 @param observations - what this request has recorded so far, written here

 @param deferred - members to ask once nothing else can answer, written here

 @param member - pool entry the admission decided about

 @param label - exact provider and model the decision names

 @returns whether the pool dispatches to that member now

 @example
 ```ts
 const dispatch = noteAdmission({ admission, observations, deferred, member, label });
 ```
 */
export function noteAdmission({
  admission,
  observations,
  deferred,
  member,
  label,
}: {
  readonly admission: Admission;
  readonly observations: PoolObservations;
  readonly deferred: Member[];
  readonly member: Member;
  readonly label: string;
},): boolean {
  if (admission.deferMember) {
    deferred.push(member,);
    return false;
  }
  if (admission.stop === '')
    return true;
  observations.admissionStops
    .push(admission.stop,);
  if (!admission.tooLarge)
    observations.everyStopTooLarge = false;
  if (admission.retryAt > 0)
    observations.retryWindows
      .push({
        member,
        label,
        until: admission.retryAt,
      },);
  return false;
}

//endregion Recording one member's admission
