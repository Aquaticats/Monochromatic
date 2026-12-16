/**
 Holds which reader of a detached script's log each backend gets, and that the mounted backend keeps the reader it had.

 What:
  `readersOfOneRun` is asked for the two readers of one run twice,
  once for the backend that mounts the shared folder in the guest (`libvirt`,
  which names no `makesTheSharedFolder`) and once for the backend that makes the folder inside the guest (`ovh`,
  `bin/mvm-guest-backend.ts:145`).
  Each arm is a child of this check, because a reader that asks the guest starts `mvm` and only a child's `PATH` can
  name the package's stand-in `mvm` first (`bin/stand-in-mvm-for-tests.ts`).
  The child answers what the two readers answered, and this check reads the stand-in's own record of the `mvm` calls
  they made.

 Why:
  `e2e/zfs-step-22-measurements-guest.ts:369` to `:373` refuses every step of that driver on a backend that keeps the
  shared folder inside the guest, because every step waits by reading the host's own side of the share
  (`e2e/step-22-arms/host-shared-log.ts:51` to `:59`).
  The waiter already has both readers: `lastLineFromTheGuest` runs `mvm exec <guest> -- tail --lines=1
  <backend.guestSharedFolder>/<file>` and `pullGuestLog` runs `mvm pull <guest> <backend.guestSharedFolder>/<file>
  <log>` (`bin/mvm-guest-detached-script.ts:257` to `:289` and `:311` to `:346`), and both are the waiter's own
  defaults (`:497` and `:501`).
  So the reader a run gets is decided by the backend, and this check holds that decision: the mounted backend's two
  readers are the host-side ones, unchanged, and the backend whose folder lives inside the guest gets the two that ask
  `mvm`.
  The arm that proves the reading can see a difference is the guest-asking one (`AGENTS.md` rule `QPC`): it fails on a
  tree whose chooser answers the host-side readers for either backend, which is the state this check was first made red
  in.

 Why the home is this check's own folder under `target/`:
  the host-side reader reads `<home>/.local/share/mvm/vms/<guest>/shared/<file>`, so an arm that handed the account's
  home would read a real machine's share (`AGENTS.md` rule `THR`).

 No guest, no machine and no provider is reached: the child answers `mvm` from the package's stand-in program.
 */
import { existsSync, } from 'node:fs';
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

import { GUEST_BACKENDS, } from '../../bin/mvm-guest-backend.ts';
import {
  createMvmStandIn,
  runAStandInDriver,
  standInCalls,
  type StandInAnswer,
} from '../../bin/stand-in-mvm-for-tests.ts';

//region The words every arm shares

/**
 The guest both arms name, which no `mvm` is ever asked about and which no provider lists.
 */
const THE_GUEST_NAME = 'zh-r1';

/**
 The word that selects the backend that mounts the shared folder in the guest, read from the one module that answers it,
 so this file spells no backend of its own (`bin/mvm-guest-backend.unit.test.ts` holds that rule for `e2e/`).
 */
const THE_MOUNTED_BACKENDS_WORD = GUEST_BACKENDS.libvirt.mvmArgumentWords.at(-1,) ?? '';

/**
 The word that selects the backend that keeps the shared folder inside the guest, read from the same module.
 */
const THE_BACKEND_THAT_MAKES_THE_FOLDERS_WORD = GUEST_BACKENDS.ovh.mvmArgumentWords.at(-1,) ?? '';

/**
 The words every `mvm` of that backend carries, as a person types them.
 */
const THE_BACKEND_THAT_MAKES_THE_FOLDERS_WORDS = GUEST_BACKENDS.ovh.mvmArgumentWords.join(' ',);

/**
 The log's name inside the guest's shared folder, which is also the name of the host's copy of it.
 */
const THE_LOG_FILE = 'guest-arm.log';

/**
 The status line a detached guest script appends when it ends zero (`bin/mvm-guest-command-line.ts`,
 `ENDED_MARK`), which is what a reader that asks the guest is answered with.
 */
const THE_ENDED_LINE = 'DONE=0';

/**
 The line before the status line, so a reader that answered the whole file rather than its last line is told apart.
 */
const THE_LINE_BEFORE_THE_END = 'STEP22 the arm ran';

/**
 The whole log, as the guest wrote it: one line of evidence, then the status line.
 */
const THE_LOG = `${THE_LINE_BEFORE_THE_END}\n${THE_ENDED_LINE}\n`;

/**
 The folder this check works in, which holds each arm's home and log folder, named for the process so two runs never
 read each other's folder.
 */
const THE_WORK_FOLDER = join(
  import.meta.dirname,
  '..',
  '..',
  'target',
  'step-22-readers-of-one-run',
  String(process.pid,),
);

/**
 The folder the guest that mounts the share keeps its machines under, which the host-side reader reads:
 `<home>/.local/share/mvm/vms/<guest>/shared/<file>` (`bin/mvm-guest-backend.ts`, `guestSharedFolder`; `mvm`'s own
 `VMS_DIR` under `DATA_DIR` in `package/mvm/cli/src/config.ts`).
 */
const THE_MACHINE_STORE_FROM_A_HOME: readonly string[] = [
  '.local',
  'share',
  'mvm',
  'vms',
  THE_GUEST_NAME,
  'shared',
];

//endregion The words every arm shares

//region The child that asks one backend's readers

/**
 The program each arm starts: it asks `readersOfOneRun` for one backend's three readers, calls them for one guest and
 one log, and prints what they answered and whether the discard took the file away.

 The backend is resolved from the word the arm hands it, so the chooser is handed the backend record the arm names
 (`bin/mvm-guest-backend.ts`, `resolveGuestBackend`, whose doc says a helper is handed a backend so a control drives the
 one it names).
 */
const theChildThatAsksOneBackendsReaders = `
const { readersOfOneRun } = await import(process.env.READERS_MODULE_URL)
const { resolveGuestBackend } = await import(process.env.BACKEND_MODULE_URL)
const chosen = { name: process.env.THE_GUEST, logDir: process.env.THE_LOG_FOLDER }
const readers = readersOfOneRun({
  home: process.env.THE_HOME,
  backend: resolveGuestBackend({ raw: process.env.THE_BACKEND, env: {} }),
})
const lastLine = await readers.lastLine({ chosen, file: process.env.THE_LOG_FILE })
const pulled = await readers.pull({ chosen, file: process.env.THE_LOG_FILE, log: process.env.THE_HOST_LOG })
await readers.discard({ chosen, file: process.env.THE_LOG_FILE })
process.stdout.write(JSON.stringify({ lastLine, pulled }))
`;

/**
 The URL of the module under test, taken from this file's own folder so a case never depends on the directory it
 started in.

 @returns the URL of the chooser of readers

 @example
 ```ts
 readersModuleUrl();
 ```
 */
function readersModuleUrl(): string {
  return `file://${join(
    import.meta.dirname,
    'detached-step.ts',
  )}`;
}

/**
 The URL of the module that answers a backend from its word, taken from this file's own folder.

 @returns the URL of the backend record's own module

 @example
 ```ts
 backendModuleUrl();
 ```
 */
function backendModuleUrl(): string {
  return `file://${join(
    import.meta.dirname,
    '..',
    '..',
    'bin',
    'mvm-guest-backend.ts',
  )}`;
}

/**
 What one arm's child answered, and every `mvm` call its readers made.

 A call is the stand-in's own record: one JSON object per line, holding the verb and the words after it.
 */
type TheReadersOfOneArm = {
  /**
   The last line the arm's reader answered.
   */
  readonly lastLine: string;
  /**
   The log the arm's reader pulled onto this host.
   */
  readonly pulled: string;
  /**
   The words of every `mvm` call the arm's readers made, as the program was given them: the backend's words, then the
   verb, then the rest.
   */
  readonly calls: readonly string[];
};

/**
 What one `mvm` call the stand-in recorded holds.
 */
type ARecordedCall = {
  /**
   The verb the stand-in read: `exec`, `pull` or another of its own.
   */
  readonly verb: string;
  /**
   The words the call carried after the program's name.
   */
  readonly args: readonly string[];
};

/**
 Ask one backend's two readers, in a child of this check, and read what they answered and the `mvm` calls they made.

 @param oneArm - the backend's word, the home and the log folder this arm hands its readers, and the name the arm's child
   is written under

 @returns the two answers and the calls the stand-in recorded

 @throws Error when the child ended nonzero, naming what it wrote

 @example
 ```ts
 await theReadersOfOneArm({ backendWord: 'the-mounted-one', home: '/a/home', logFolder: '/a/logs', programName: 'the-mounted-one.mts' });
 ```
 */
async function theReadersOfOneArm({
  backendWord,
  home,
  logFolder,
  programName,
}: {
  readonly backendWord: string;
  readonly home: string;
  readonly logFolder: string;
  readonly programName: string;
},): Promise<TheReadersOfOneArm> {
  /**
   The stand-in `mvm` this arm's child finds first on its `PATH`, which answers the guest's last line and copies the
   guest's log out.
   */
  await using standIn = await createMvmStandIn({
    answers: {
      exec: [
        {
          status: 0,
          stdout: `${THE_ENDED_LINE}\n`,
        },
      ],
    } satisfies Readonly<Record<string, readonly StandInAnswer[]>>,
    machineFiles: join(
      THE_WORK_FOLDER,
      'the-guest-that-keeps-the-log-inside-itself',
    ),
  },);
  /**
   The log the guest keeps inside itself, which the stand-in answers a `tail` and a `pull` from by the file's base
   name.
   */
  await writeFile(
    join(
      standIn.machineFiles,
      THE_LOG_FILE,
    ),
    THE_LOG,
    { mode: 0o600, },
  );
  /**
   What the arm's child wrote and ended with.
   */
  const run = await runAStandInDriver({
    program: theChildThatAsksOneBackendsReaders,
    standIn,
    programName,
    variables: {
      READERS_MODULE_URL: readersModuleUrl(),
      BACKEND_MODULE_URL: backendModuleUrl(),
      THE_BACKEND: backendWord,
      THE_GUEST: THE_GUEST_NAME,
      THE_HOME: home,
      THE_LOG_FOLDER: logFolder,
      THE_LOG_FILE,
      THE_HOST_LOG: `host-pull-${THE_LOG_FILE}`,
    },
  },);
  if (run.status !== 0)
    throw new Error(`the arm's child ended ${String(run.status,)}: ${run.stderr}`);
  /**
   What the child printed, which is the two readers' answers.
   */
  const answered = JSON.parse(run.stdout,) as {
    readonly lastLine: string;
    readonly pulled: string;
  };
  return {
    lastLine: answered.lastLine,
    pulled: answered.pulled,
    calls: (await standInCalls({ path: standIn.callsPath, },)).map(function theWordsOfOneCall(line: string,): string {
      /**
       The call as the stand-in recorded it.
       */
      const recorded = JSON.parse(line,) as ARecordedCall;
      return recorded.args.join(' ',);
    },),
  };
}

//endregion The child that asks one backend's readers

//region The two arms

/**
 The home and the log folder of one arm, both under this check's own folder, so no arm reads another's.

 The host-side reader reads the guest's share under this home and the pull writes its copy into this log folder.
 */
async function theFoldersOfOneArm({ named, }: { readonly named: string },): Promise<{
  readonly home: string;
  readonly logFolder: string;
}> {
  /**
   The home this arm hands its readers.
   */
  const home = join(
    THE_WORK_FOLDER,
    named,
    'home',
  );
  /**
   The folder this arm's pull writes its copy into.
   */
  const logFolder = join(
    THE_WORK_FOLDER,
    named,
    'logs',
  );
  await Promise.all([
    logFolder,
    join(
      home,
      ...THE_MACHINE_STORE_FROM_A_HOME,
    ),
  ].map(async function oneFolder(each: string,): Promise<void> {
    await mkdir(
      each,
      { recursive: true, },
    );
  },));
  return { home, logFolder };
}

/**
 The arm of the backend that mounts the share: its guest's log is at the host's own side of the share, so the two
 readers are the host-side ones and no `mvm` is asked at all.
 */
const THE_MOUNTED_BACKEND_ARM = await (async function askTheMountedBackend(): Promise<TheReadersOfOneArm> {
  /**
   The folders this arm hands its readers.
   */
  const folders = await theFoldersOfOneArm({ named: 'mounted-backend', },);
  // The guest's log on the host's own side of the share, which is what a libvirt guest's folder is.
  await writeFile(
    join(
      folders.home,
      ...THE_MACHINE_STORE_FROM_A_HOME,
      THE_LOG_FILE,
    ),
    THE_LOG,
    { mode: 0o600, },
  );
  return await theReadersOfOneArm({
    backendWord: THE_MOUNTED_BACKENDS_WORD,
    home: folders.home,
    logFolder: folders.logFolder,
    programName: 'the-mounted-backend.mts',
  },);
})();

/**
 The arm of the backend that keeps the folder inside the guest: its only log is inside the guest, so its two readers
 must ask `mvm`, and the host's side of the share is never read.
 */
const THE_BACKEND_THAT_MAKES_THE_FOLDER_ARM = await (async function askTheBackendThatMakesTheFolder(): Promise<TheReadersOfOneArm> {
  /**
   The folders this arm hands its readers, whose share on the host's side holds nothing.
   */
  const folders = await theFoldersOfOneArm({ named: 'backend-that-makes-the-folder', },);
  return await theReadersOfOneArm({
    backendWord: THE_BACKEND_THAT_MAKES_THE_FOLDERS_WORD,
    home: folders.home,
    logFolder: folders.logFolder,
    programName: 'the-backend-that-makes-the-folder.mts',
  },);
})();

//endregion The two arms

await describe({
  name: '',
  children: [
    describe({
      name: 'the backend that mounts the shared folder in the guest',
      children: [
        it({
          name: 'reads the log\'s last line from the host\'s own side, and asks no mvm at all',
          fn: async () => {
            expect(THE_MOUNTED_BACKEND_ARM.lastLine,).toBe(THE_ENDED_LINE,);
            expect(THE_MOUNTED_BACKEND_ARM.calls,).toEqual([],);
          },
        },),
        it({
          name: 'pulls the log from the share, and writes the copy the run keeps',
          fn: async () => {
            expect(THE_MOUNTED_BACKEND_ARM.pulled,).toBe(THE_LOG,);
            expect(await readFile(
              join(
                THE_WORK_FOLDER,
                'mounted-backend',
                'logs',
                THE_LOG_FILE,
              ),
              'utf8',
            ),).toBe(THE_LOG,);
          },
        },),
        it({
          name: 'takes a previous attempt\'s log away from the share before a script starts',
          fn: async () => {
            /**
             The log's path on the host's own side of the share.
             */
            const onTheShare = join(
              THE_WORK_FOLDER,
              'mounted-backend',
              'home',
              ...THE_MACHINE_STORE_FROM_A_HOME,
              THE_LOG_FILE,
            );
            expect(existsSync(onTheShare,),).toBe(false,);
            expect(THE_MOUNTED_BACKEND_ARM.calls,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'the backend that keeps the shared folder inside the guest',
      children: [
        it({
          name: 'reads the log\'s last line by asking the guest for it, as mvm exec tail --lines=1 names it',
          fn: async () => {
            // The guest's `tail` prints its last line with the newline that ends it, so the answer keeps it; the waiter
            // reads the line, not the newline (`bin/mvm-guest-command-line.ts`, `endedLineHolds`).
            expect(THE_BACKEND_THAT_MAKES_THE_FOLDER_ARM.lastLine,).toBe(`${THE_ENDED_LINE}\n`,);
            expect(THE_BACKEND_THAT_MAKES_THE_FOLDER_ARM.calls[0],).toBe(`${THE_BACKEND_THAT_MAKES_THE_FOLDERS_WORDS} exec ${THE_GUEST_NAME} -- tail --lines=1 /mnt/shared/${THE_LOG_FILE}`,);
            expect(THE_BACKEND_THAT_MAKES_THE_FOLDER_ARM.calls,).toHaveLength(3,);
          },
        },),
        it({
          name: 'pulls the log with mvm\'s own copy out of the guest, and writes the copy the run keeps',
          fn: async () => {
            expect(THE_BACKEND_THAT_MAKES_THE_FOLDER_ARM.pulled,).toBe(THE_LOG,);
            expect(THE_BACKEND_THAT_MAKES_THE_FOLDER_ARM.calls[1],).toContain(`${THE_BACKEND_THAT_MAKES_THE_FOLDERS_WORDS} pull ${THE_GUEST_NAME} /mnt/shared/${THE_LOG_FILE} `,);
          },
        },),
        it({
          name: 'takes a previous attempt\'s log away inside the guest, so no status line it left is read as this script\'s end',
          fn: async () => {
            expect(THE_BACKEND_THAT_MAKES_THE_FOLDER_ARM.calls[2],).toBe(`${THE_BACKEND_THAT_MAKES_THE_FOLDERS_WORDS} exec ${THE_GUEST_NAME} -- sudo --non-interactive -- rm --force /mnt/shared/${THE_LOG_FILE}`,);
          },
        },),
      ],
    },),
  ],
},);
