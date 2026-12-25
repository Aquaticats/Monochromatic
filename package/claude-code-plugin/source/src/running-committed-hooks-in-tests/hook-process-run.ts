/**
 One hook process, from the event on its standard input to what it answered.

 The command runs under `sh -c`,
 as Claude Code runs a command hook that names no `args`
 (https://code.claude.com/docs/en/hooks#exec-form-and-shell-form),
 in a session of its own, so it holds no controlling terminal unless a test asks for a throwaway one.

 @module
 */

import type { HookInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import type { ReadonlyDeep, } from 'type-fest';
import { commandTheManifestRuns, } from './command-the-manifest-runs.ts';
import type { HookFixture, } from './hook-fixture-with-its-own-home.ts';

/**
 Module logger, for what a run tolerates.
 */
const loggerForHookRuns = tagged({ tag: 'committed-hook-for-tests', },);

/**
 Longest one hook process may run before its process group is killed, so a bundle that hangs fails its test.

 Above the 45,000 ms a hook entry bounds itself to (`DEFAULT_HOOK_DEADLINE_MS` in `handler-runtime.ts`),
 so a hook that answers at its own bound is still heard.
 */
const HANG_BOUND_MS = 60_000;

/**
 What one hook process did.
 */
export type HookRun = {
  /**
   Exit status, or -1 when a signal ended the process.
   */
  readonly exitCode: number;

  /**
   Everything on standard output, which is where Claude Code reads the answer.
   */
  readonly answerText: string;

  /**
   Everything on standard error.
   */
  readonly errorText: string;

  /**
   Everything written to the throwaway controlling terminal; empty when the run had none.
   */
  readonly terminalText: string;

  /**
   Milliseconds from the start of the process to the end of its output.
   */
  readonly elapsedMs: number;
};

/**
 What a started process left behind.
 */
type ProcessOutcome = {
  readonly exitCode: number;
  readonly standardOutput: string;
  readonly standardError: string;
};

/**
 Arms the kill of a process group at {@link HANG_BOUND_MS}, and disarms it when the scope ends.

 @param group - negative id of a process group this module started

 @returns the disposable bound

 @example
 ```ts
 using bound = killGroupAtBound(-child.pid);
 ```
 */
function killGroupAtBound(group: number,): Disposable {
  /**
   Kills the group at the bound.
   */
  const timer = setTimeout(
    function killHungHook(): void {
      process.kill(
        group,
        'SIGKILL',
      );
    },
    HANG_BOUND_MS,
  );
  return {
    [Symbol.dispose]: function disarm(): void {
      clearTimeout(timer,);
    },
  };
}

/**
 Waits for a started process and its output.

 @param child - process started in a group of its own with its two output streams piped

 @returns its exit status and the two streams it wrote

 @throws Error when the process did not start with its output piped

 @example
 ```ts
 await outcomeOf(spawn('sh', ['-c', 'true',], { detached: true, },),);
 ```
 */
async function outcomeOf(child: ReadonlyDeep<ReturnType<typeof spawn>>,): Promise<ProcessOutcome> {
  if ((child.stdout === null)
    || (child.stderr === null)
    || (child.pid === undefined))
    throw new Error('the hook process did not start with its output piped',);
  /**
   Ends the group of a process that hangs, until this function is left.
   */
  using bound = killGroupAtBound(-child.pid,);
  /**
   The close of the process and the whole of both streams.
   */
  const [closed, standardOutput, standardError] = await Promise.all([
    once(
      child,
      'close',
    ),
    text(child.stdout,),
    text(child.stderr,),
  ],);
  /**
   What `close` carried: the exit status, or `null` with a signal's name.
   */
  const closeArguments: readonly unknown[] = closed;
  /**
   Exit status, absent when a signal ended the process.
   */
  const [code,] = closeArguments;
  return {
    exitCode: ((typeof code) === 'number') ? code : -1,
    standardOutput,
    standardError,
  };
}

/**
 What a run is told.
 */
type HookCommandRequest = {
  readonly fixture: ReadonlyDeep<HookFixture>;
  readonly command: string;
  readonly event: ReadonlyDeep<HookInput>;
  readonly extraEnvironment?: Readonly<Record<string, string>>;
};

/**
 Runs a command with the event on its standard input, in a session with no controlling terminal.

 @param fixture - folders and environment of the test

 @param command - command text for `sh -c`

 @param event - hook input put on standard input

 @param extraEnvironment - variables a test adds, which win over the fixture's

 @returns what the process answered, wrote and took

 @example
 ```ts
 await runHookCommand({ fixture, command: 'cat', event, });
 ```
 */
export async function runHookCommand(
  {
    fixture,
    command,
    event,
    extraEnvironment = {},
  }: HookCommandRequest,
): Promise<HookRun> {
  /**
   When the process started.
   */
  const startedAt = performance.now();
  /**
   The hook, leading a session of its own.
   */
  const child = spawn(
    'sh',
    [
      '-c',
      command,
    ],
    {
      cwd: fixture.workFolder,
      env: {
        ...fixture.environment,
        ...extraEnvironment,
      },
      detached: true,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard input of the hook.
   */
  const { stdin, } = child;
  // A hook may end without reading its event, which breaks the pipe while the event is still being written.
  stdin.on(
    'error',
    function reportClosedInput(error,): void {
      loggerForHookRuns.debug(`the hook closed its input early: ${String(error,)}`,);
    },
  );
  stdin.end(JSON.stringify(event,),);
  /**
   Its exit and streams.
   */
  const outcome = await outcomeOf(child,);
  return {
    exitCode: outcome.exitCode,
    answerText: outcome.standardOutput,
    errorText: outcome.standardError,
    terminalText: '',
    elapsedMs: performance.now() - startedAt,
  };
}

/**
 Runs a command on a pseudo-terminal of its own, made by util-linux `script`:
 a hook that writes to `/dev/tty` writes there, and never to a terminal of whoever runs the test.
 The command's standard streams stay apart from that terminal, redirected to files.

 @param fixture - folders and environment of the test

 @param command - command text for `sh -c`

 @param event - hook input put on standard input

 @param extraEnvironment - variables a test adds, which win over the fixture's

 @returns what the process answered, wrote to each place and took

 @example
 ```ts
 await runHookCommandOnTerminal({ fixture, command: 'printf hi > /dev/tty', event, });
 ```
 */
export async function runHookCommandOnTerminal(
  {
    fixture,
    command,
    event,
    extraEnvironment = {},
  }: HookCommandRequest,
): Promise<HookRun> {
  /**
   File the event is read from.
   */
  const eventFile = join(
    fixture.workFolder,
    '.hook-event.json',
  );
  /**
   File the answer is written to.
   */
  const answerFile = join(
    fixture.workFolder,
    '.hook-answer',
  );
  /**
   File standard error is written to.
   */
  const errorFile = join(
    fixture.workFolder,
    '.hook-error',
  );
  await writeFile(
    eventFile,
    JSON.stringify(event,),
  );
  /**
   When the process started.
   */
  const startedAt = performance.now();
  /**
   `script` leading a session of its own.
   The file paths reach its shell as variables, so none is spliced into the command text.
   */
  const child = spawn(
    'script',
    [
      '--quiet',
      '--return',
      '--command',
      `{ ${command}; } < "$HOOK_EVENT_FILE" > "$HOOK_ANSWER_FILE" 2> "$HOOK_ERROR_FILE"`,
      '/dev/null',
    ],
    {
      cwd: fixture.workFolder,
      env: {
        ...fixture.environment,
        ...extraEnvironment,
        HOOK_EVENT_FILE: eventFile,
        HOOK_ANSWER_FILE: answerFile,
        HOOK_ERROR_FILE: errorFile,
      },
      detached: true,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Its exit and what reached the pseudo-terminal.
   */
  const outcome = await outcomeOf(child,);
  /**
   When its output ended.
   */
  const elapsedMs = performance.now() - startedAt;
  return {
    exitCode: outcome.exitCode,
    answerText: await readFile(
      answerFile,
      'utf8',
    ),
    errorText: await readFile(
      errorFile,
      'utf8',
    ),
    terminalText: outcome.standardOutput,
    elapsedMs,
  };
}

/**
 The variables a test gives a plugin's hook beside the fixture's own, as Claude Code gives a plugin hook its folders.

 @param fixture - folders and environment of the test

 @param pluginRoot - folder of the plugin

 @param extraEnvironment - variables a test adds

 @returns the variables

 @example
 ```ts
 const env = { ...fixture.environment, ...pluginHookEnvironment({ fixture, pluginRoot, }), };
 ```
 */
export function pluginHookEnvironment(
  {
    fixture,
    pluginRoot,
    extraEnvironment = {},
  }: {
    readonly fixture: ReadonlyDeep<HookFixture>;
    readonly pluginRoot: string;
    readonly extraEnvironment?: Readonly<Record<string, string>>;
  },
): Readonly<Record<string, string>> {
  return {
    CLAUDE_PLUGIN_ROOT: pluginRoot,
    CLAUDE_PLUGIN_DATA: join(
      fixture.home,
      '.claude',
      'plugins',
      'data',
    ),
    CLAUDE_PROJECT_DIR: fixture.workFolder,
    ...extraEnvironment,
  };
}

/**
 Runs the command a plugin's manifest names for an event, with the variables Claude Code gives a plugin hook.

 @param fixture - folders and environment of the test

 @param pluginRoot - folder of the plugin

 @param event - hook input

 @param extraEnvironment - variables a test adds

 @param onTerminal - whether the process gets a throwaway controlling terminal

 @returns what the hook answered, wrote and took

 @throws ManifestCommandCountError when the manifest runs no command or several for this event

 @example
 ```ts
 const run = await runAsTheManifestDoes({ fixture, pluginRoot, event, });
 ```
 */
export async function runAsTheManifestDoes(
  {
    fixture,
    pluginRoot,
    event,
    extraEnvironment = {},
    onTerminal = false,
  }: {
    readonly fixture: ReadonlyDeep<HookFixture>;
    readonly pluginRoot: string;
    readonly event: ReadonlyDeep<HookInput>;
    readonly extraEnvironment?: Readonly<Record<string, string>>;
    readonly onTerminal?: boolean;
  },
): Promise<HookRun> {
  /**
   How the process is started.
   */
  const start = onTerminal ? runHookCommandOnTerminal : runHookCommand;
  return await start({
    fixture,
    command: await commandTheManifestRuns({
      pluginRoot,
      event,
    },),
    event,
    extraEnvironment: pluginHookEnvironment({
      fixture,
      pluginRoot,
      extraEnvironment,
    },),
  },);
}
