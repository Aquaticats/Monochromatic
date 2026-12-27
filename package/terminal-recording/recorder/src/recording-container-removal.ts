/**
 Removing one recording container by the name its staging folder gave it.

 The removal is bounded by its own deadline, so a Podman client that hangs
 cannot keep a finished or interrupted recording open.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { runPodman, } from './environment-process.ts';
import { RecordingEnvironmentError, } from './errors.ts';

/**
 Deadline for removing a container after an interrupted replay.

 A local interrupted replay on 2026-12-22 had its container removed by this
 command at once; the deadline bounds a Podman client that hangs.
 */
const CONTAINER_REMOVAL_TIMEOUT_MS = 15_000;

/**
 Removes one recording container, ignoring a container already gone.

 @param containerName - Podman name derived from the replay staging folder

 @throws RecordingEnvironmentError when Podman cannot remove the container

 @example
 ```ts
 await removeRecordingContainer('terminal-recording-staging');
 ```
 */
export async function removeRecordingContainer(containerName: string,): Promise<void> {
  /**
   Abort controller bounding the removal command.
   */
  const controller = new AbortController();
  /**
   Timer that aborts a hanging removal.
   */
  const timer = setTimeout(
    function abortRemoval(): void {
      controller.abort();
    },
    CONTAINER_REMOVAL_TIMEOUT_MS,
  );
  /**
   Timer cleanup that clears the deadline when this helper ends.
   */
  using _timerCleanup = {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
    },
  };
  try {
    /**
     Podman removal result.
     */
    const removal = await runPodman({
      args: [
        'rm',
        '--force',
        '--ignore',
        '--time',
        '0',
        containerName,
      ],
      signal: controller.signal,
    },);
    if (removal.code !== 0) {
      /**
       Podman diagnostic text for the failed removal.
       */
      const detail = removal.stderr
        .trim()
        || removal.stdout
          .trim();
      throw new RecordingEnvironmentError(
        `could not remove recording container ${containerName}: podman rm exited ${String(removal.code,)}${detail === '' ? '' : `: ${detail}`}`,
      );
    }
  }
  catch (error) {
    if (error instanceof RecordingEnvironmentError)
      throw error;
    throw new RecordingEnvironmentError(
      `could not remove recording container ${containerName}: ${caughtValueText(error,)}`,
    );
  }
}
