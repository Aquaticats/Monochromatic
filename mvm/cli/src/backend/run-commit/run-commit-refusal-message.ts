/**
 The sentences `run-commit` prints when no provider offer can run a job: what
 each provider refused and why each other offer was passed over, with the
 `--needs-vm` hint a job that needs a virtual machine can use.

 @module
 */

//region Constants

/**
 Advice naming the flag that lets a job which needs one rent a virtual machine.
 */
export const NEEDS_VM_HINT = 'declare a need only a virtual machine meets with --needs-vm when the job needs one';

//endregion Constants

//region Messages

/**
 Builds the message naming every passed-over offer when no provider offer can run
 a job.

 @param machineName - ephemeral machine name without mvm's prefix

 @param passovers - one sentence per offer passed over, in the order tried

 @returns the message a person reads

 @example
 ```ts
 runCommitNoOfferMessage({ machineName: 'wt-e1a2b3c4', passovers: ['the gcloud-run provider: no standing filesystem'] });
 ```
 */
export function runCommitNoOfferMessage({
  machineName,
  passovers,
}: {
  readonly machineName: string;
  readonly passovers: readonly string[];
},): string {
  /**
   Clause naming every passed-over offer, empty when none was recorded.
   */
  const passedOver = (passovers.length === 0)
    ? ''
    : `; passed over: ${passovers.join('; ',)}`;
  return `mvm run-commit: no provider offer can run this job for ${machineName}${passedOver}; ${NEEDS_VM_HINT}`;
}

/**
 Builds the message naming each refused provider and each passed-over offer when
 every provider attempt refused.

 @param fullName - full provider name of the machine that was not made

 @param refusals - one sentence per refused offer, in the order tried

 @param passovers - one sentence per offer passed over, in the order tried

 @returns the message a person reads

 @example
 ```ts
 runCommitExhaustedMessage({ fullName: 'mvm-wt-e1a2b3c4', passovers: [], refusals: ['beam-container: capacity refusal'] });
 ```
 */
export function runCommitExhaustedMessage({
  fullName,
  passovers,
  refusals,
}: {
  readonly fullName: string;
  readonly passovers: readonly string[];
  readonly refusals: readonly string[];
},): string {
  /**
   Clause naming every passed-over offer, empty when none was recorded.
   */
  const passedOver = (passovers.length === 0)
    ? ''
    : `; passed over: ${passovers.join('; ',)}`;
  return `mvm run-commit could not create ${fullName} on any provider: ${refusals.join('; ',)}${passedOver}; ${NEEDS_VM_HINT}`;
}

//endregion Messages
