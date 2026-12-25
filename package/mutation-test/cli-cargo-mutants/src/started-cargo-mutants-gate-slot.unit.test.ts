/**
 Starts the `cargo-mutants-gate-slot` command as a campaign does, around small Node programs of the test's own, with a
 slot folder of the test's own, so no campaign of this host is held up or waited for.

 Its `PATH` holds links to the three programs it starts by name: `nice`, `flock` and `sync`.

 @module
 */

import {
  type ChildProcessByStdio,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  mkdir,
  symlink,
} from 'node:fs/promises';
import {
  constants,
  getPriority,
} from 'node:os';
import { join, } from 'node:path';
import type {
  Readable,
  Writable,
} from 'node:stream';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  flockProgram,
  lockDirectorySegment,
  niceProgram,
  scratchSegments,
  slotNiceAdjustment,
} from './constants.ts';

//region Constants

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../bin/gate-slot.ts', import.meta.url,),);

/**
 Programs the gate starts by name, each linked from the host's `/usr/bin` into the command's `PATH`: the priority it
 runs the program at, the lock an earlier release is asked by, and the flush of a claim file.
 */
const GATE_PROGRAMS = [niceProgram, flockProgram, 'sync',] as const;

/**
 Exit status of the gated program, chosen to differ from any the gate answers with itself.
 */
const PROGRAM_STATUS = 7;

/**
 Offset a shell adds to a signal's number for a command that signal ended.
 */
const SIGNAL_STATUS_BASE = 128;

/**
 Notice interval of a gate that has to say it is waiting, short so the case does not wait long for it.
 */
const NOTICE_INTERVAL_MS = 100;

/**
 Bound of every started process.
 */
const COMMAND_DEADLINE_MS = 60_000;

/**
 Gated program that holds its slot until its standard input ends, after saying it holds it. It ends by itself after the
 bound, so a gate that lets go of it leaves nothing running.
 */
const HOLDING_PROGRAM = `process.stdout.write('holding ' + process.pid + '\\n')
process.stdin.on('end', () => process.exit(0)).resume()
setTimeout(() => process.exit(1), ${String(COMMAND_DEADLINE_MS,)}).unref()`;

/**
 Gated program that says it ran.
 */
const RAN_PROGRAM = String.raw`process.stdout.write('ran\n')`;

//endregion Constants

//region Helpers

/**
 One started gate with everything it has printed so far.
 */
type Gate = {
  /** The gate's process. */
  readonly child: ChildProcessByStdio<Writable, Readable, Readable>;
  /** Both streams so far. */
  readonly printed: { stdout: string; stderr: string };
  /** Settles with the exit status once the gate has ended and both streams are read. */
  readonly ended: Promise<unknown>;
};

/**
 Make the command's `PATH` in a disposable folder.

 @param folder - disposable folder

 @returns folder holding the links to {@link GATE_PROGRAMS}

 @example
 ```ts
 await programsIn('/a/disposable/folder');
 ```
 */
async function programsIn(folder: string,): Promise<string> {
  /**
   The command's whole `PATH`.
   */
  const programs = join(folder, 'programs',);
  await mkdir(programs,);
  await Promise.all(GATE_PROGRAMS.map(async function link(program,) {
    await symlink(`/usr/bin/${program}`, join(programs, program,),);
  },),);
  return programs;
}

/**
 Start the command with the given arguments.

 @param folder - disposable folder, the command's home

 @param programs - its `PATH`

 @param args - command-line arguments

 @returns the started gate

 @example
 ```ts
 startGate({ folder, programs, args: ['--', process.execPath, '-e', ''] });
 ```
 */
function startGate({
  folder,
  programs,
  args,
}: {
  readonly folder: string;
  readonly programs: string;
  readonly args: readonly string[];
},): Gate {
  /**
   The gate's process.
   */
  const child = spawn(process.execPath, [COMMAND_PATH, ...args,], {
    cwd: folder,
    env: {
      HOME: folder,
      PATH: programs,
      TMPDIR: folder,
    },
    stdio: ['pipe', 'pipe', 'pipe',],
    timeout: COMMAND_DEADLINE_MS,
  },);
  /**
   What it has printed.
   */
  const printed = { stdout: '', stderr: '', };
  child.stdout
    .setEncoding('utf8',)
    .on('data', function keepOutput(chunk: string,) {
      printed.stdout += chunk;
    },);
  child.stderr
    .setEncoding('utf8',)
    .on('data', function keepError(chunk: string,) {
      printed.stderr += chunk;
    },);
  return {
    child,
    printed,
    ended: (async function exitStatus(): Promise<unknown> {
      /**
       Arguments of the close event, of which the first is the exit status.
       */
      const closed: readonly unknown[] = await once(child, 'close',);
      return closed[0];
    })(),
  };
}

/**
 Wait until one stream of a gate holds some text.

 @param gate - started gate

 @param stream - which stream

 @param wanted - text waited for

 @throws Error when the gate ends without having printed it

 @example
 ```ts
 await printedBy({ gate, stream: 'stdout', wanted: 'holding' });
 ```
 */
async function printedBy({
  gate,
  stream,
  wanted,
}: {
  readonly gate: Gate;
  readonly stream: 'stderr' | 'stdout';
  readonly wanted: string;
},): Promise<void> {
  while (!gate.printed[stream].includes(wanted,)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look waits for the next chunk or the gate's end
    const happened = await Promise.race([
      (async function nextChunk(): Promise<'more'> {
        await once(gate.child[stream], 'data',);
        return 'more';
      })(),
      (async function gateEnded(): Promise<'ended'> {
        await gate.ended;
        return 'ended';
      })(),
    ],);
    if ((happened === 'ended') && (!gate.printed[stream].includes(wanted,))) {
      throw new Error(
        `the gate ended without printing ${JSON.stringify(wanted,)}; standard error: ${gate.printed.stderr}`,
      );
    }
  }
}

//endregion Helpers

await describe({
  name: 'the started cargo-mutants-gate-slot command',
  children: [
    it({
      name: 'runs the program at the lowest priority on the caller\'s own streams and ends with its status',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'gate-slot-started-', },);
        const programs = await programsIn(folder.path,);
        /**
         Program that reports its priority, repeats its input and ends with a status of its own.
         */
        const program = `const { getPriority } = require('node:os')
process.stdout.write('priority ' + getPriority() + '\\n')
process.stderr.write('on standard error\\n')
process.stdin.pipe(process.stdout)
process.stdin.on('end', () => { process.exitCode = ${String(PROGRAM_STATUS,)} })`;
        const gate = startGate({
          folder: folder.path,
          programs,
          args: ['--lock-dir', join(folder.path, 'slots',), '--', process.execPath, '-e', program,],
        },);
        gate.child.stdin.end('typed to the gate\n',);
        expect(await gate.ended,).toBe(PROGRAM_STATUS,);
        expect(gate.printed.stdout,).toBe(
          `priority ${String(Math.min(constants.priority.PRIORITY_LOW, getPriority() + slotNiceAdjustment,),)}\n`
            + 'typed to the gate\n',
        );
        expect(gate.printed.stderr,).toBe('on standard error\n',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'waits while the only slot is held, naming the holder, and runs once it is given back',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'gate-slot-started-', },);
        const programs = await programsIn(folder.path,);
        /**
         Slot folder both gates share.
         */
        const slots = join(folder.path, 'slots',);
        /**
         Options both gates are given.
         */
        const options = ['--slot-count', '1', '--lock-dir', slots,] as const;
        const holder = startGate({
          folder: folder.path,
          programs,
          args: [...options, '--', process.execPath, '-e', HOLDING_PROGRAM,],
        },);
        await printedBy({ gate: holder, stream: 'stdout', wanted: 'holding', },);
        const waiter = startGate({
          folder: folder.path,
          programs,
          args: [
            ...options,
            '--notice-interval-ms',
            String(NOTICE_INTERVAL_MS,),
            '--',
            process.execPath,
            '-e',
            RAN_PROGRAM,
          ],
        },);
        await printedBy({ gate: waiter, stream: 'stderr', wanted: 'a slot frees when its holder ends.\n', },);
        expect(waiter.printed.stderr.split('\n',)[0],).toBe(
          `gate-slot: waiting for a free slot in ${slots}: all 1 slots are held `
            + `(slot 1: process ${String(holder.child.pid,)}); a slot frees when its holder ends.`,
        );
        expect(waiter.printed.stdout,).toBe('',);
        holder.child.stdin.end();
        expect(await holder.ended,).toBe(0,);
        expect(await waiter.ended,).toBe(0,);
        expect(waiter.printed.stdout,).toBe('ran\n',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'passes a termination signal on to the program, ends with the signal\'s status and frees the slot',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'gate-slot-started-', },);
        const programs = await programsIn(folder.path,);
        /**
         Options both gates are given.
         */
        const options = ['--slot-count', '1', '--lock-dir', join(folder.path, 'slots',),] as const;
        const gate = startGate({
          folder: folder.path,
          programs,
          args: [...options, '--', process.execPath, '-e', HOLDING_PROGRAM,],
        },);
        await printedBy({ gate, stream: 'stdout', wanted: '\n', },);
        /**
         Process number the gated program said it has.
         */
        const programPid = Number(gate.printed.stdout.trim().split(' ',)[1],);
        gate.child.kill('SIGTERM',);
        expect(await gate.ended,).toBe(SIGNAL_STATUS_BASE + constants.signals.SIGTERM,);
        // Signal 0 asks only whether the process is there; the gate ends only after it is not.
        expect(function askAfterTheProgram() {
          process.kill(programPid, 0,);
        },).toThrow('ESRCH',);
        const next = startGate({
          folder: folder.path,
          programs,
          args: [...options, '--', process.execPath, '-e', RAN_PROGRAM,],
        },);
        next.child.stdin.end();
        expect(await next.ended,).toBe(0,);
        expect(next.printed.stdout,).toBe('ran\n',);
        expect(next.printed.stderr,).toBe('',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'keeps its slots under the home folder when no option or variable names one',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'gate-slot-started-', },);
        const programs = await programsIn(folder.path,);
        const gate = startGate({
          folder: folder.path,
          programs,
          args: [process.execPath, '-e', RAN_PROGRAM,],
        },);
        gate.child.stdin.end();
        expect(await gate.ended,).toBe(0,);
        expect(gate.printed.stdout,).toBe('ran\n',);
        await access(join(folder.path, ...scratchSegments, lockDirectorySegment,),);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'refuses a call without a program, printing its usage and making no slot folder',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'gate-slot-started-', },);
        const programs = await programsIn(folder.path,);
        /**
         Slot folder the refused call must not make.
         */
        const slots = join(folder.path, 'slots',);
        const gate = startGate({
          folder: folder.path,
          programs,
          args: ['--lock-dir', slots,],
        },);
        gate.child.stdin.end();
        expect(await gate.ended,).toBe(1,);
        expect(gate.printed.stderr,).toContain('CargoMutantsToolingError: A command is required.',);
        expect(gate.printed.stderr,).toContain('Usage: gate-slot.ts ',);
        await expect(access(slots,),).rejects.toThrow('ENOENT',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
