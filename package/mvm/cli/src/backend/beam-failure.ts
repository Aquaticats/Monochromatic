/**
 Reading why a `beam` command failed, in the masked words mvm may repeat, and
 telling a capacity refusal, a shared-tier size refusal and any other apart.

 `beam` prints a failed VM command as one error line, so a capacity refusal is
 recognised by the words Beam's own client uses for it. The fragments are taken
 from the installed `beam-client` 0.2.245 (`beta9/channel.py`, `code="CAPACITY"`,
 and `beta9/abstractions/base/capacity.py`, `NoCapacityError`, `no_spare_capacity`)
 plus the plain words a gateway uses for the same state; a stand-in's words in a
 test are the stand-in's own and rest on no claim about the real provider.

 The shared tier's ceiling is not written in mvm: Beam's gateway answers
 `the shared tier supports at most 8 vCPU and 16 GiB RAM` for a machine that
 tier cannot hold (captured on 2026-12-16 from a real `beam --no-input --json vm
 new` with `--cpu-tier shared`, recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`).

 @module
 */

import {
  maskBeamText,
  type BeamAnswer,
} from './beam-command-runner.ts';

//region Failure words

/**
 What the command printed, masked and cut to one readable message.

 @param answer - what one run of the command answered

 @returns the masked words, or a sentence naming the status when it printed none

 @example
 ```ts
 const said = beamFailureText({ status: 1, stderr: 'Error: ...', stdout: '', timedOut: false });
 ```
 */
export function beamFailureText(answer: BeamAnswer,): string {
  /**
   Both streams masked so no provider address, identifier or link travels in the
   message.
   */
  const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
  /**
   How the command was ended before it finished, or empty text when it ended by itself.
   */
  const ended = answer.timedOut
    ? 'the command was stopped at its deadline'
    : ((answer.signalName === undefined) ? '' : `the command was ended by ${answer.signalName}`);
  if (said !== '')
    return (ended === '') ? said : `${ended} before it finished; it wrote: ${said}`;
  if (ended !== '')
    return `${ended} and wrote nothing`;
  if (answer.status === undefined)
    return 'the command ended by a signal and wrote nothing';
  return `the command exited ${String(answer.status,)} and wrote nothing`;
}

/**
 Whether a failed `beam vm new` refused the tier for capacity rather than for a
 wrong request, a missing credential or an existing name.

 @param answer - what the failed create answered

 @returns whether the tier was refused for capacity

 @example
 ```ts
 isCapacityRefusal({ status: 1, stderr: 'Error: no capacity for the spot tier', stdout: '', timedOut: false }); // true
 ```
 */
export function isCapacityRefusal(answer: BeamAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  /**
   Fragments Beam's capacity refusals carry.
   */
  const words = [
    'no capacity',
    'out of capacity',
    'capacity exhausted',
    'no spare capacity',
    'no_spare_capacity',
    'insufficient capacity',
    'resource exhausted',
    'resource_exhausted',
    'no spot',
    'spot unavailable',
    'spot tier is unavailable',
    'status": "capacity',
    'code="capacity"',
  ];
  for (const word of words) {
    if (text.includes(word,))
      return true;
  }
  if (text.includes('spot',)) {
    /**
     Words that make a failure mentioning spot a capacity refusal.
     */
    const capacityWords = [
      'capacity',
      'unavailable',
      'exhausted',
      'no spare',
      'sold out',
      'out of stock',
    ];
    for (const word of capacityWords) {
      if (text.includes(word,))
        return true;
    }
  }
  return false;
}

/**
 Whether a failed `beam vm new` refused because a machine of that name already
 stands, which means the machine under the name is another caller's and must
 not be removed.

 Beam's CLI wording `Error: name already exists` is the stand-in's capture of a
 same-name failure beside a standing machine (`beta9/cli/vm.py` and the gateway
 answer); `beta9/deployment/onboarding.py:80` words a VM's own check as
 `VM ... already exists. Choose a different --name.`, so both `already exists`
 forms are recognised.

 @param answer - what the failed create answered

 @returns whether the refusal was a name already taken

 @example
 ```ts
 isNameTakenRefusal({ status: 1, stderr: 'Error: name already exists', stdout: '', timedOut: false }); // true
 ```
 */
export function isNameTakenRefusal(answer: BeamAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  return text.includes('already exists',);
}

/**
 Whether a failed `beam vm new` refused because the account's concurrent vCPU
 limit is reached, which no other tier can help with.

 The gateway's code `concurrency_limit_reached` was captured from a real
 shared-tier create on 2026-12-17 while the account held thirty running spot
 vCPUs, recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.

 @param answer - what the failed create answered

 @returns whether the account's processor quota refused the create

 @example
 ```ts
 isAccountQuotaRefusal({ status: 1, stderr: 'Error: concurrency_limit_reached: cpu quota exceeded', stdout: '', timedOut: false }); // true
 ```
 */
export function isAccountQuotaRefusal(answer: BeamAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  return text.includes('concurrency_limit_reached',)
    || text.includes('cpu quota exceeded',);
}

/**
 The sentence a create throws when Beam's account processor limit is reached,
 naming how many running machines stand under the caller's prefix and under
 mvm's own prefix, and that one ending lets the call work again.

 @param count - running mvm machines under the caller's name prefix

 @param name - requested machine name without mvm's prefix

 @param prefix - caller's name prefix

 @param reason - Beam's own masked refusal words

 @param total - running mvm machines in the account

 @returns the message

 @example
 ```ts
 accountQuotaRefusalMessage({ count: 2, name: 'qd-03', prefix: 'qd-', reason: 'Error: concurrency_limit_reached: cpu quota exceeded', total: 4 });
 ```
 */
export function accountQuotaRefusalMessage({
  count,
  name,
  prefix,
  reason,
  total,
}: {
  readonly count: number;
  readonly name: string;
  readonly prefix: string;
  readonly reason: string;
  readonly total: number;
},): string {
  /**
   How the count of caller-prefix machines reads.
   */
  const callerCount = (count === 1)
    ? '1 machine stands'
    : `${String(count,)} machines stand`;
  /**
   How the count of all mvm machines reads.
   */
  const totalCount = (total === 1)
    ? '1 machine stands'
    : `${String(total,)} machines stand`;
  return `creating ${name} failed: the account's processors are all in use on Beam (${reason}). ${callerCount} under the caller's prefix "${prefix}", and ${totalCount} under the mvm- prefix in all; the call works again when one of them ends.`;
}

/**
 Whether a failed `beam vm new` refused the machine's size on the shared tier
 rather than for capacity, a missing credential, a network failure or a wrong
 image.

 Only the non-numeric words of Beam's refusal are matched, so a ceiling that
 moves needs no change here. A gateway answer of another kind never matches.

 @param answer - what the failed create answered

 @returns whether the shared tier refused the machine's size

 @example
 ```ts
 isSharedSizeRefusal({ status: 1, stderr: 'Error: the shared tier supports at most 8 vCPU and 16 GiB RAM', stdout: '', timedOut: false }); // true
 ```
 */
export function isSharedSizeRefusal(answer: BeamAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  return text.includes('shared tier',) && text.includes('supports at most',);
}

/**
 The message a create throws when a size was named outright, which Beam has no
 way to honour.

 @param serverType - the name the caller gave

 @param overrideFlag - the option the calling command parsed, when it has one

 @returns the refusal

 @example
 ```ts
 namedSizeRefusal({ overrideFlag: '--server-type', serverType: 'b3-8' });
 ```
 */
export function namedSizeRefusal({
  overrideFlag,
  serverType,
}: {
  readonly overrideFlag?: string;
  readonly serverType: string;
},): string {
  /**
   How the caller named the size, as the message spells it.
   */
  const namedBy = overrideFlag ?? 'the size option';
  return `Beam has no server types to name: a Beam machine is made at the virtual CPUs and memory asked for by --vcpus and --memory, so drop ${namedBy} "${serverType}" and give those floors instead`;
}

//endregion Failure words

/**
 The message a create or listing throws when a caller names a location, which
 Beam does not let mvm choose.

 @param location - the location the caller gave

 @returns the refusal

 @example
 ```ts
 locationRefusal({ location: 'bhs5' });
 ```
 */
export function locationRefusal({ location, }: { readonly location: string; },): string {
  return `Beam has no locations for mvm to choose from: every machine is made where Beam's own scheduling places it, so drop --location "${location}"`;
}

//region Tagged create failures

/**
 What kind of failure one Beam create ended with, so the virtual provider does
 not have to parse a thrown message.

 `capacity` and `account-quota` overflow to Google Cloud; `outage` overflows too;
 `name-taken`, `shared-size` and `malformed-config` do not.
 */
export type BeamCreateFailureKind =
  | 'account-quota'
    | 'capacity'
    | 'malformed-config'
    | 'name-taken'
    | 'outage'
    | 'shared-size';

/**
 A Beam create failure carrying the kind of refusal it was.

 @example
 ```ts
 throw new BeamCreateFailureError({ kind: 'capacity', message: 'no capacity' });
 ```
 */
export class BeamCreateFailureError extends Error {
  /**
   Kind of refusal this error carries.
   */
  readonly kind: BeamCreateFailureKind;

  /**
   The answer that caused this failure, when there was one.
   */
  readonly answer?: BeamAnswer;

  /**
   @param kind - kind of refusal
   
   @param message - message a person reads
   
   @param cause - underlying error, when there was one
   
   @param answer - the command answer that caused this failure, when there was one
   */
  constructor({
    answer,
    cause,
    kind,
    message,
  }: {
    readonly answer?: BeamAnswer;
    readonly cause?: unknown;
    readonly kind: BeamCreateFailureKind;
    readonly message: string;
  },) {
    super(
      message,
      cause === undefined ? undefined : { cause, },
    );
    this.name = 'BeamCreateFailureError';
    this.kind = kind;
    if (answer !== undefined)
      this.answer = answer;
  }
}

/**
 Classifies a Beam command answer that did not make a machine.

 @param answer - what the failed command answered

 @returns the failure kind the answer carries

 @example
 ```ts
 classifyBeamAnswer({ status: 1, stderr: 'Error: no capacity', stdout: '', timedOut: false }); // 'capacity'
 ```
 */
export function classifyBeamAnswer(answer: BeamAnswer,): BeamCreateFailureKind {
  if (isNameTakenRefusal(answer,))
    return 'name-taken';
  if (isAccountQuotaRefusal(answer,))
    return 'account-quota';
  if (isCapacityRefusal(answer,))
    return 'capacity';
  if (isSharedSizeRefusal(answer,))
    return 'shared-size';
  return 'outage';
}

/**
 Reads the kind of a failure a provider create threw.

 @param error - caught value

 @returns the kind, reading a tagged Beam failure, a missing executable or a
 malformed command variable directly and treating any other failure as an outage

 @example
 ```ts
 kindOfBeamCreateFailure(error);
 ```
 */
export function kindOfBeamCreateFailure(error: unknown,): BeamCreateFailureKind {
  if (error instanceof BeamCreateFailureError)
    return error.kind;
  if (Error.isError(error,) && (error.name === 'ExecutableNotFoundError'))
    return 'outage';
  if (Error.isError(error,) && (error.name === 'ToolCommandConfigError'))
    return 'malformed-config';
  if (Error.isError(error,) && (error.name === 'CommandTimedOutError'))
    return 'outage';
  return 'outage';
}

//endregion Tagged create failures
