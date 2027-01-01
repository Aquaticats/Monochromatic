/**
 What a `run-commit` create refusal means for a caller: whether the provider
 refused because it had no machine to rent.

 @module
 */

import { ExecutableNotFoundError, } from '../../spawn-errors.ts';
import { kindOfAwsCreateFailure, } from '../aws/refusal-kinds.ts';
import { kindOfBeamCreateFailure, } from '../beam/failure.ts';
import { kindOfGcloudRunCommitFailure, } from '../gcloud/run-commit-failure.ts';
import { isLocalCapacityFailure, } from '../local-capacity-failure.ts';
import { ContainerRouteFailureError, } from '../route-failure.ts';

//region Classification

/**
 Whether a provider's refused create left no machine to rent.

 @param error - what the provider's create threw

 @param provider - provider word of the attempt

 @returns whether the refusal says no machine of that provider could be had

 @example
 ```ts
 runCommitRefusedForNoMachine({ error: new BeamCreateFailureError({ kind: 'capacity', message: 'full' }), provider: 'beam' }); // true
 ```
 */
export function runCommitRefusedForNoMachine({
  error,
  provider,
}: {
  readonly error: unknown;
  readonly provider: string;
},): boolean {
  if (error instanceof ContainerRouteFailureError)
    return (error.kind === 'capacity') || (error.kind === 'quota')
      || (error.kind === 'outage');
  if (provider === 'beam') {
    /**
     Kind the Beam create gave its refusal.
     */
    const kind = kindOfBeamCreateFailure(error,);
    return (kind === 'capacity') || (kind === 'account-quota')
      || (kind === 'outage');
  }
  if (provider === 'gcloud') {
    /**
     Kind the Google Cloud run-commit create gave its refusal.
     */
    const kind = kindOfGcloudRunCommitFailure(error,);
    return (kind === 'capacity') || (kind === 'quota')
      || (kind === 'outage');
  }
  if (provider === 'aws') {
    /**
     Kind the AWS create gave its refusal, where a missing sign-in is signed-out
     and not an outage.
     */
    const kind = kindOfAwsCreateFailure(error,);
    return (kind === 'capacity') || (kind === 'quota')
      || (kind === 'outage');
  }
  if ((provider === 'libvirt') || (provider === 'podman'))
    return isLocalCapacityFailure(error,) && (!(error instanceof ExecutableNotFoundError));
  return false;
}

//endregion Classification
