/**
 Exec, interactive shell, file transfer, and ephemeral run on the Beam backend.

 Commands run through `beam vm exec`, whose JSON mode carries the guest command's
 exit code and both streams separately. A pushed file streams its raw bytes through
 standard input, because a snapshot can be hundreds of megabytes and a buffer or
 string would hit the runtime's string length limit; a pulled file returns as
 base64 on standard output. Both use the same command because Beam's own `vm scp`
 needs SSH enabled and a create here passes `--no-ssh` so `ssh-keygen` never runs.

 @module
 */

import { createReadStream, } from 'node:fs';
import { once, } from 'node:events';

import { VM_PREFIX, } from '../../config.ts';
import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import type { RunOutcome, } from '../types.ts';
import { beamClone, } from './clone.ts';
import { validateBeamName, } from './config.ts';
import { beamCreate, } from './create.ts';
import { beamDestroy, } from './destroy-and-list.ts';
import { isRecord, } from './records.ts';
import {
  maskBeamText,
  runBeam,
  type BeamAnswer,
} from './runner.ts';

//region Constants

/**
 Longest one `beam vm exec` may take when no caller deadline applies.

 A command can legitimately take a long time (a test build measured 113.5 s in
 issue 6977); this bound keeps a stuck command from waiting for ever while leaving
 ample room for the work mvm hands a machine.
 */
const EXEC_TIMEOUT_MS = 3_600_000;

/**
 How many bytes of a pulled file one `beam vm exec` call returns, before base64.

 Six mebibytes becomes eight mebibytes of base64, below the 16 MiB gRPC message
 limit that made a larger file fail with ResourceExhausted, while keeping the
 number of round trips small for the megabyte-sized logs a gate pulls.
 */
export const PULL_CHUNK_BYTES: number = 6_291_456;

//endregion Constants

//region Answers

/**
 Parses the JSON `beam vm exec --json` printed, or throws the CLI's own words
 masked.

 @param answer - what the exec command answered

 @returns the parsed JSON value

 @throws Error when the command timed out or printed no JSON

 @example
 ```ts
 const parsed = parsedExecJson({ answer });
 ```
 */
function parsedExecJson(answer: BeamAnswer,): unknown {
  if (answer.timedOut) {
    /**
     The command's own words, masked.
     */
    const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
    throw new Error(
      `the beam command for vm exec did not finish before its deadline${(said === '') ? '' : `; it said: ${said}`}`,
    );
  }
  try {
    return JSON.parse(answer.stdout,);
  }
  catch (error) {
    /**
     The command's own words, masked.
     */
    const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
    throw new Error(
      `the beam command for vm exec printed no JSON${
        (answer.status === undefined) ? '' : ` (exited ${String(answer.status,)})`
      }${(said === '') ? '' : `: ${said}`}`,
      { cause: error, },
    );
  }
}

/**
 Reads the JSON `beam vm exec --json` printed, keeping only the guest command's
 exit code and both streams.

 `beam vm exec` exits with the guest command's own status, so a nonzero status is
 the command's answer and not a failure of the CLI: the JSON on standard output is
 read first. A CLI failure that printed no such JSON is reported with its words
 masked.

 @param answer - what the exec command answered

 @returns the guest command's exit code and both streams

 @throws Error when the command timed out, printed no JSON, or printed JSON
 without the fields an exec result carries

 @example
 ```ts
 const result = execResultOf({ answer });
 ```
 */
function execResultOf(answer: BeamAnswer,): ExecResult {
  /**
   Parsed JSON value of the command's standard output.
   */
  const parsed = parsedExecJson(answer,);
  if (!isRecord(parsed,)) {
    throw new Error('the beam command for vm exec answered JSON that is not an object',);
  }
  /**
   Guest command's exit code, stderr and stdout, read from the answer.
   */
  const {
    exit_code: exitCode,
    stderr,
    stdout,
  } = parsed;
  if ((typeof exitCode) !== 'number') {
    throw new Error('the beam command for vm exec answered a record with no numeric exit_code',);
  }
  return {
    exitCode,
    stderr: ((typeof stderr) === 'string') ? stderr : '',
    stdout: ((typeof stdout) === 'string') ? stdout : '',
  };
}

/**
 Runs one shell line inside a Beam machine and returns the guest command's exit
 code and both streams.

 @param name - VM name without the mvm- prefix

 @param command - line the guest's shell reads

 @param standardInput - whether the guest command may read this process's input

 @returns captured stdout, stderr, and exit code

 @example
 ```ts
 const result = await runShellLine({ command: 'uname -a', name: 'dev-01' });
 ```
 */
async function runShellLine({
  command,
  name,
  standardInput = 'end',
}: {
  readonly name: string;
  readonly command: string;
  readonly standardInput?: 'end' | 'forward';
},): Promise<ExecResult> {
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   What the exec command answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullName,
      '--',
      'sh',
      '-c',
      command,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
    forwardStdin: standardInput === 'forward',
  },);
  return execResultOf(answer,);
}

//endregion Answers

//region Operations

/**
 Runs a command inside a Beam machine.

 @param name - VM name without the mvm- prefix

 @param standardInput - `end` to give the command an input already at its end,
 or `forward` to hand it this process's own standard input

 @param words - words the caller gave, which become the line the guest's shell
 reads

 @returns captured stdout, stderr, and exit code

 @example
 ```ts
 const result = await beamExec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export async function beamExec({
  name,
  standardInput,
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  validateBeamName(name,);
  /**
   Line the guest's POSIX shell reads, built from the caller's words.
   */
  const command = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  return await runShellLine({
    command,
    name,
    ...(standardInput === undefined ? {} : { standardInput, }),
  },);
}

/**
 Opens an interactive shell inside a Beam machine, attached to this process's
 own terminal streams.

 @param name - VM name without the mvm- prefix

 @example
 ```ts
 await beamShell({ name: 'dev-01' });
 ```
 */
export function beamShell({ name, }: { readonly name: string; },): Promise<void> {
  validateBeamName(name,);
  throw new Error(
    `mvm cannot open an interactive shell on the beam backend: every Beam machine is made with --no-ssh so ssh-keygen never runs (this workstation's AppArmor profile refuses ssh-keygen below ~/.beam/ssh), and an interactive shell needs SSH; run a command with \`mvm --backend beam exec ${name} -- <command>\`, or push a script and run it the same way`,
  );
}

/**
 Pushes a host file into a Beam machine through `beam vm exec`, streaming its raw
 bytes into the guest command's standard input.

 @param guestPath - destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @returns the guest path the file was written to

 @throws Error when the decode command fails in the guest

 @example
 ```ts
 await beamPush({ guestPath: '/root/a', hostPath: '/tmp/a', name: 'dev-01' });
 ```
 */
export async function beamPush({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  validateBeamName(name,);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   The host file's bytes, streamed so a snapshot larger than a JavaScript string
   never has to be encoded into one.
   */
  const stream = createReadStream(hostPath,);
  /**
   Closes the read stream however the commands below end.
   */
  using _closingStream = {
    [Symbol.dispose](): void {
      stream.destroy();
    },
  };
  await once(
    stream,
    'open',
  );
  /**
   What the write command answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullName,
      '--',
      'sh',
      '-c',
      'cat > "$1"',
      'sh',
      guestPath,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
    stdinStream: stream,
  },);
  /**
   The guest command's result.
   */
  const result = execResultOf(answer,);
  if (result.exitCode !== 0) {
    throw new Error(
      `pushing ${hostPath} into ${name} at ${guestPath} exited ${String(result.exitCode,)}: ${
        maskBeamText(result.stderr
          .trim(),)
      }`,
    );
  }
  return guestPath;
}

/**
 Pulls a file out of a Beam machine through `base64` in `beam vm exec`.

 @param guestPath - source path on the machine

 @param name - VM name without the mvm- prefix

 @returns file contents

 @throws Error when the guest command fails

 @example
 ```ts
 const bytes = await beamPull({ guestPath: '/root/out.txt', name: 'dev-01' });
 ```
 */
export async function beamPull({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<Buffer> {
  validateBeamName(name,);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   What the size command answered.
   */
  const sizeAnswer = await runBeam({
    args: [
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullName,
      '--',
      'stat',
      '--format=%s',
      '--',
      guestPath,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
  },);
  /**
   The size command's result.
   */
  const sizeResult = execResultOf(sizeAnswer,);
  if (sizeResult.exitCode !== 0) {
    throw new Error(
      `pulling ${guestPath} from ${name} exited ${String(sizeResult.exitCode,)}: ${
        maskBeamText(sizeResult.stderr
          .trim(),)
      }`,
    );
  }
  /**
   The size command's own text, trimmed once.
   */
  const sizeText = sizeResult.stdout
    .trim();
  /**
   Length of the guest file in bytes.
   */
  const size = Math.trunc(Number(sizeText,),);
  if ((!Number.isSafeInteger(size,)) || (size < 0))
    throw new Error(`pulling ${guestPath} from ${name} read the size '${sizeText}'`);
  /**
   Every chunk read so far, in file order.
   */
  const chunks = await Promise.all(
    Array.from(
      { length: Math.ceil(size / PULL_CHUNK_BYTES,), },
      async function pullBlock(
        _unused: unknown,
        block: number,
      ): Promise<Buffer> {
        /**
         What one chunk's base64 command answered.
         */
        const answer = await runBeam({
          args: [
            'vm',
            'exec',
            '--cwd',
            '/root',
            fullName,
            '--',
            'sh',
            '-c',
            'dd if="$1" bs=6291456 skip="$2" count=1 2>/dev/null | base64',
            'sh',
            guestPath,
            String(block,),
          ],
          deadlineMs: EXEC_TIMEOUT_MS,
        },);
        /**
         The chunk command's result.
         */
        const result = execResultOf(answer,);
        if (result.exitCode !== 0) {
          throw new Error(
            `pulling ${guestPath} from ${name} block ${String(block,)} exited ${String(result.exitCode,)}: ${
              maskBeamText(result.stderr
                .trim(),)
            }`,
          );
        }
        return Buffer.from(
          result.stdout,
          'base64',
        );
      },
    ),
  );
  return Buffer.concat(chunks,);
}

/**
 Creates an ephemeral Beam machine, runs a command in it, then destroys it.

 @param from - source machine to clone from

 @param memoryGiB - least memory the fresh machine may have, in gibibytes

 @param network - whether the guest gets a network device; a Beam machine has the
 provider's interface, so `none` is refused here

 @param vcpus - fewest virtual CPUs the fresh machine may have

 @param words - words the caller gave, which become the line the guest's shell
 reads

 @returns captured stdout, stderr, and exit code, and whether the machine is
 confirmed gone

 @throws Error when a floor is asked beside a clone, or a guest with no network
 device is asked for

 @example
 ```ts
 const result = await beamRun({ words: ['uname -a'] });
 ```
 */
export function beamRun({
  from,
  memoryGiB,
  network,
  vcpus,
  words,
}: {
  readonly from?: string;
  readonly memoryGiB?: number;
  readonly network?: NetworkMode;
  readonly vcpus?: number;
  readonly words: readonly string[];
},): Promise<RunOutcome> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'beam',
    ...(network === undefined ? {} : { network, }),
  },);
  return ephemeralRun({
    ...(from !== undefined ? { from, } : {}),
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...(network === undefined ? {} : { network, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
    words,
    ops: {
      clone: beamClone,
      create: beamCreate,
      destroy: beamDestroy,
      exec: beamExec,
      kind: 'beam',
    },
  },);
}

//endregion Operations
