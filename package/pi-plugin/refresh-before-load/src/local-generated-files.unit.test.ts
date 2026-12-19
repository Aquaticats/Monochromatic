/**
 Tests for bringing a checkout's local generated files up to date at a session start.

 The write itself belongs to `file-enforcer`; what is tested here is what the hook decides before and after it:
 which folder counts as a checkout holding the config, which worktree a confined session writes in, the words that
 keep committed outputs out, and the one line a person sees when the program, the config or the write fails.

 @module
 */

import {
  access,
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  errorEventIn,
  factoryOf,
  FILE_ENFORCER_CONFIG_FILE_NAME,
  LOCAL_GENERATED_FILES_TIMEOUT_MS,
  refreshTheLocalGeneratedFiles,
  runFileEnforcer,
  warningLineOf,
  type LocalGeneratedFilesRun,
  type PiEventHandler,
  type PiExtensionApi,
  type PiExtensionContext,
  type RunFileEnforcer,
} from './index.ts';

//region Fixtures

/**
 Temporary workspace handle that removes itself at the end of an `await using` scope.
 */
type TempWorkspace = {
  readonly path: string;
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates an isolated temporary workspace for one test.

 @returns disposable temporary workspace handle
 */
async function makeWorkspace(): Promise<TempWorkspace> {
  /**
   Absolute path of the fixture root.
   */
  const path = await mkdtemp(join(scratchRoot(), 'session-start-local-generated-files-',),);

  return {
    path,
    [Symbol.asyncDispose]: async function cleanup() {
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 A checkout fixture: a folder holding a Git marker and, when asked, the file-enforcer config.

 @param root - the folder that becomes the checkout root

 @param options - whether the Git marker is a file (a linked worktree) or a folder, and whether the config exists

 @example
 ```ts
 await makeCheckout({ root, config: true });
 ```
 */
async function makeCheckout({
  root,
  config = true,
  gitIsFile = false,
}: {
  readonly root: string;
  readonly config?: boolean;
  readonly gitIsFile?: boolean;
}): Promise<void> {
  await mkdir(root, { recursive: true, },);
  await (gitIsFile
    ? writeFile(join(root, '.git',), 'gitdir: /somewhere/else\n',)
    : mkdir(join(root, '.git',), { recursive: true, },));
  if (config) {
    await writeFile(
      join(root, FILE_ENFORCER_CONFIG_FILE_NAME,),
      '{"rules": []}\n',
    );
  }
}

/**
 A JSON diagnostic line built the way `file-enforcer`'s `Event::to_json` builds one
 (`package/file-enforcer/core-rust/src/event.rs:135-158`): `schemaVersion`, `sequence`, `type`, `code`, `message`.

 @param options - the event's type, code and message

 @returns one JSON line without its trailing newline

 @example
 ```ts
 const line = eventLine({ type: 'error', code: 'config-unreadable', message: 'cannot read the config file' });
 ```
 */
function eventLine({
  type,
  code,
  message,
}: {
  readonly type: string;
  readonly code: string;
  readonly message: string;
}): string {
  return JSON.stringify({
    schemaVersion: 1,
    sequence: 0,
    type,
    code,
    message,
  },);
}

/**
 A runner that records every call and answers the value a test gives.

 @param calls - where each call's input goes

 @param answer - what the runner answers

 @returns the runner
 */
function recordingRunner({
  calls,
  answer,
}: {
  readonly calls: {
    readonly command: string;
    readonly words: readonly string[];
    readonly folder: string;
  }[];
  readonly answer: LocalGeneratedFilesRun;
},): RunFileEnforcer {
  return async function record(input,) {
    calls.push({
      command: input.command,
      words: [...input.words,],
      folder: input.folder,
    },);
    return answer;
  };
}

/**
 Writes a small checkout a real `file-enforcer write --outputs local` can work in: one local output a `.gitignore`
 pattern ignores and one committed output, both rendered from the same source.

 @param root - the fixture checkout's root

 @param localText - what the local generated file holds before the hook runs

 @param committedText - what the committed output holds before the hook runs

 @example
 ```ts
 await writeGeneratedFilesFixture({ root, localText: 'OLD\n', committedText: 'COMMITTED\n' });
 ```
 */
async function writeGeneratedFilesFixture({
  root,
  localText,
  committedText,
  gitIsFile = false,
}: {
  readonly root: string;
  readonly localText: string;
  readonly committedText: string;
  readonly gitIsFile?: boolean;
}): Promise<void> {
  await makeCheckout({
    root,
    gitIsFile,
  },);
  await mkdir(join(root, 'skills',), { recursive: true, },);
  await writeFile(join(root, 'skills', 'skill.md',), 'TODAY\n',);
  await writeFile(join(root, '.gitignore',), 'generated/\n',);
  await writeFile(
    join(root, FILE_ENFORCER_CONFIG_FILE_NAME,),
    JSON.stringify({
      rules: [
        { kind: 'concat', id: 'local-skill', output: 'generated/local-skill.md', parts: [{ file: 'skills/skill.md', },], },
        { kind: 'concat', id: 'committed-output', output: 'committed.txt', parts: [{ file: 'skills/skill.md', },], },
      ],
    },),
  );
  await mkdir(join(root, 'generated',), { recursive: true, },);
  await writeFile(join(root, 'generated', 'local-skill.md',), localText,);
  await writeFile(join(root, 'committed.txt',), committedText,);
}

/**
 Tells whether a path exists.

 @param path - absolute path to check

 @returns true when `access` succeeds
 */
async function pathPresent(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (_error: unknown) {
    return false;
  }
}

/**
 A stand-in Pi extension API that records the events it is given and sends nothing to a session.
 */
type StandInPi = {
  readonly api: PiExtensionApi;
  readonly handlers: readonly { readonly event: string; readonly handler: PiEventHandler }[];
};

/**
 Builds a stand-in Pi API that records its handlers.

 @returns the API and the registered handlers

 @example
 ```ts
 const pi = standInPiForLocalFiles();
 ```
 */
function standInPiForLocalFiles(): StandInPi {
  /**
   Every registered handler, in order.
   */
  const handlers: { event: string; handler: PiEventHandler }[] = [];
  return {
    handlers,
    api: {
      on(event, handler,) {
        handlers.push({ event, handler, },);
      },
      registerCommand() {},
      sendUserMessage() {},
    },
  };
}

/**
 A line a stand-in session was told.

 @param shown - where the lines go

 @param cwd - the folder the session opened in

 @returns the context Pi hands a handler

 @example
 ```ts
 const context = standInContextForLocalFiles({ shown, cwd: folder });
 ```
 */
function standInContextForLocalFiles({
  shown,
  cwd,
}: {
  readonly shown: { readonly message: string; readonly kind: 'info' | 'warning' }[];
  readonly cwd?: string;
},): PiExtensionContext {
  return {
    ...(cwd === undefined ? {} : { cwd, }),
    isIdle() {
      return true;
    },
    ui: {
      notify(message: string, kind: 'info' | 'warning',) {
        shown.push({ message, kind, },);
      },
    },
  };
}

/**
 The message Pi's extension runner throws when a captured context is used after the runtime was invalidated.

 Copied from `@earendil-works/pi-coding-agent` 1.10.0 `dist/core/extensions/runner.js:489` (and `agent-session.js:1098`).
 */
const STALE_CONTEXT_MESSAGE = 'This extension ctx is stale after session replacement or reload.'
  + ' Do not use a captured pi or command ctx after ctx.newSession(), ctx.fork(), ctx.switchSession(), or ctx.reload().'
  + ' For newSession, fork, and switchSession, move post-replacement work into withSession and use the ctx passed to withSession.'
  + ' For reload, do not use the old ctx after await ctx.reload().';

/**
 A stand-in session context that throws Pi's stale-context error once the session that owns it is gone.

 @param shown - where the lines go while the context is live

 @param cwd - the folder the session opened in

 @param mode - the Pi mode the context belongs to, `--print` or RPC

 @returns the context and the way to retire it
 */
function standInContextThatAgesForLocalFiles({
  shown,
  cwd,
  mode,
}: {
  readonly shown: { readonly message: string; readonly kind: 'info' | 'warning' }[];
  readonly cwd: string;
  readonly mode: 'print' | 'rpc';
},): {
  readonly context: PiExtensionContext;
  readonly retire: () => void;
} {
  /**
   Whether Pi has invalidated this context.
   */
  let stale = false;
  /**
   Throws as Pi's `assertActive()` does once this runtime is stale.
   */
  function assertLive(): void {
    if (stale)
      throw new Error(STALE_CONTEXT_MESSAGE,);
  }
  return {
    context: {
      cwd,
      mode,
      get ui() {
        assertLive();
        return {
          notify(message: string, kind: 'info' | 'warning',) {
            assertLive();
            shown.push({ message, kind, },);
          },
        };
      },
      isIdle() {
        assertLive();
        return true;
      },
    },
    retire() {
      stale = true;
    },
  };
}

/**
 The handler the plugin registered for an event.

 @param pi - the stand-in API

 @param event - the event whose handler is wanted

 @returns the handler Pi calls
 */
function handlerOfForLocalFiles({
  pi,
  event,
}: {
  readonly pi: StandInPi;
  readonly event: string;
},): PiEventHandler {
  /**
   The handler registered for that event.
   */
  const found = pi.handlers.find(function isThatEvent(registered,) {
    return registered.event === event;
  },);
  if (found === undefined)
    throw new Error(`the extension registered no ${event} handler`,);
  return found.handler;
}

//endregion Fixtures

// Each fixture worktree gets its own per-worktree server, and this file is its own Node process; asking it to leave
// after one idle second keeps a test's server from standing for its default two minutes.
process.env.FILE_ENFORCER_IDLE_SECONDS = '1';

await describe({
  name: '',
  concurrency: 1,
  children: [
    //region Which folder is a checkout

    describe({
      name: refreshTheLocalGeneratedFiles.name,
      children: [
        it({
          name: 'answers silence and runs nothing in a folder that is no checkout of a repository',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             Every call the runner received, which must be none.
             */
            const calls: { command: string; words: readonly string[]; folder: string }[] = [];
            /**
             What the hook answers for a plain folder, which is silence.
             */
            const warning = await refreshTheLocalGeneratedFiles({
              start: workspace.path,
              run: recordingRunner({
                calls,
                answer: { ran: true, status: 0, stdout: '', stderr: '', },
              },),
            },);
            expect(warning,).toBe('',);
            expect(calls,).toEqual([],);
          },
        },),
        it({
          name: 'answers silence in a repository whose root holds no file-enforcer config',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout root a session opened in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await makeCheckout({
              root: checkout,
              config: false,
            },);
            /**
             A subfolder the session may start in.
             */
            const subfolder = join(checkout, 'package', 'some-package',);
            await mkdir(subfolder, { recursive: true, },);
            /**
             Every call the runner received, which must be none.
             */
            const calls: { command: string; words: readonly string[]; folder: string }[] = [];
            /**
             What the hook answers for a repository without the config, which is silence.
             */
            const warning = await refreshTheLocalGeneratedFiles({
              start: subfolder,
              run: recordingRunner({
                calls,
                answer: { ran: true, status: 0, stdout: '', stderr: '', },
              },),
            },);
            expect(warning,).toBe('',);
            expect(calls,).toEqual([],);
          },
        },),
        it({
          name: 'answers silence in a repository nested inside another checkout, and never climbs to the outer config',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The outer checkout, which holds a config the walk must never reach.
             */
            const outer = join(workspace.path, 'outer',);
            await makeCheckout({ root: outer, },);
            /**
             The nested repository, which has its own Git marker but no file-enforcer config.
             */
            const inner = join(outer, 'nested',);
            await makeCheckout({
              root: inner,
              config: false,
            },);
            /**
             A subfolder of the nested repository the session starts in.
             */
            const subfolder = join(inner, 'package', 'some-package',);
            await mkdir(subfolder, { recursive: true, },);
            /**
             Every call the runner received, which must be none.
             */
            const calls: { command: string; words: readonly string[]; folder: string }[] = [];
            /**
             What the hook answers when the nested repository holds no config.
             */
            const warning = await refreshTheLocalGeneratedFiles({
              start: subfolder,
              run: recordingRunner({
                calls,
                answer: { ran: true, status: 0, stdout: '', stderr: '', },
              },),
            },);
            expect(warning,).toBe('',);
            expect(calls,).toEqual([],);
          },
        },),
        it({
          name: 'runs write --outputs local once in the checkout root from a subfolder, and answers silence on success',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout root a session opened in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await makeCheckout({ root: checkout, },);
            /**
             A subfolder the session may start in, whose walk finds the checkout above.
             */
            const subfolder = join(checkout, 'package', 'some-package',);
            await mkdir(subfolder, { recursive: true, },);
            /**
             Every call the runner received.
             */
            const calls: { command: string; words: readonly string[]; folder: string }[] = [];
            /**
             What the hook answers for a clean write.
             */
            const warning = await refreshTheLocalGeneratedFiles({
              start: subfolder,
              run: recordingRunner({
                calls,
                answer: { ran: true, status: 0, stdout: '', stderr: '', },
              },),
            },);
            expect(warning,).toBe('',);
            expect(calls,).toEqual([{
              command: 'file-enforcer',
              words: ['write', '--outputs', 'local',],
              folder: checkout,
            },],);
          },
        },),
        it({
          name: 'writes in the linked worktree a confined session opened, and never in the main checkout above it',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The main checkout, holding its own Git directory and config.
             */
            const main = join(workspace.path, 'main',);
            await makeCheckout({ root: main, },);
            /**
             A linked worktree folder under the main checkout, whose Git marker is a file.
             */
            const worktree = join(main, '.claude', 'worktrees', 'a-session',);
            await makeCheckout({
              root: worktree,
              gitIsFile: true,
            },);
            /**
             A subfolder of the linked worktree the confined session opened.
             */
            const subfolder = join(worktree, 'package', 'some-package',);
            await mkdir(subfolder, { recursive: true, },);
            /**
             Every call the runner received.
             */
            const calls: { command: string; words: readonly string[]; folder: string }[] = [];
            /**
             What the hook answers for a clean write.
             */
            const warning = await refreshTheLocalGeneratedFiles({
              start: subfolder,
              run: recordingRunner({
                calls,
                answer: { ran: true, status: 0, stdout: '', stderr: '', },
              },),
            },);
            expect(warning,).toBe('',);
            expect(calls,).toHaveLength(1,);
            expect(calls[0]?.folder,).toBe(worktree,);
            expect(calls[0]?.folder,).not.toBe(main,);
          },
        },),
        it({
          name: 'names the path it could not examine and says the folder is still usable, without ending the session',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             A folder the test cannot search into, standing for a path whose Git marker cannot be examined.
             */
            const blocked = join(workspace.path, 'blocked',);
            await mkdir(blocked,);
            /**
             The session folder below the blocked folder.
             */
            const inside = join(blocked, 'session',);
            await mkdir(inside,);
            await chmod(blocked, 0o000,);
            await using restoreBlocked = {
              async [Symbol.asyncDispose]() {
                await chmod(blocked, 0o700,);
              },
            };
            /**
             Every call the runner received, which must be none.
             */
            const calls: { command: string; words: readonly string[]; folder: string }[] = [];
            /**
             What the hook answers when the path cannot be examined.
             */
            const warning = await refreshTheLocalGeneratedFiles({
              start: inside,
              run: recordingRunner({
                calls,
                answer: { ran: true, status: 0, stdout: '', stderr: '', },
              },),
            },);
            expect(warning,).toContain('could not be checked',);
            expect(warning,).not.toContain('\n',);
            expect(calls,).toEqual([],);
          },
        },),
      ],
    },),

    //region What a failed run says

    describe({
      name: warningLineOf.name,
      children: [
        it({
          name: 'says nothing for a clean write',
          fn: async () => {
            expect(warningLineOf({
              root: '/repo',
              run: { ran: true, status: 0, stdout: '', stderr: '', },
            },),).toBe('',);
          },
        },),
        it({
          name: 'says one line naming the checkout and the error event a failing write printed',
          fn: async () => {
            /**
             A real diagnostic captured from `file-enforcer write --outputs local` on a fixture whose config was invalid:
             `config-syntax`, `probe/file-enforcer.config.jsonc:1:2: expected double-quoted object key`.
             */
            const message = 'probe/file-enforcer.config.jsonc:1:2: expected double-quoted object key';
            /**
             The one line for the person.
             */
            const warning = warningLineOf({
              root: '/repo',
              run: {
                ran: true,
                status: 2,
                stdout: `${eventLine({
                  type: 'error',
                  code: 'config-syntax',
                  message,
                },)}\n`,
                stderr: '',
              },
            },);
            expect(warning,).toContain('/repo',);
            expect(warning,).toContain('status 2',);
            expect(warning,).toContain(message,);
            expect(warning,).toContain('config-syntax',);
            expect(warning,).not.toContain('\n',);
            expect(warning,).toContain('file-enforcer write --outputs local',);
          },
        },),
        it({
          name: 'says one line when a failing write printed no diagnostic, using its standard error',
          fn: async () => {
            /**
             The one line for the person.
             */
            const warning = warningLineOf({
              root: '/repo',
              run: {
                ran: true,
                status: 1,
                stdout: '',
                stderr: 'something broke on standard error\nand a second line\n',
              },
            },);
            expect(warning,).toContain('something broke on standard error',);
            expect(warning,).not.toContain('second line',);
            expect(warning,).not.toContain('\n',);
          },
        },),
        it({
          name: 'says one line when a failing write printed nothing at all',
          fn: async () => {
            /**
             The one line for the person.
             */
            const warning = warningLineOf({
              root: '/repo',
              run: {
                ran: true,
                status: 2,
                stdout: '\n',
                stderr: '',
              },
            },);
            expect(warning,).toContain('printed nothing',);
            expect(warning,).not.toContain('\n',);
          },
        },),
        it({
          name: 'says one line when the program was not found, and tells the person how to repair it',
          fn: async () => {
            /**
             The one line for the person.
             */
            const warning = warningLineOf({
              root: '/repo',
              run: { ran: false, problem: 'file-enforcer was not found on PATH', },
            },);
            expect(warning,).toContain('file-enforcer was not found on PATH',);
            expect(warning,).toContain('Install file-enforcer',);
            expect(warning,).not.toContain('\n',);
          },
        },),
        it({
          name: 'says one line when the program met its bound',
          fn: async () => {
            /**
             The one line for the person.
             */
            const warning = warningLineOf({
              root: '/repo',
              run: { ran: false, problem: `file-enforcer did not finish within ${String(LOCAL_GENERATED_FILES_TIMEOUT_MS,)} ms`, },
            },);
            expect(warning,).toContain(`did not finish within ${String(LOCAL_GENERATED_FILES_TIMEOUT_MS,)} ms`,);
            expect(warning,).not.toContain('\n',);
          },
        },),
      ],
    },),

    describe({
      name: errorEventIn.name,
      children: [
        it({
          name: 'reads the first error event and skips blank, non-JSON and non-error lines',
          fn: async () => {
            /**
             The error the parser must find.
             */
            const found = errorEventIn({
              stdout: [
                '',
                'not json',
                'null',
                '42',
                eventLine({ type: 'result', code: 'write-done', message: 'clean', },),
                eventLine({ type: 'error', code: 'input-missing', message: 'the input file missing.txt does not exist', },),
                eventLine({ type: 'error', code: 'later', message: 'must not be chosen', },),
              ].join('\n',),
            },);
            expect(found,).toEqual({
              kind: 'found',
              code: 'input-missing',
              message: 'the input file missing.txt does not exist',
            },);
          },
        },),
        it({
          name: 'answers no-error when no error event was printed',
          fn: async () => {
            expect(errorEventIn({ stdout: 'not json\n{"type":"result","code":"write-done","message":"ok"}\n', },),)
              .toEqual({ kind: 'no-error', },);
          },
        },),
        it({
          name: 'keeps an error event that names no message, using its own line as the message',
          fn: async () => {
            /**
             The error event's line without a message member.
             */
            const line = JSON.stringify({ type: 'error', code: 'strange', },);
            expect(errorEventIn({ stdout: `${line}\n`, },),).toEqual({
              kind: 'found',
              code: 'strange',
              message: line,
            },);
          },
        },),
      ],
    },),

    //region Running the program

    describe({
      name: runFileEnforcer.name,
      children: [
        it({
          name: 'answers a missing program as a problem naming PATH, never throwing',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             What running a program that is not on PATH answered.
             */
            const answer = await runFileEnforcer({
              command: 'file-enforcer-not-installed-for-this-test',
              words: ['write', '--outputs', 'local',],
              folder: workspace.path,
            },);
            expect(answer,).toEqual({
              ran: false,
              problem: 'file-enforcer was not found on PATH',
            },);
          },
        },),
        it({
          name: 'keeps the status and the streams of a program that exited non-zero',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             A stand-in program that prints one error event and exits with status 2; the shape of the event is
             built the way `file-enforcer` builds it.
             */
            const script = [
              `process.stdout.write(${JSON.stringify(`${eventLine({
                type: 'error',
                code: 'config-unreadable',
                message: 'cannot read the config file',
              },)}\n`,)});`,
              String.raw`process.stderr.write("stand-in stderr\n");`,
              'process.exit(2);',
            ].join('',);
            /**
             What running the stand-in answered.
             */
            const answer = await runFileEnforcer({
              command: process.execPath,
              words: ['--input-type=module-typescript', '-e', script,],
              folder: workspace.path,
            },);
            expect(answer.ran,).toBe(true,);
            if (!answer.ran)
              return;
            expect(answer.status,).toBe(2,);
            expect(answer.stdout,).toContain('config-unreadable',);
            expect(answer.stderr,).toContain('stand-in stderr',);
          },
        },),
        it({
          name: 'answers a program stopped at its bound as a problem naming the bound',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             What running a program that sleeps past its bound answered.
             */
            const answer = await runFileEnforcer({
              command: process.execPath,
              words: ['-e', 'setTimeout(function never() {}, 10000);',],
              folder: workspace.path,
              timeoutMs: 50,
            },);
            expect(answer.ran,).toBe(false,);
            if (answer.ran)
              return;
            expect(answer.problem,).toContain(`did not finish within ${String(LOCAL_GENERATED_FILES_TIMEOUT_MS,)} ms`,);
          },
        },),
      ],
    },),

    //region The session_start handler

    describe({
      name: 'the Pi session_start handler',
      children: [
        it({
          name: 'starts the local write for the checkout the session opened in and returns before it answers',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout the session opens in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await makeCheckout({ root: checkout, },);
            const pi = standInPiForLocalFiles();
            const shown: { message: string; kind: 'info' | 'warning' }[] = [];
            /**
             The answer the test settles later.
             */
            const delayed = Promise.withResolvers<LocalGeneratedFilesRun>();
            /**
             Resolves once the write was started, which is after the checkout walk finished.
             */
            const started = Promise.withResolvers<void>();
            /**
             Every folder and call the write was asked with.
             */
            const called: { readonly folder: string; readonly words: readonly string[] }[] = [];
            const factory = factoryOf({
              entryUrl: import.meta.url,
              runRefresh: async function answerNothing() {
                return { status: 0, stderr: '', };
              },
              runFileEnforcer: async function record(options,) {
                called.push({ folder: options.folder, words: [...options.words,], },);
                started.resolve();
                return await delayed.promise;
              },
            },);
            factory(pi.api,);
            /**
             What the session_start handler returns to Pi.
             */
            const returned: unknown = handlerOfForLocalFiles({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContextForLocalFiles({
              shown,
              cwd: join(checkout, 'package', 'a-package',),
            },),);
            expect(returned,).toBeUndefined();
            await started.promise;
            expect(called,).toEqual([{
              folder: checkout,
              words: ['write', '--outputs', 'local',],
            },],);
            expect(shown,).toEqual([],);
            delayed.resolve({ ran: false, problem: 'file-enforcer was not found on PATH', },);
            await new Promise(function later(resolve,) {
              setTimeout(resolve, 10,);
            },);
            expect(shown,).toHaveLength(1,);
            expect(shown[0]?.kind,).toBe('warning',);
            expect(shown[0]?.message,).toContain('file-enforcer was not found on PATH',);
            expect(pi.handlers,).toHaveLength(3,);
          },
        },),
        it({
          name: 'drops the local write warning in --print mode after Pi shuts the session down and its context turns stale',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout the session opens in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await makeCheckout({ root: checkout, },);
            const pi = standInPiForLocalFiles();
            const shown: { message: string; kind: 'info' | 'warning' }[] = [];
            const aged = standInContextThatAgesForLocalFiles({
              shown,
              cwd: checkout,
              mode: 'print',
            },);
            const delayed = Promise.withResolvers<LocalGeneratedFilesRun>();
            const started = Promise.withResolvers<void>();
            const factory = factoryOf({
              entryUrl: import.meta.url,
              runRefresh: async function answerNothing() {
                return { status: 0, stderr: '', };
              },
              runFileEnforcer: async function holdTheAnswer() {
                started.resolve();
                return await delayed.promise;
              },
            },);
            factory(pi.api,);
            handlerOfForLocalFiles({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, aged.context,);
            await started.promise;
            handlerOfForLocalFiles({
              pi,
              event: 'session_shutdown',
            },)({ type: 'session_shutdown', reason: 'quit', }, aged.context,);
            aged.retire();
            delayed.resolve({ ran: false, problem: 'file-enforcer was not found on PATH', },);
            await new Promise(function later(resolve,) {
              setTimeout(resolve, 20,);
            },);
            expect(shown,).toEqual([],);
          },
        },),
        it({
          name: 'shows a pending local write warning on the fresh context Pi hands a reload in RPC mode, not the stale one',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout the session opens in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await makeCheckout({ root: checkout, },);
            const pi = standInPiForLocalFiles();
            const shownBefore: { message: string; kind: 'info' | 'warning' }[] = [];
            const shownAfter: { message: string; kind: 'info' | 'warning' }[] = [];
            const oldSession = standInContextThatAgesForLocalFiles({
              shown: shownBefore,
              cwd: checkout,
              mode: 'rpc',
            },);
            const freshSession = standInContextThatAgesForLocalFiles({
              shown: shownAfter,
              cwd: checkout,
              mode: 'rpc',
            },);
            const delayed = Promise.withResolvers<LocalGeneratedFilesRun>();
            const started = Promise.withResolvers<void>();
            const factory = factoryOf({
              entryUrl: import.meta.url,
              runRefresh: async function answerNothing() {
                return { status: 0, stderr: '', };
              },
              runFileEnforcer: async function holdTheAnswer() {
                started.resolve();
                return await delayed.promise;
              },
            },);
            factory(pi.api,);
            /**
             The session_start handler Pi calls again for a reload.
             */
            const onSessionStart = handlerOfForLocalFiles({
              pi,
              event: 'session_start',
            },);
            onSessionStart({ type: 'session_start', reason: 'startup', }, oldSession.context,);
            await started.promise;
            onSessionStart({ type: 'session_start', reason: 'reload', }, freshSession.context,);
            oldSession.retire();
            delayed.resolve({ ran: false, problem: 'file-enforcer was not found on PATH', },);
            await new Promise(function later(resolve,) {
              setTimeout(resolve, 20,);
            },);
            expect(shownBefore,).toEqual([],);
            expect(shownAfter,).toHaveLength(1,);
            expect(shownAfter[0]?.kind,).toBe('warning',);
            expect(shownAfter[0]?.message,).toContain('file-enforcer was not found on PATH',);
          },
        },),
        it({
          name: 'starts no local write when Pi reloads the session, which is the guard against a reload loop',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout the session opens in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await makeCheckout({ root: checkout, },);
            const pi = standInPiForLocalFiles();
            const shown: { message: string; kind: 'info' | 'warning' }[] = [];
            /**
             How many local writes the plugin started.
             */
            let started = 0;
            const factory = factoryOf({
              entryUrl: import.meta.url,
              runRefresh: async function answerNothing() {
                return { status: 0, stderr: '', };
              },
              runFileEnforcer: async function record() {
                started += 1;
                return { ran: true, status: 0, stdout: '', stderr: '', };
              },
            },);
            factory(pi.api,);
            /**
             The session_start handler a reload calls again.
             */
            const onSessionStart = handlerOfForLocalFiles({
              pi,
              event: 'session_start',
            },);
            onSessionStart({ type: 'session_start', reason: 'reload', }, standInContextForLocalFiles({
              shown,
              cwd: checkout,
            },),);
            await new Promise(function later(resolve,) {
              setTimeout(resolve, 20,);
            },);
            expect(started,).toBe(0,);
            expect(shown,).toEqual([],);
          },
        },),
        it({
          name: 'starts no local write when the session context names no folder, and never throws',
          fn: async () => {
            const pi = standInPiForLocalFiles();
            /**
             How many local writes the plugin started.
             */
            let started = 0;
            const factory = factoryOf({
              entryUrl: import.meta.url,
              runRefresh: async function answerNothing() {
                return { status: 0, stderr: '', };
              },
              runFileEnforcer: async function record() {
                started += 1;
                return { ran: true, status: 0, stdout: '', stderr: '', };
              },
            },);
            factory(pi.api,);
            handlerOfForLocalFiles({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContextForLocalFiles({ shown: [], },),);
            await new Promise(function later(resolve,) {
              setTimeout(resolve, 20,);
            },);
            expect(started,).toBe(0,);
          },
        },),
        it({
          name: 'shows nothing when the local write succeeds, and shows one warning when the runner throws',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout the session opens in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await makeCheckout({ root: checkout, },);
            const pi = standInPiForLocalFiles();
            const shown: { message: string; kind: 'info' | 'warning' }[] = [];
            /**
             Resolves once the write was started, which is after the checkout walk finished.
             */
            const started = Promise.withResolvers<void>();
            const factory = factoryOf({
              entryUrl: import.meta.url,
              runRefresh: async function answerNothing() {
                return { status: 0, stderr: '', };
              },
              runFileEnforcer: async function refuse() {
                started.resolve();
                throw new Error('the stand-in runner threw',);
              },
            },);
            factory(pi.api,);
            handlerOfForLocalFiles({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContextForLocalFiles({
              shown,
              cwd: checkout,
            },),);
            await started.promise;
            await new Promise(function later(resolve,) {
              setTimeout(resolve, 10,);
            },);
            expect(shown,).toHaveLength(1,);
            expect(shown[0]?.kind,).toBe('warning',);
            expect(shown[0]?.message,).toContain('the stand-in runner threw',);
            expect(shown[0]?.message,).not.toContain('\n',);
          },
        },),
      ],
    },),

    //region With the real file-enforcer program

    describe({
      name: 'the real file-enforcer write through the session start',
      children: [
        it({
          name: 'brings the gitignored local output up to date and leaves the committed output alone',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout the session opens in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await writeGeneratedFilesFixture({
              root: checkout,
              localText: 'OLD\n',
              committedText: 'COMMITTED\n',
            },);
            /**
             A subfolder the session starts in.
             */
            const subfolder = join(checkout, 'package', 'some-package',);
            await mkdir(subfolder, { recursive: true, },);
            /**
             What the hook answers for the real write.
             */
            const warning = await refreshTheLocalGeneratedFiles({ start: subfolder, },);
            expect(warning,).toBe('',);
            expect(await readFile(join(checkout, 'generated', 'local-skill.md',), 'utf8',),).toBe('TODAY\n',);
            expect(await readFile(join(checkout, 'committed.txt',), 'utf8',),).toBe('COMMITTED\n',);
          },
        },),
        it({
          name: 'writes in a linked worktree and leaves the main checkout stale',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The main checkout, with its own stale local output.
             */
            const main = join(workspace.path, 'main',);
            await writeGeneratedFilesFixture({
              root: main,
              localText: 'OLD-MAIN\n',
              committedText: 'COMMITTED-MAIN\n',
            },);
            /**
             The linked worktree a confined session opened, whose Git marker is a file.
             */
            const worktree = join(main, '.claude', 'worktrees', 'a-session',);
            await writeGeneratedFilesFixture({
              root: worktree,
              localText: 'OLD-WORKTREE\n',
              committedText: 'COMMITTED-WORKTREE\n',
              gitIsFile: true,
            },);
            /**
             A subfolder of the linked worktree the session starts in.
             */
            const subfolder = join(worktree, 'package', 'some-package',);
            await mkdir(subfolder, { recursive: true, },);
            /**
             What the hook answers for the confined session.
             */
            const warning = await refreshTheLocalGeneratedFiles({ start: subfolder, },);
            expect(warning,).toBe('',);
            expect(await readFile(join(worktree, 'generated', 'local-skill.md',), 'utf8',),).toBe('TODAY\n',);
            expect(await readFile(join(main, 'generated', 'local-skill.md',), 'utf8',),).toBe('OLD-MAIN\n',);
          },
        },),
        it({
          name: 'says one line when the config cannot be read, and writes nothing',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout whose config this test makes unreadable.
             */
            const checkout = join(workspace.path, 'checkout',);
            await writeGeneratedFilesFixture({
              root: checkout,
              localText: 'OLD\n',
              committedText: 'COMMITTED\n',
            },);
            /**
             The config path made unreadable.
             */
            const configPath = join(checkout, FILE_ENFORCER_CONFIG_FILE_NAME,);
            await chmod(configPath, 0o000,);
            await using restoreConfig = {
              async [Symbol.asyncDispose]() {
                await chmod(configPath, 0o644,);
              },
            };
            /**
             What the hook answers.
             */
            const warning = await refreshTheLocalGeneratedFiles({ start: checkout, },);
            expect(warning,).toContain('config-unreadable',);
            expect(warning,).not.toContain('\n',);
            expect(await readFile(join(checkout, 'generated', 'local-skill.md',), 'utf8',),).toBe('OLD\n',);
          },
        },),
        it({
          name: 'says one line when file-enforcer is not on PATH, and ends the start without throwing',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout the session opens in.
             */
            const checkout = join(workspace.path, 'checkout',);
            await writeGeneratedFilesFixture({
              root: checkout,
              localText: 'OLD\n',
              committedText: 'COMMITTED\n',
            },);
            /**
             An empty folder to use as PATH, so no file-enforcer program can be found.
             */
            const emptyPath = join(workspace.path, 'empty-path',);
            await mkdir(emptyPath,);
            /**
             The PATH this test restores afterwards.
             */
            const previousPath = process.env.PATH;
            process.env.PATH = emptyPath;
            using restorePath = {
              [Symbol.dispose]() {
                if (previousPath === undefined)
                  delete process.env.PATH;
                else
                  process.env.PATH = previousPath;
              },
            };
            /**
             What the hook answers when the program is missing.
             */
            const warning = await refreshTheLocalGeneratedFiles({ start: checkout, },);
            expect(warning,).toContain('file-enforcer was not found on PATH',);
            expect(warning,).not.toContain('\n',);
            /**
             Whether the generated copy is still there after the failed run.
             */
            const copyPresent = await pathPresent(join(checkout, 'generated', 'local-skill.md',),);
            expect(copyPresent,).toBe(true,);
          },
        },),
        it({
          name: 'two sessions starting at once each get a clean answer and a current copy',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout both sessions open.
             */
            const checkout = join(workspace.path, 'checkout',);
            await writeGeneratedFilesFixture({
              root: checkout,
              localText: 'OLD\n',
              committedText: 'COMMITTED\n',
            },);
            /**
             What both starts answered.
             */
            const warnings = await Promise.all([
              refreshTheLocalGeneratedFiles({ start: checkout, },),
              refreshTheLocalGeneratedFiles({ start: checkout, },),
            ],);
            expect(warnings,).toEqual(['', '',],);
            expect(await readFile(join(checkout, 'generated', 'local-skill.md',), 'utf8',),).toBe('TODAY\n',);
            expect(await readFile(join(checkout, 'committed.txt',), 'utf8',),).toBe('COMMITTED\n',);
          },
        },),
      ],
    },),

    //endregion With the real file-enforcer program

    //region Two starts at once

    describe({
      name: 'two sessions starting at once',
      children: [
        it({
          name: 'each runs the shared program in the same checkout and neither warns when both succeed',
          fn: async () => {
            await using workspace = await makeWorkspace();
            /**
             The checkout both sessions open.
             */
            const checkout = join(workspace.path, 'checkout',);
            await makeCheckout({ root: checkout, },);
            /**
             Every call the runner received.
             */
            const calls: { command: string; words: readonly string[]; folder: string }[] = [];
            /**
             How many runs overlapped at the runner, which the hook does not serialize: `file-enforcer`'s per-worktree
             server owns serialization and per-file atomic publishing.
             */
            let active = 0;
            let mostAtOnce = 0;
            async function recordAndHold(input: Parameters<RunFileEnforcer>[0],): Promise<LocalGeneratedFilesRun> {
              calls.push({
                command: input.command,
                words: [...input.words,],
                folder: input.folder,
              },);
              active += 1;
              mostAtOnce = Math.max(mostAtOnce, active,);
              await new Promise(function brief(resolve,) {
                setTimeout(resolve, 20,);
              },);
              active -= 1;
              return { ran: true, status: 0, stdout: '', stderr: '', };
            }
            /**
             What the two starts answered.
             */
            const warnings = await Promise.all([
              refreshTheLocalGeneratedFiles({ start: checkout, run: recordAndHold, },),
              refreshTheLocalGeneratedFiles({ start: checkout, run: recordAndHold, },),
            ],);
            expect(warnings,).toEqual(['', '',],);
            expect(calls,).toHaveLength(2,);
            expect(calls[0],).toEqual(calls[1],);
            expect(mostAtOnce,).toBe(2,);
          },
        },),
      ],
    },),

    //endregion
  ],
},);
