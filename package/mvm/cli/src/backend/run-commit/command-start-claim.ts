/**
 The exclusive one-step claim a guest command phase makes in the machine before
 it does anything a person would mind twice, so two arrived sendings of one
 command run it once and the other ends without a status mvm takes for the
 command's own.

 @module
 */

/* oxlint-disable eslint/no-template-curly-in-string -- the guest shell reads these lines literally */
import { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS, } from './command-not-started.ts';
import { posixQuotedWord, } from '../run-report/guest-metrics-shell.ts';

//region Constants

/**
 Environment variable carrying which sending writes the claim, so the host can
 tell the sending that ran the command from a duplicate that ended after a
 resend.

 Only the host sets it; a command script run by hand uses the fallback word.
 */
export const RUN_COMMIT_CLAIM_TOKEN_ENV: string = 'MVM_RUN_COMMIT_CLAIM_TOKEN';

/**
 Exit status a sending uses when another sending already holds the claim.

 It is the same status mvm already reads as `the command never started`, so a
 duplicate that reached the run-commit core would not be reported as the
 command's own answer and would save no template.
 */
export const RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS: number = RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS;

//endregion Constants

//region Shell

/**
 The shell lines that claim one run's command phase start in one exclusive
 create, or end quietly at {@link RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS} when
 another sending already holds the claim.

 @param claimPath - guest file the winning sending creates exclusively

 @returns shell lines to put before anything the phase does

 @example
 ```ts
 const lines = commandStartClaimLines({ claimPath: '/root/.mvm-run-command-start.claim.1' });
 ```
 */
export function commandStartClaimLines({ claimPath, }: { readonly claimPath: string; },): readonly string[] {
  /**
   Quoted claim file path.
   */
  const path = posixQuotedWord(claimPath,);
  return [
    `mvm_run_commit_claim_file=${path}`,
    'mvm_run_commit_claim_token="${MVM_RUN_COMMIT_CLAIM_TOKEN:-claimed}"',
    String.raw`if ( set -C; printf '%s\n' "$mvm_run_commit_claim_token" > "$mvm_run_commit_claim_file" ) 2>/dev/null; then`,
    '  :',
    'else',
    '  if [ -e "$mvm_run_commit_claim_file" ]; then',
    `    exit ${String(RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS,)}`,
    '  fi',
    '  exit 1',
    'fi',
  ];
}

/**
 The lines that give one sending its claim token before the phase script, so
 its exclusive create records which connection won.

 @param script - guest phase script, whose claim lines read the token variable

 @param token - identifier of this sending, safe inside single quotes

 @returns the script with the token exported first

 @example
 ```ts
 const script = commandPhaseWithClaimToken({ script, token: 'sending-0' });
 ```
 */
export function commandPhaseWithClaimToken({
  script,
  token,
}: {
  readonly script: string;
  readonly token: string;
},): string {
  return `export ${RUN_COMMIT_CLAIM_TOKEN_ENV}=${posixQuotedWord(token,)}\n${script}`;
}

//endregion Shell
