/**
 Prepares the setup and command phase scripts for a port whose phases claim
 their start in the machine before doing anything else, with either plain
 scripts or the measured two-phase wrapper.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { commandStartClaimLines, } from './command-start-claim.ts';
import { RUN_COMMIT_MARK_PATH, } from '../run-report/guest-metrics.ts';
import { runCommitTwoPhaseGuestScripts, } from '../run-report/run-commit-two-phase-metrics.ts';

//region Shapes

/**
 Plain or measured phase scripts with the exclusive start claim paths they use.
 */
export type ClaimedPhaseScripts = {
  readonly commandClaimPath?: string;
  readonly commandScript: string;
  readonly setupClaimPath?: string;
  readonly setupScript: string;
};

//endregion Shapes

//region Scripts

/**
 Builds one port's phase scripts, adding the exclusive start claim paths when
 the port claims its phase starts.

 @param claimsGuestPhaseStart - whether the port claims each phase start

 @param commandScript - plain command phase script

 @param measured - whether the two-phase measurement wrapper is applied

 @param setupScript - plain setup phase script

 @returns the scripts and the claim paths they name, when any

 @example
 ```ts
 const scripts = claimedPhaseScriptsOf({ claimsGuestPhaseStart: true, commandScript: 'true', measured: false, setupScript: 'true' });
 ```
 */
export function claimedPhaseScriptsOf({
  claimsGuestPhaseStart,
  commandScript,
  measured,
  setupScript,
}: {
  readonly claimsGuestPhaseStart: boolean;
  readonly commandScript: string;
  readonly measured: boolean;
  readonly setupScript: string;
},): ClaimedPhaseScripts {
  if (!claimsGuestPhaseStart) {
    return measured
      ? runCommitTwoPhaseGuestScripts({
        commandScript,
        setupScript,
      },)
      : {
        commandScript,
        setupScript,
      };
  }
  /**
   Claim files this run's setup and command phases create exclusively.
   */
  const claimPaths = {
    command: `${RUN_COMMIT_MARK_PATH}.command-claim.${randomUUID()}`,
    setup: `${RUN_COMMIT_MARK_PATH}.setup-claim.${randomUUID()}`,
  };
  if (measured) {
    return {
      ...runCommitTwoPhaseGuestScripts({
        commandClaimPath: claimPaths.command,
        commandScript,
        setupClaimPath: claimPaths.setup,
        setupScript,
      },),
      commandClaimPath: claimPaths.command,
      setupClaimPath: claimPaths.setup,
    };
  }
  return {
    commandClaimPath: claimPaths.command,
    commandScript: [
      ...commandStartClaimLines({ claimPath: claimPaths.command, }),
      commandScript,
    ].join('\n',),
    setupClaimPath: claimPaths.setup,
    setupScript: [
      ...commandStartClaimLines({ claimPath: claimPaths.setup, }),
      setupScript,
    ].join('\n',),
  };
}

//endregion Scripts
