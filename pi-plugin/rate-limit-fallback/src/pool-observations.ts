/**
 What one request observed while it looked for a member to answer it.
 @module
 */

import type { AssistantMessageEvent, } from '@earendil-works/pi-ai';
import type { FailureAnswer, } from './completion-failure-message.ts';
import type { Admission, } from './member-admission.ts';
import type { SpentQuotaAnswer, } from './member-capacity.ts';
import type { Member, } from './model-pools.ts';
import { withoutRetryWording, } from './policy-stop-message.ts';
import type {
  ProviderRetryWindow,
  RequestWaitsTaken,
} from './provider-window-wait.ts';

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
   Named reasons a member could not answer this request, each naming its member and its state.

   A member that was not admitted at all is named here when its admission decided, and so is a member
   that was asked and answered that its quota or balance is spent: that answer is why the request ends,
   and a request that finds no member to answer it owes what each member said rather than the last
   member's raw refusal. Entries stand in the pool's order, because a member is either stopped at
   admission or asked, never both.
   */
  admissionStops: string[];
  /**
   Members the pass that wrote these observations decided it could ask now, each by its exact label.

   A pass that only reports the state records this and asks nobody, so a request that reads it after
   such a pass learns that a member is free even though the pass before found it held: the window a
   member named can end between the two passes. A request that names a member here owes no failure,
   because it has a member to ask (`dispatch-request.ts`).
   */
  askableNow: string[];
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

//region What a request hands up

/**
 Whether the refusal this request met outranks the windows that stand in its way now.

 A refusal is handed back as it arrived, so Pi's own retry sees the status that caused it, unless this
 request already spent a wait and every able member is inside a window now: then no retry of the
 request ends anywhere but here, and the caller raises one failure naming each member and the time
 this request spent waiting instead.

 @param windowsStand - whether every able member is inside a provider-reported window now

 @param waited - what this request spent waiting before it gave up

 @returns whether the refusal is what this request hands up

 @example
 ```ts
 refusalOutranksWindows({ windowsStand: true, waited: { count: 0, totalMs: 0 } }); // true
 ```
 */
export function refusalOutranksWindows({
  windowsStand,
  waited,
}: {
  readonly windowsStand: boolean;
  readonly waited: RequestWaitsTaken;
},): boolean {
  if (waited.count === 0)
    return true;
  return !windowsStand;
}

//endregion The refusal a request hands up

//region Recording one member's admission

/**
 Record what one member's admission decided, and say whether the pool asks that member now.

 A member the pool holds after a failure that named no time is set aside to be asked last, and a
 member it cannot ask is named in the request's stops: one for a request's size or a local ceiling,
 and, separately, the provider's own window when that is what stopped it, because only a window a
 provider named can end while the request waits. A member the admission would ask is named in
 {@link PoolObservations.askableNow} instead, which a pass that asks nobody leaves to the caller to
 read.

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
    // One entry per member however many rounds of one request pass over it, because the round that asks
    // the deferred members asks each of them once.
    if (!deferred.includes(member,))
      deferred.push(member,);
    return false;
  }
  if (admission.stop === '') {
    observations.askableNow
      .push(label,);
    return true;
  }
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

//region The words a spent answer is named with

/**
 One member's stop, worded so a reader of a failure that asked nobody learns what it answered.

 The member's own sentence is kept, because a request that finds every member in this state owes what
 each of them said; the spans Pi's own retry classifier reads are replaced, as a policy stop's are, so
 that failure cannot restart the request at the members that just said their accounts cannot pay for
 it.

 @param label - exact provider and model that answered

 @param spent - the member's answer and the time it may be asked again

 @returns the stop sentence for one member

 @example
 ```ts
 spentQuotaStop({ label: 'synthetic/model', spent: { answer: '402 "no balance"', until: 0 } });
 ```
 */
export function spentQuotaStop({
  label,
  spent,
}: {
  readonly label: string;
  readonly spent: SpentQuotaAnswer;
},): string {
  /**
   Time the member may be asked again, as a person reads it.
   */
  const until = new Date(spent.until,).toISOString();
  /**
   What the member answered, as the adapter reported it.
   */
  const answer = withoutRetryWording(spent.answer,);
  /**
   The same text without the surrounding space a body may carry.
   */
  const said = answer.trim();
  /**
   The member, its state and when it is asked again.
   */
  const head = `${label} answered that its quota or balance is spent and is not asked again until ${until}`;
  return said === '' ? head : `${head}: ${said}`;
}

/**
 Record that a member answered that its quota or balance is spent, so this request names it.

 The member was asked, so nothing was recorded at admission; its answer is recorded here instead, for
 the request that learns it. A request whose every able member answered this way raises one failure
 naming each of them and what each said (`noEligibleMemberMessage`), which a person can act on and
 which Pi's own retry does not repeat at those members.

 @param observations - what this request has recorded so far, written here

 @param label - exact provider and model that answered

 @param spent - the member's answer and the time it may be asked again

 @example
 ```ts
 noteSpentQuotaAnswer({ observations, label: 'synthetic/model', spent });
 ```
 */
export function noteSpentQuotaAnswer({
  observations,
  label,
  spent,
}: {
  readonly observations: PoolObservations;
  readonly label: string;
  readonly spent: SpentQuotaAnswer;
},): void {
  observations.admissionStops
    .push(spentQuotaStop({
      label,
      spent,
    },),);
  // A spent balance is not the request's size, so a request whose other stops were all about size is
  // not one Pi could answer by compacting.
  observations.everyStopTooLarge = false;
}

//endregion The words a spent answer is named with
