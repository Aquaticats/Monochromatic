/**
 The Beam volume a `run-commit` worktree keeps between machines: the folder
 mounted at `/root` holds the toolchain, the checkout, its ignored build
 folders and the named results a run brings back.

 A volume is not a machine, so nothing stays running between runs. Creating it
 is idempotent on Beam, so a caller asks for it each run and keeps the volume
 it already has.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  maskBeamText,
  runBeam,
} from './runner.ts';
import { validateBeamName, } from './config.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest one volume create or file copy may take before mvm stops it.

 A 100 MB copy measured a few seconds; five minutes leaves room for a slow
 provider without waiting for ever.
 */
const VOLUME_TRANSFER_TIMEOUT_MS = 300_000;

/**
 The path inside the volume where the machine's home directory is mounted.

 The guest checkout lives under `/root`, so mounting the volume there carries
 the checkout, its ignored dependency and build folders and `.cargo` between
 runs.
 */
export const RUN_COMMIT_VOLUME_MOUNT_PATH = '/root';

//endregion Constants

//region Errors

/**
 Reports one failed Beam volume command with the provider's words masked.

 @param answer - failed answer

 @param what - operation named in the message

 @returns the refusal text

 @example
 ```ts
 volumeFailureText({ answer, what: 'creating volume qk-a' });
 ```
 */
function volumeFailureText({
  answer,
  what,
}: {
  readonly answer: {
    readonly status?: number;
    readonly stderr: string;
    readonly stdout: string;
    readonly timedOut: boolean;
  };
  readonly what: string;
},): string {
  /**
   The command's own words, masked.
   */
  const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
  if (answer.timedOut)
    return `the beam command for ${what} did not finish before its deadline${(said === '') ? '' : `; it said: ${said}`}`;
  return `the beam command for ${what} exited ${String(answer.status,)}${(said === '') ? '' : `: ${said}`}`;
}

//endregion Errors

//region Operations

/**
 Ensures the named Beam volume exists and answers its name.

 @param name - volume name without any Beam prefix

 @returns the same name

 @throws Error when the name is invalid or Beam refuses to create or find the volume

 @example
 ```ts
 await ensureBeamVolume({ name: 'qk-0123456789ab' });
 ```
 */
export async function ensureBeamVolume({ name, }: { readonly name: string; },): Promise<string> {
  validateBeamName(name,);
  /**
   Logger scoped to this operation.
   */
  const rl = tagged({
    tag: ensureBeamVolume.name,
    l,
  },);
  rl.info(`ensuring the Beam volume ${name} exists`,);
  /**
   What `beam volume create` answered.
   */
  const answer = await runBeam({
    args: [
      'volume',
      'create',
      name,
    ],
    deadlineMs: VOLUME_TRANSFER_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(volumeFailureText({
      answer,
      what: `volume create ${name}`,
    },),);
  }
  return name;
}

/**
 Copies one file out of the run's volume to the host, at a path relative to
 the caller's working directory.

 @param hostPath - destination path relative to the caller's working directory

 @param volumeName - volume the file lives in

 @param volumePath - path inside the volume

 @returns the host path written

 @throws Error when Beam refuses or cannot copy the file

 @example
 ```ts
 await copyFileFromBeamVolume({ hostPath: 'report.txt', volumeName: 'qk-a', volumePath: '.mvm/results/0' });
 ```
 */
export async function copyFileFromBeamVolume({
  hostPath,
  volumeName,
  volumePath,
}: {
  readonly hostPath: string;
  readonly volumeName: string;
  readonly volumePath: string;
},): Promise<string> {
  /**
   The source path Beam's copy command reads.
   */
  const source = `beam://${volumeName}/${volumePath}`;
  /**
   What `beam cp` answered.
   */
  const answer = await runBeam({
    args: [
      'cp',
      source,
      hostPath,
    ],
    deadlineMs: VOLUME_TRANSFER_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(volumeFailureText({
      answer,
      what: `copying ${volumePath} from volume ${volumeName}`,
    },),);
  }
  return hostPath;
}

//endregion Operations
