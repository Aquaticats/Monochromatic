/**
 Tests that resolve and run a command in each real shell on this machine.

 @module
 */

import { mkdtemp, rm, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  constants,
  DEFAULT_SETTINGS,
  executableExists,
  executablesOnPath,
  registerBashPoke,
  resolveShell,
  startJob,
  type BashPokeSettings,
} from '../dist/final/node/index.mjs';

import {
  createFakeContext,
  createFakePi,
  type EventHandler,
} from './test-fixtures.ts';

//region Fixtures

/**
 Milliseconds a waiting command sleeps, so poking can be observed before it exits.
 */
const WAIT_MILLISECONDS = 200;

/**
 Milliseconds between polls while waiting for a poke.
 */
const POLL_INTERVAL_MS = 20;

/**
 Milliseconds a poke is given to arrive before a case fails.

 It only ends a case whose poke never comes, and a case goes on at the poll after its poke.
 PowerShell took more than five seconds to start on a loaded computer on 2026-12-27,
 which was the bound then.
 */
const POKE_DEADLINE_MS = 60_000;

/**
 One real shell and the commands that identify it and wait in its syntax.
 */
type RealShellCase = {
  /**
   Shell name looked up on `PATH`.
   */
  readonly executableName: string;

  /**
   Command that prints the shell's own version marker.
   */
  readonly identifyCommand: string;

  /**
   Output prefix that only that shell's command prints.
   */
  readonly expectedPrefix: string;

  /**
   Command that waits before printing, so poking can be observed.
   */
  readonly waitingCommand: string;

  /**
   Whether the shell takes PowerShell's command flags.
   */
  readonly isPowerShell: boolean;
};

/**
 Disposable home and child environment isolating a shell from the person's files.
 */
type DisposableShellHome = {
  /**
   Absolute directory used as the shell's home and working directory.
   */
  readonly path: string;

  /**
   Environment handed to child shells, with every shell home redirected there.
   */
  readonly env: NodeJS.ProcessEnv;

  /**
   Removes the directory when the case ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable home and child environment for one case.
 
 @returns disposable home and environment
 
 @example
 ```ts
 await using home = await createDisposableShellHome();
 ```
 */
async function createDisposableShellHome(): Promise<DisposableShellHome> {
  /**
   Absolute directory unique to this case.
   */
  const path = await mkdtemp(join(scratchRoot(), 'bash-poke-real-shell-', ), );
  return {
    path,
    env: {
      ...process.env,
      HOME: path,
      ZDOTDIR: path,
      XDG_CONFIG_HOME: join(path, 'config', ),
      XDG_DATA_HOME: join(path, 'data', ),
      XDG_CACHE_HOME: join(path, 'cache', ),
      XDG_STATE_HOME: join(path, 'state', ),
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(path, { recursive: true, force: true, }, );
    },
  };
}

/**
 Finds one executable on this process's `PATH`.
 
 @param name - executable name to find
 
 @returns absolute path of the first executable match
 
 @throws when the executable is absent from `PATH`
 
 @example
 ```ts
 await shellPathNamed('zsh');
 ```
 */
async function shellPathNamed(name: string, ): Promise<string> {
  /**
   Executable candidates on `PATH`, in path order.
   */
  const found = await executablesOnPath({
    name,
    pathValue: process.env.PATH ?? '',
    exists: executableExists,
  }, );
  /**
   First executable candidate, absent when none exists.
   */
  const [path] = found;
  if (path === undefined)
    throw new Error(`expected ${name} on PATH`);
  return path;
}

/**
 Polls until a condition holds or the deadline passes.
 
 @param condition - predicate checked each poll
 
 @returns whether the condition held before the deadline
 
 @example
 ```ts
 await pollUntil(function sent() { return messages.length > 0; },);
 ```
 */
async function pollUntil(condition: () => boolean, ): Promise<boolean> {
  /**
   Deadline after which waiting is pointless.
   */
  const deadline = Date.now() + POKE_DEADLINE_MS;
  while (Date.now() < deadline) {
    if (condition())
      return true;
    // oxlint-disable-next-line no-await-in-loop -- polling a condition is inherently sequential: the next check must see whatever the previous interval produced.
    await wait(POLL_INTERVAL_MS, );
  }
  return condition();
}

/**
 Retrieves the sole user_bash handler from a fake Pi API.
 
 @param handlers - registrations recorded by the fake API
 
 @returns the registered handler
 
 @throws when the handler is absent or duplicated
 
 @example
 ```ts
 onlyUserBashHandler(fake.handlers);
 ```
 */
function onlyUserBashHandler(
  handlers: ReadonlyMap<string, readonly EventHandler[]>,
): EventHandler {
  /**
   Registered user_bash handlers.
   */
  const registered = handlers.get('user_bash', );
  if ((registered === undefined) || (registered.length !== 1))
    throw new Error('expected one user_bash handler');
  /**
   Sole registered handler.
   */
  const [handler] = registered;
  if (handler === undefined)
    throw new Error('expected one user_bash handler');
  return handler;
}

/**
 Seconds a waiting command sleeps in shells that take fractional seconds.
 */
const WAIT_SECONDS = WAIT_MILLISECONDS / 1_000;

/**
 The four real shells each case runs.
 */
const REAL_SHELL_CASES: readonly RealShellCase[] = [
  {
    executableName: 'bash',
    identifyCommand: String.raw`printf 'shell=bash:%s\n' "$BASH_VERSION"`,
    expectedPrefix: 'shell=bash:',
    waitingCommand: `sleep ${String(WAIT_SECONDS)}; printf waited`,
    isPowerShell: false,
  },
  {
    executableName: 'zsh',
    identifyCommand: 'print -r -- "shell=zsh:$ZSH_VERSION"',
    expectedPrefix: 'shell=zsh:',
    waitingCommand: `sleep ${String(WAIT_SECONDS)}; print -r -- waited`,
    isPowerShell: false,
  },
  {
    executableName: 'fish',
    identifyCommand: String.raw`printf 'shell=fish:%s\n' $FISH_VERSION`,
    expectedPrefix: 'shell=fish:',
    waitingCommand: `sleep ${String(WAIT_SECONDS)}; echo waited`,
    isPowerShell: false,
  },
  {
    executableName: 'pwsh',
    identifyCommand: 'Write-Output "shell=pwsh:$($PSVersionTable.PSVersion)"',
    expectedPrefix: 'shell=pwsh:',
    waitingCommand: `Start-Sleep -Milliseconds ${String(WAIT_MILLISECONDS)}; Write-Output waited`,
    isPowerShell: true,
  },
];

/**
 Settings with small budgets so cases stay fast.
 */
const settings: BashPokeSettings = {
  ...DEFAULT_SETTINGS,
  killGraceMs: 100,
  progressRefreshMs: 10,
};

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: REAL_SHELL_CASES.map(function caseOfShell(shellCase: RealShellCase, ) {
    return describe({
      name: shellCase.executableName,
      children: [
        it({
          name: 'runs a command through the person shell with its own syntax',
          fn: async () => {
            await using home = await createDisposableShellHome();
            /**
             Absolute path of the real shell on this machine.
             */
            const shellPath = await shellPathNamed(shellCase.executableName, );
            /**
             Shell Pi's user_bash handler resolves for the person shell.
             */
            const shell = await resolveShell({
              pathValue: process.env.PATH ?? '',
              userShellPath: shellPath,
            }, );
            expect(shell.command, ).toBe(shellPath);
            if (shellCase.isPowerShell) {
              expect(shell.args.at(-1, ), ).toBe('-Command');
              expect(shell.args, ).toContain('-NoProfile');
            }
            else {
              expect(shell.args, ).toEqual([constants.SHELL_COMMAND_FLAG, ]);
            }
            /**
             Background job running the shell-specific command.
             */
            const job = await startJob({
              command: shellCase.identifyCommand,
              cwd: home.path,
              shell,
              headChars: 500,
              tailChars: 500,
              killGraceMs: settings.killGraceMs,
              tmp: home.path,
              env: home.env,
            }, );
            /**
             How the shell-specific command ended.
             */
            const outcome = await job.finished;
            expect(outcome.exitCode, ).toBe(0);
            expect(job.recorder.snapshot().text, ).toContain(shellCase.expectedPrefix);
          },
        }, ),
        it({
          name: 'returns at once for a waiting command and pokes when it finishes',
          fn: async () => {
            await using home = await createDisposableShellHome();
            /**
             Absolute path of the real shell on this machine.
             */
            const shellPath = await shellPathNamed(shellCase.executableName, );
            /**
             Shell invocation used by the registered extension.
             */
            const shell = await resolveShell({
              pathValue: process.env.PATH ?? '',
              userShellPath: shellPath,
            }, );
            /**
             Fake Pi API collecting the poke produced after the wait.
             */
            const fake = createFakePi();
            /**
             Fake context binding the session for this job.
             */
            const context = createFakeContext({ mode: 'tui', hasUI: true, }, );
            registerBashPoke({
              pi: fake.api,
              settings,
              resolveShell(): Promise<typeof shell> {
                return Promise.resolve(shell, );
              },
              tmp: home.path,
              env: home.env,
            }, );
            /**
             Result Pi records while the command still waits.
             */
            const taken = await onlyUserBashHandler(fake.handlers, )({
              type: 'user_bash',
              command: shellCase.waitingCommand,
              excludeFromContext: false,
              cwd: home.path,
            }, context.ctx, ) as { result?: { output?: string; }; };
            expect(taken.result?.output, ).toBe(constants.PENDING_NOTE);
            expect(await pollUntil(function pokeArrived(): boolean {
              return fake.sentMessages.length > 0;
            }, ), ).toBe(true, );
            /**
             Sole poke produced by the finished waiting command.
             */
            const [sent] = fake.sentMessages;
            if (sent === undefined)
              throw new Error('expected one poke');
            /**
             Poke text carrying the command and its output.
             */
            const content = String(sent.message.content, );
            expect(content, ).toContain('[bash finished]');
            expect(content, ).toContain('(exit 0)');
            expect(content, ).toContain('waited');
          },
        }, ),
      ],
    }, );
  }, ),
}, );
