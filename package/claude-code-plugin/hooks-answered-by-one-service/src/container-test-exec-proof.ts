/**
 Runs the in-container proof script through podman, retrying a podman refusal that only says the container was not ready yet.

 Why: a detached `podman run` handed to the run's service manager returns once the transient service starts, not once the
 container exists, so the first `podman exec` can meet a container that is not there yet.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';
import {
  type Answer,
  runOnHost,
} from './container-test-host-commands.ts';

/**
 How many times a refused proof session is tried before the refusal is reported.
 */
const PROOF_EXEC_ATTEMPTS = 4;

/**
 Milliseconds between two attempts.
 */
const PROOF_EXEC_RETRY_MILLISECONDS = 1_000;

/**
 The phrases a podman refusal says when the container or its shell is not ready yet.
 */
const NOT_READY_PHRASES: readonly string[] = [
  'can only create exec sessions',
  'timed out waiting for file',
  'container state improper',
  'no container with name or ID',
  'no such container',
];

/**
 Says whether a refusal only means the container was not ready yet.

 @param answer - what podman answered

 @returns whether the refusal carries one of the not-ready phrases

 @example
 ```ts
 const ready = isNotReadyYet({ answer, });
 ```
 */
function isNotReadyYet({ answer, }: { readonly answer: Answer },): boolean {
  if (answer.status === 0) {
    return false;
  }
  return NOT_READY_PHRASES.some(function namesNotReady(phrase,) {
    return answer.stderr
      .includes(phrase,);
  },);
}

/**
 Runs the proof script inside the container, retrying a refusal that says the container was not ready yet.

 @param podman - the podman program

 @param environment - variables added to podman's environment

 @param container - the container's name

 @param script - the script to run

 @param timeoutMilliseconds - the bound on one attempt

 @returns the final attempt's answer

 @example
 ```ts
 const proof = await runContainerProof({ podman, environment, container, script, timeoutMilliseconds, });
 ```
 */
export async function runContainerProof({
  podman,
  environment,
  container,
  script,
  timeoutMilliseconds,
}: {
  readonly podman: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly container: string;
  readonly script: string;
  readonly timeoutMilliseconds: number;
},): Promise<Answer> {
  /**
   The attempt numbers, one per allowed try.
   */
  const attempts = Array.from(
    { length: PROOF_EXEC_ATTEMPTS, },
    function attemptNumber(
      _,
      index,
    ) {
      return index + 1;
    },
  );
  for (const attempt of attempts) {
    /**
     What this attempt answered.
     */
    // Each attempt waits on the last one's refusal, so the next run follows this one.
    // oxlint-disable-next-line eslint/no-await-in-loop
    const answer = await runOnHost({
      program: podman,
      environment,
      args: [
        'exec',
        '--user=0',
        container,
        '/bin/sh',
        '-ec',
        script,
      ],
      timeoutMilliseconds,
    },);
    if (!isNotReadyYet({ answer, })) {
      return answer;
    }
    if (attempt < PROOF_EXEC_ATTEMPTS) {
      // The pause is the wait for the container to appear.
      // oxlint-disable-next-line eslint/no-await-in-loop
      await wait(PROOF_EXEC_RETRY_MILLISECONDS,);
    }
    else {
      return answer;
    }
  }
  throw new Error('the proof made no attempt, which the attempt count forbids',);
}
