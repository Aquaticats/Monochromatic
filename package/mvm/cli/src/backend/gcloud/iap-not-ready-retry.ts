/**
 Running one Google Cloud SSH or SCP command again while IAP still answers that
 the freshly made instance is not ready for a tunnel.

 IAP's troubleshooting FAQ lists `4047` as an instance that does not exist or
 has not finished starting, and `4003` as a backend connection the firewall or a
 not-yet-listening service refuses; the Google Cloud SDK raises both from
 `googlecloudsdk.api_lib.compute.iap_tunnel_websocket.py:557-570` before an SSH
 session exists. SSH itself says `Connection to UNKNOWN port 65535 timed out`
 when the tunnel stood and the server's greeting did not come within
 `ConnectTimeout`, which happened from an overloaded workstation on 2026-12-23;
 no command has started then either. Any other failure is the command's own or
 SSH's own and is returned at once with its words.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { maskGcloudText, } from './masking.ts';
import {
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
import {
  GCLOUD_SSH_READY_TIMEOUT_MS,
  gcloudSshReadyPollMs,
} from './run-commit-ssh-ready.ts';

//region Constants

/**
 Lower-cased parts of an answer that say no command has started on the
 instance: `4047: 'Failed to lookup instance'` and `4003: 'failed to connect to
 backend'` from IAP, and SSH's own words for a greeting that did not come
 through the tunnel. SSH names `UNKNOWN port 65535` only for a connection
 through a proxy command such as gcloud's tunnel, so an `ssh` the caller's own
 command runs on the machine does not match and is never run twice.
 */
const IAP_NOT_READY_MARKERS: readonly string[] = [
  'failed to lookup instance',
  'failed to connect to backend',
  'connection to unknown port 65535 timed out',
];

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Retrying

/**
 Whether one failed SSH or SCP answer says that no command has started, because
 IAP or the instance behind the tunnel did not answer yet.

 @param said - command words, lower-cased

 @returns whether one of the not-ready markers stands in `said`

 @example
 ```ts
 isIapNotReadyFailure("error while connecting [4047: 'failed to lookup instance']"); // true
 ```
 */
export function isIapNotReadyFailure(said: string,): boolean {
  return IAP_NOT_READY_MARKERS.some(function mentions(marker,) {
    return said.includes(marker,);
  },);
}

/**
 Runs one gcloud SSH or SCP command, trying again after a poll interval while
 its answer says IAP cannot yet find or reach the fresh instance, and returning
 any other answer at once.

 @param args - words after the executable's own

 @param deadlineMs - milliseconds one command attempt may run

 @param formatJson - whether `--format=json` is added

 @param forwardStdin - whether the command reads this process's own input

 @param name - VM name without mvm's prefix, for the waiting line

 @param project - project record whose id is masked in the answer's words

 @param signal - abort signal that stops the wait

 @returns the successful answer, a non-ready answer when the bound passes, or
 an immediate failure answer

 @example
 ```ts
 const answer = await runGcloudWaitingForIap({
   args: ['compute', 'ssh', 'ubuntu@mvm-dev', '--command=true'],
   deadlineMs: 60_000,
   name: 'dev',
   project,
 });
 ```
 */
export async function runGcloudWaitingForIap({
  args,
  deadlineMs,
  formatJson,
  forwardStdin,
  name,
  project,
  signal,
}: {
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly formatJson?: boolean;
  readonly forwardStdin?: boolean;
  readonly name: string;
  readonly project: GcloudProject;
  readonly signal?: AbortSignal;
},): Promise<GcloudAnswer> {
  /**
   Logger scoped to this wait.
   */
  const rl = tagged({
    tag: runGcloudWaitingForIap.name,
    l,
  },);
  /**
   When this run's wait for IAP to know the fresh instance began.
   */
  const startedAt = Date.now();
  /**
   Attempts made so far.
   */
  const state = { attempts: 0, };
  for (;;) {
    state.attempts += 1;
    /**
     What one attempt answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one attempt at a time so a not-ready answer can be waited out
    const answer = await runGcloud({
      args,
      deadlineMs,
      ...(formatJson === undefined ? {} : { formatJson, }),
      ...(forwardStdin === undefined ? {} : { forwardStdin, }),
      ...(signal === undefined ? {} : { signal, }),
    },);
    if (answer.timedOut || (answer.status === 0)) {
      if (state.attempts > 1) {
        rl.info(`Google Cloud machine ${VM_PREFIX}${name} answered through IAP after ${String(Date.now() - startedAt,)}ms`);
      }
      return answer;
    }
    /**
     The attempt's own words, masked before matching.
     */
    const said = maskGcloudText({
      project: project.id,
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    if (!isIapNotReadyFailure(said.toLowerCase(),))
      return answer;
    /**
     Milliseconds this wait has spent trying.
     */
    const elapsedMs = Date.now() - startedAt;
    if (elapsedMs >= GCLOUD_SSH_READY_TIMEOUT_MS)
      return answer;
    if (signal?.aborted === true)
      return answer;
    if (state.attempts === 1) {
      rl.info(`waiting for Google Cloud machine ${VM_PREFIX}${name} to register for IAP before running its command`);
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval while IAP lacks the fresh instance
    await wait(gcloudSshReadyPollMs(),);
  }
}

//endregion Retrying
