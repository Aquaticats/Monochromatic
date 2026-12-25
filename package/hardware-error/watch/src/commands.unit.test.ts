import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { mkdtempDisposable, } from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  commandPath,
  runCommand,
} from './commands.ts';
import { COMMAND_DRAIN_AFTER_DEADLINE_MS, } from './constants.ts';

/**
 The deadline of the command whose end is looked at late, short because the control holds its event loop past it.
 */
const LATE_LOOK_DEADLINE_MS = 200;

/**
 The deadline of the command that leaves something holding its output open.
 */
const HELD_OUTPUT_DEADLINE_MS = 500;

/**
 How much short a wait can read: timers count whole milliseconds of the event loop's own clock.
 */
const TIMER_GRANULARITY_MS = 2;

/**
 How long what the command started would keep the output open, far longer than the deadline and its drain.
 */
const OUTPUT_HOLDER_SECONDS = 30;

/**
 Longest a control waits for its child program, beyond which the child is killed.
 */
const CHILD_EXIT_DEADLINE_MS = 20_000;

/**
 Child program that starts a command, holds its event loop until the command has ended and its deadline has passed,
 and prints what `runCommand` answered. The command writes its process number before it answers, and the hold lasts
 until the kernel shows that process as ended and not yet collected.

 Arguments: the commands module, the file the command writes its process number to, and the deadline.
 */
const LATE_LOOK_CHILD_SOURCE = [
  "const { readFileSync } = await import('node:fs');",
  'const [, moduleUrl, numberFile, deadline] = process.argv;',
  'const { runCommand } = await import(moduleUrl);',
  'await new Promise(function fromTheCheckPhase(resolve) { setImmediate(resolve); });',
  'const answer = runCommand({',
  `  words: ['/bin/sh', '-c', 'echo $$ > "$0.part"; mv "$0.part" "$0"; echo answered', numberFile],`,
  '  signal: new AbortController().signal,',
  '  deadlineMs: Number(deadline),',
  '});',
  '// The deadline is armed by now, so twice the deadline from here is past it.',
  'const armed = performance.now();',
  'function ended() {',
  '  try {',
  "    const number = readFileSync(numberFile, 'utf8').trim();",
  "    return readFileSync('/proc/' + number + '/stat', 'utf8').split(') ')[1].startsWith('Z');",
  '  }',
  '  catch (error) {',
  "    if (error.code === 'ENOENT') return false;",
  '    throw error;',
  '  }',
  '}',
  'const pause = new Int32Array(new SharedArrayBuffer(4));',
  'while (!ended() || (performance.now() - armed <= 2 * Number(deadline))) Atomics.wait(pause, 0, 0, 5);',
  'process.stdout.write(JSON.stringify(await answer));',
].join('\n',);

await describe({
  name: commandPath.name,
  children: [
    it({
      name: 'finds a command on the search path it is given, and answers absence for a name no folder holds',
      fn: async function finds() {
        expect(await commandPath({ name: 'true', searchPath: '/usr/bin:/bin', },),).toEqual({
          found: true,
          value: '/usr/bin/true',
        },);
        expect(await commandPath({ name: 'no-such-command-here', searchPath: '/usr/bin:/bin', },),).toEqual({
          found: false,
        },);
      },
    },),
  ],
},);

await describe({
  name: runCommand.name,
  children: [
    it({
      name: 'runs the words as one command with no shell between them, and hands back its output',
      fn: async function runs() {
        const result = await runCommand({
          words: ['/bin/echo', 'one word', ''],
          signal: new AbortController().signal,
        },);
        expect(result.ok,).toBe(true,);
        expect(result.text.trim(),).toBe('one word',);
      },
    },),
    it({
      name: 'keeps the output of a command that fails, because a failing tool still says why',
      fn: async function keeps() {
        const result = await runCommand({
          words: ['/bin/sh', '-c', 'echo broken >&2; exit 3'],
          signal: new AbortController().signal,
        },);
        expect(result.ok,).toBe(false,);
        expect(result.text,).toContain('broken',);
      },
    },),
    it({
      name: 'keeps the answer of a command that had ended when its deadline was reached only later',
      timeout: CHILD_EXIT_DEADLINE_MS,
      fn: async function looksLate() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'command-late-look-',),);
        /**
         The child that holds its own event loop, so no other test's loop is held.
         */
        const child = spawn(
          process.execPath,
          [
            '--input-type=module-typescript',
            '--eval',
            LATE_LOOK_CHILD_SOURCE,
            new URL(
              'commands.ts',
              import.meta.url,
            ).href,
            join(folder.path, 'command.number',),
            String(LATE_LOOK_DEADLINE_MS,),
          ],
          {
            stdio: [
              'ignore',
              'pipe',
              'inherit',
            ],
            timeout: CHILD_EXIT_DEADLINE_MS,
          },
        );
        const [printed, exit,] = await Promise.all([
          text(child.stdout,),
          once(child, 'exit',),
        ],);
        expect(exit[0],).toBe(0,);
        expect(JSON.parse(printed,),).toEqual({
          ok: true,
          text: 'answered\n',
        },);
      },
    },),
    it({
      name: 'ends at its deadline although something the command started still holds its output open',
      timeout: CHILD_EXIT_DEADLINE_MS,
      fn: async function heldOutput() {
        /**
         When the command was started, to time the wait it is given.
         */
        const from = performance.now();
        const result = await runCommand({
          words: ['/bin/sh', '-c', `sleep ${String(OUTPUT_HOLDER_SECONDS,)} & echo "$!"; wait`,],
          signal: new AbortController().signal,
          deadlineMs: HELD_OUTPUT_DEADLINE_MS,
        },);
        expect(result.ok,).toBe(false,);
        expect(result.ok ? '' : result.why,).toContain('did not answer within',);
        // The output never closes, so the whole drain is waited out after the deadline.
        expect(performance.now() - from,)
          .toBeGreaterThanOrEqual((HELD_OUTPUT_DEADLINE_MS + COMMAND_DRAIN_AFTER_DEADLINE_MS) - TIMER_GRANULARITY_MS,);
        // Still alive, so the answer did not wait for it; this also ends it.
        expect(process.kill(Number(result.text.trim(),), 'SIGKILL',),).toBe(true,);
      },
    },),
  ],
},);
