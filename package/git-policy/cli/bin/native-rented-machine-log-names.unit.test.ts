/**
 What name one call gives its log on a rented machine, and what two calls of one machine make of the other's.

 The name is this file's first subject: `actionLogOf` puts the action and the call's own token in it, so the path a call
 writes is one no other call of the machine can be at, and `prepareLogOf` does the same for the log of the preparation
 every call runs. The cases after those drive whole calls of `runInTheMachine` -- the detached launcher, the step file that
 writes the log, and the follower that reads it -- against a stand-in `mvm` whose machine is a folder on this host
 (`bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts`), so two calls of one machine really do write into one place and
 each really does read what the other wrote beside it.

 The action's own cargo line is replaced by a script of the case's own: a real action script compiles this crate, and no
 control of this package compiles it on this workstation.

 Every case asserts on the lines and the status a call answered, never on a stand-in's own claim about the machine.
 */
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  LOG_FILE_MODE,
  FOLDER_MODE,
} from './mvm-guest-bounds.ts';
import {
  actionLogOf,
  callTokenOf,
  fetchLogOf,
  gateStreamLogOf,
  prepareLogOf,
} from './native-rented-machine-log-names.ts';
import { createGateScratchDirectory, } from './stand-in-gate-programs-for-tests.ts';
import {
  createMvmFolderMachineStandIn,
  type MvmFolderMachineStandIn,
} from './stand-in-mvm-that-runs-in-a-folder-for-tests.ts';
import { runAStandInDriver, } from './stand-in-mvm-for-tests.ts';

//region Fixtures

/**
 The machine every case drives, which no provider is ever asked about.
 */
const MACHINE = 'zh-r1';

/**
 The characters a log's file name is made of: lowercase letters, digits, a dot and a dash, none of which a shell or a
 path reads as a separator.
 */
const FILE_NAME_CHARACTERS = 'abcdefghijklmnopqrstuvwxyz0123456789.-';

/**
 The characters a call's token is made of: the digits of base sixteen in lowercase.
 */
const HEX_DIGITS = '0123456789abcdef';

/**
 Whether a word is not empty and every character of it is one of a set.

 A case asks this where a pattern of one repeated class would, in one pass over the word and with no pattern to read.

 @param options - word asked about and set its characters are looked up in

 @returns whether word holds a character, and none outside set

 @example
 ```ts
 isMadeOnlyOf({ word: 'a1', characters: HEX_DIGITS, },); // true
 isMadeOnlyOf({ word: 'a/1', characters: HEX_DIGITS, },); // false
 ```
 */
function isMadeOnlyOf({
  word,
  characters,
}: {
  readonly word: string;
  readonly characters: string;
},): boolean {
  if (word === '') {
    return false;
  }
  for (const character of word) {
    if (!characters.includes(character,)) {
      return false;
    }
  }
  return true;
}

/**
 The folder of a case's own that stands in for the log folder one worktree keeps its step logs in.
 */
const HOST_LOG_DIR_NAME = 'host-logs';

/**
 Milliseconds a call gives its script, which the machine's own `timeout` is sized from.

 The machine's bound is the host's less the package's 60-second margin (`bin/mvm-guest-bounds.ts`,
 `GUEST_TIMEOUT_MARGIN_SECONDS`), so this bound leaves a script of this file ten seconds and the call a follower's own
 margin after that (`bin/native-rented-machine.ts`, `FOLLOW_FINISH_MARGIN_MS`).
 */
const CALL_BOUND_MS = 70_000;

/**
 The lines the call shaped like `clippy` writes, each naming the action so a reader can tell whose line it is.
 */
const CLIPPY_TEXT = 'clippy line one\nclippy line two\nclippy line three\n';

/**
 The lines the call shaped like `test` writes, each naming the action so a reader can tell whose line it is.
 */
const TEST_TEXT = 'test line one\ntest line two\ntest line three\n';

/**
 The script the `clippy`-shaped call runs: three lines a little apart, so the two calls of a case overlap.

 Written as the words a shell reads, since the step file hands it to `sh -ec`.
 */
const CLIPPY_SCRIPT = [
  'echo "clippy line one"',
  'sleep 0.2',
  'echo "clippy line two"',
  'sleep 0.2',
  'echo "clippy line three"',
].join('\n',);

/**
 The script the `test`-shaped call runs: three lines a little apart, and a status of its own, which is no status the
 other call answers.
 */
const TEST_SCRIPT = [
  'echo "test line one"',
  'sleep 0.2',
  'echo "test line two"',
  'sleep 0.2',
  'echo "test line three"',
  'exit 2',
].join('\n',);

/**
 The log another call of one machine left beside this call's, as that call's own follower would read it: two of its lines
 and the status line that ended it.
 */
const OTHER_CALL_TEXT = 'the other call said this\nand then said this\nDONE=0\n';

/**
 The token of the call whose log the leftover case's machine still holds, which is no token the case's own call has.
 */
const OTHER_CALL_TOKEN = 'a-call-that-ended';

/**
 The token of the call the leftover case drives.
 */
const THIS_CALL_TOKEN = 'this-call';

/**
 The line the call of the leftover case writes, which is no line the log beside it holds.
 */
const THIS_CALL_TEXT = 'this call said this\n';

/**
 The script of the leftover case's call: one line of its own, and a status the log beside it does not name.
 */
const THIS_CALL_SCRIPT = [
  'echo "this call said this"',
  'exit 1',
].join('\n',);

/**
 The program a case runs to make one whole call's log: it asks `runInTheMachine` for one script under one log name, and
 writes the status the call answered.

 Written as one program for every case, so a case's own difference is a variable it hands over.
 */
const callProgram = `
const { guestBackend } = await import(new URL('./mvm-guest-backend.ts', process.env.RENTED_MODULE_URL))
const { runInTheMachine } = await import(process.env.RENTED_MODULE_URL)
try {
  const status = await runInTheMachine({
    chosen: { name: process.env.CALL_MACHINE, logDir: process.env.CALL_LOG_DIR },
    script: process.env.CALL_SCRIPT,
    log: process.env.CALL_LOG,
    timeoutMilliseconds: Number(process.env.CALL_BOUND_MS),
    backend: guestBackend(),
  })
  process.stderr.write('status ' + String(status) + String.fromCharCode(10))
} catch (error) {
  process.stderr.write('refused ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 The module a case's child imports, taken from this file's own folder so a case never depends on the directory it started
 in.

 @returns the URL of the driver under test

 @example
 ```ts
 rentedMachineModuleUrl();
 ```
 */
function rentedMachineModuleUrl(): string {
  return `file://${join(
    import.meta.dirname,
    'native-rented-machine.ts',
  )}`;
}

/**
 What one call of a case answered.

 @param machine - the fixture machine the call drives

 @param logDir - the host folder the call keeps its step logs in

 @param log - the log name the call gives its script inside the machine's shared folder

 @param script - the script the machine runs

 @param programName - the name the case's child program is written under, which two calls of one case differ in

 @returns the child's exit status, the lines the call printed, and what the call answered

 @example
 ```ts
 const answered = await aCall({ machine, logDir, log: actionLogOf({ action: 'clippy', callToken: callTokenOf() }), script: 'true', programName: 'one.mts' });
 ```
 */
async function aCall({
  machine,
  logDir,
  log,
  script,
  programName,
}: {
  readonly machine: MvmFolderMachineStandIn;
  readonly logDir: string;
  readonly log: string;
  readonly script: string;
  readonly programName: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runAStandInDriver({
    program: callProgram,
    standIn: machine,
    programName,
    variables: {
      RENTED_MODULE_URL: rentedMachineModuleUrl(),
      CALL_MACHINE: MACHINE,
      CALL_LOG_DIR: logDir,
      CALL_SCRIPT: script,
      CALL_LOG: log,
      CALL_BOUND_MS: String(CALL_BOUND_MS,),
    },
  },);
}

/**
 The host folder one case's calls keep their step logs in, made inside the case's own scratch folder.

 @param scratch - the folder the case owns

 @returns the folder, made

 @example
 ```ts
 const logDir = await theHostLogFolder({ scratch: scratch.path });
 ```
 */
async function theHostLogFolder({ scratch, }: { readonly scratch: string; },): Promise<string> {
  /**
   The folder a worktree's step logs would go in, which this case makes inside its own scratch folder.
   */
  const logDir = join(
    scratch,
    HOST_LOG_DIR_NAME,
  );
  await mkdir(
    logDir,
    {
      recursive: true,
      mode: FOLDER_MODE,
    },
  );
  return logDir;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region The name one call's log has

    describe({
      name: actionLogOf.name,
      children: [
        it({
          name: 'names two calls of one action two logs',
          fn: async () => {
            expect(actionLogOf({
              action: 'clippy',
              callToken: callTokenOf(),
            },),).not.toBe(actionLogOf({
              action: 'clippy',
              callToken: callTokenOf(),
            },),);
          },
        },),
        it({
          name: 'names two actions differently',
          fn: async () => {
            expect(actionLogOf({
              action: 'clippy',
              callToken: THIS_CALL_TOKEN,
            },),).not.toBe(actionLogOf({
              action: 'test',
              callToken: THIS_CALL_TOKEN,
            },),);
          },
        },),
        it({
          name: 'says which action wrote the log and which call it belongs to',
          fn: async () => {
            /**
             The name of one clippy call's log.
             */
            const name = actionLogOf({
              action: 'clippy',
              callToken: THIS_CALL_TOKEN,
            },);
            expect(name,).toContain('clippy',);
            expect(name,).toContain(THIS_CALL_TOKEN,);
            expect(name.endsWith('.log',),).toBe(true,);
          },
        },),
        it({
          name: 'is one file name, which no shell and no path reads as two',
          fn: async () => {
            /**
             The name of one call's binary-test log.
             */
            const name = actionLogOf({
              action: 'test-binary',
              callToken: callTokenOf(),
            },);
            expect(isMadeOnlyOf({ word: name, characters: FILE_NAME_CHARACTERS, },),).toBe(true,);
            expect(name,).not.toContain('/',);
          },
        },),
      ],
    },),

    describe({
      name: prepareLogOf.name,
      children: [
        it({
          name: 'names two calls of one machine two logs',
          fn: async () => {
            expect(prepareLogOf({ callToken: callTokenOf(), },),).not.toBe(prepareLogOf({ callToken: callTokenOf(), },),);
          },
        },),
        it({
          name: 'says the log is a preparation\'s and which call it belongs to',
          fn: async () => {
            /**
             The name of one call's preparation log.
             */
            const name = prepareLogOf({ callToken: THIS_CALL_TOKEN, },);
            expect(name,).toContain('prepare',);
            expect(name,).toContain(THIS_CALL_TOKEN,);
          },
        },),
      ],
    },),

    describe({
      name: gateStreamLogOf.name,
      children: [
        it({
          name: 'names two gate calls of one machine two logs',
          fn: async () => {
            expect(gateStreamLogOf({ callToken: callTokenOf(), },),).not.toBe(gateStreamLogOf({ callToken: callTokenOf(), },),);
          },
        },),
        it({
          name: 'says the log is a rented gate\'s and which call it belongs to',
          fn: async () => {
            /**
             The name of one gate call's streamed log.
             */
            const name = gateStreamLogOf({ callToken: THIS_CALL_TOKEN, },);
            expect(name,).toContain('rented-gate-stream',);
            expect(name,).toContain(THIS_CALL_TOKEN,);
          },
        },),
      ],
    },),

    describe({
      name: fetchLogOf.name,
      children: [
        it({
          name: 'names two calls of one machine two logs',
          fn: async () => {
            expect(fetchLogOf({ callToken: callTokenOf(), },),).not.toBe(fetchLogOf({ callToken: callTokenOf(), },),);
          },
        },),
        it({
          name: 'says the log is a commit fetch\'s and which call it belongs to',
          fn: async () => {
            /**
             The name of one call's fetch log.
             */
            const name = fetchLogOf({ callToken: THIS_CALL_TOKEN, },);
            expect(name,).toContain('rented-fetch',);
            expect(name,).toContain(THIS_CALL_TOKEN,);
          },
        },),
      ],
    },),

    describe({
      name: callTokenOf.name,
      children: [
        it({
          name: 'gives each call a word of its own',
          fn: async () => {
            expect(callTokenOf(),).not.toBe(callTokenOf(),);
          },
        },),
        it({
          name: 'writes a word of hex digits, which a shell and a file name read whole',
          fn: async () => {
            expect(isMadeOnlyOf({ word: callTokenOf(), characters: HEX_DIGITS, },),).toBe(true,);
          },
        },),
      ],
    },),

    //endregion The name one call's log has

    //region Two calls of one machine

    describe({
      name: 'two calls of one machine',
      children: [
        it({
          name: 'of different actions keep their lines and their answers apart',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-two-calls-one-machine-', },);
            /**
             The host folder both calls keep their step logs in, which is one folder for one worktree.
             */
            const logDir = await theHostLogFolder({ scratch: scratch.path, },);
            await using machine = await createMvmFolderMachineStandIn({
              machineName: MACHINE,
              sharedFolder: join(
                scratch.path,
                'machine-shared',
              ),
            },);
            /**
             The two calls, started together on the one machine and each read as it ends.
             */
            const [clippy, test,] = await Promise.all([
              aCall({
                machine,
                logDir,
                log: actionLogOf({
                  action: 'clippy',
                  callToken: callTokenOf(),
                },),
                script: CLIPPY_SCRIPT,
                programName: 'clippy-call.mts',
              },),
              aCall({
                machine,
                logDir,
                log: actionLogOf({
                  action: 'test',
                  callToken: callTokenOf(),
                },),
                script: TEST_SCRIPT,
                programName: 'test-call.mts',
              },),
            ],);
            // The status each call answered is the status its own script ended with, and no line it printed is the
            // other call's.
            expect(clippy.stderr,).toContain('status 0',);
            expect(clippy.stdout,).toBe(CLIPPY_TEXT,);
            expect(test.stderr,).toContain('status 2',);
            expect(test.stdout,).toBe(TEST_TEXT,);
          },
          timeout: 90_000,
        },),
      ],
    },),

    //endregion Two calls of one machine

    //region What a call left beside this one

    describe({
      name: 'a log another call left beside this call\'s',
      children: [
        it({
          name: 'is not this call\'s answer and is left as it stands',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-leftover-log-', },);
            /**
             The host folder this call keeps its step logs in.
             */
            const logDir = await theHostLogFolder({ scratch: scratch.path, },);
            await using machine = await createMvmFolderMachineStandIn({
              machineName: MACHINE,
              sharedFolder: join(
                scratch.path,
                'machine-shared',
              ),
            },);
            /**
             The log another call of this machine left, which names a status this call never ended with.
             */
            const otherCalls = join(
              machine.sharedFolder,
              actionLogOf({
                action: 'clippy',
                callToken: OTHER_CALL_TOKEN,
              },),
            );
            await writeFile(
              otherCalls,
              OTHER_CALL_TEXT,
              { mode: LOG_FILE_MODE, },
            );
            /**
             What this call answered beside it.
             */
            const answered = await aCall({
              machine,
              logDir,
              log: actionLogOf({
                action: 'clippy',
                callToken: THIS_CALL_TOKEN,
              },),
              script: THIS_CALL_SCRIPT,
              programName: 'this-call.mts',
            },);
            // This call's answer is its own line and its own status, never the status line the log beside it names.
            expect(answered.stdout,).toBe(THIS_CALL_TEXT,);
            expect(answered.stderr,).toContain('status 1',);
            // And what another call left is that call's, which this call reads and never writes.
            expect(await readFile(otherCalls, 'utf8',),).toBe(OTHER_CALL_TEXT,);
          },
          timeout: 90_000,
        },),
      ],
    },),

    //endregion What a call left beside this one
  ],
},);
