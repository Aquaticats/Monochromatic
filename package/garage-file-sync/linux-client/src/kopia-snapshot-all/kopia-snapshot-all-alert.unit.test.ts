/**
 Tests for the Kopia backup alert: the message it builds from Kopia's journal lines,
 and the program run as systemd runs it from the drop-in, on a private notification
 bus, for a second failure, a third one and a success.
 */

import {
  buildRecordingService,
} from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
import {
  startRecordingService,
} from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawn, } from 'node:child_process';
import { setTimeout as delay, } from 'node:timers/promises';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  ALERT_UNIT,
  BACKUP_UNIT,
  composeFailureBody,
  failureNotification,
  holderArguments,
  unreadableEntries,
} from './kopia-snapshot-all-alert.ts';

/**
 The package's folder.
 */
const PACKAGE_FOLDER = join(
  import.meta.dirname,
  '..',
  '..',
);

/**
 The repository's folder, which a unit reaches as `Monochromatic` in the home folder.
 */
const REPOSITORY_FOLDER = join(
  PACKAGE_FOLDER,
  '..',
  '..',
  '..',
);

/**
 The drop-in file that runs the program after every backup run.
 */
const DROP_IN = join(
  import.meta.dirname,
  'kopia-snapshot-all.service.d',
  '70-alert-on-third-failure.conf',
);

/**
 Why the bus tests are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 Longest one of these tests may take, in milliseconds: it starts a bus and Node several times.
 */
const TEST_TIMEOUT_MS = 180_000;

/**
 Pause between two looks at what the recording service has.
 */
const LOOK_AGAIN_MILLISECONDS = 10;

/**
 Longest wait for the holder to post its notice, in milliseconds.
 */
const POST_BUDGET_MS = 30_000;

/**
 Journal lines of one failed run, as the unit's journal held them on 2026-12-28.
 */
const FAILED_JOURNAL: readonly string[] = [
  'Snapshotting user@bazzite:/home/user/.config ...',
  'Error when processing "secret/master-keys/this-computer.sealed": unable to open file: unable to open local file: open /home/user/.config/secret/master-keys/this-computer.sealed: permission denied',
  'Created snapshot with root kc8518859adde139d94afee6d210340c9 and ID a6f39f92c5fbe3679c20d62cccdfd55f in 5s',
  'Found 1 fatal error(s) while snapshotting user@bazzite:/home/user/.config.',
];

/**
 A failed run as systemd reports it.
 */
const FAILED_RUN = {
  result: 'exit-code',
  exitCode: 'exited',
  exitStatus: '1',
} as const;

/**
 A clean run as systemd reports it.
 */
const CLEAN_RUN = {
  result: 'success',
  exitCode: 'exited',
  exitStatus: '0',
} as const;

/**
 The recording service, built once.
 */
const recordingService = process.platform === 'linux' ? await buildRecordingService() : '';

/**
 Reads the command of the drop-in that runs the program.

 @returns the `ExecStopPost=` command for a shell, with `%h` and `%n` filled in
 */
async function dropInCommand(): Promise<string> {
  /**
   The drop-in's text.
   */
  const unit = await readFile(DROP_IN, 'utf8',);
  /**
   Its `ExecStopPost=` line.
   */
  const line = unit.split('\n',)
    .find(function isStopPost(each,) {
      return each.startsWith('ExecStopPost=',);
    },);
  if (line === undefined) throw new Error('the drop-in has no ExecStopPost= line',);
  /**
   The setting's value.
   */
  const value = line.slice('ExecStopPost='.length,);
  /**
   The command without the failure-ignoring prefix.
   */
  const command = value.startsWith('-',) ? value.slice(1,) : value;
  return command
    .replaceAll('%h', '"$HOME"',)
    .replaceAll('%n', BACKUP_UNIT,);
}

/**
 Lays out the folders one test's program runs see: a home holding the repository, data,
 config, state, runtime and units folders, and stand-ins for `journalctl`, `systemctl`
 and `systemd-run`.

 @param person - empty folder to lay out
 */
async function layOutPerson(person: string,): Promise<void> {
  await Promise.all([
    'home',
    'data',
    'config',
    'state',
    'runtime',
    'bin',
    'units',
  ].map(async function makeFolder(name,) {
    await mkdir(join(
      person,
      name,
    ),);
  },),);
  await symlink(
    REPOSITORY_FOLDER,
    join(
      person,
      'home',
      'Monochromatic',
    ),
  );
  /**
   The stand-in for `journalctl`.
   */
  const journalLines = FAILED_JOURNAL.map(function printfLine(line,) {
    return `printf '%s\\n' ${JSON.stringify(line,)}`;
  },).join('\n',);
  await writeStandIn(join(
    person,
    'bin',
    'journalctl',
  ), `#!/bin/sh\n${journalLines}\n`,);
  await writeStandIn(
    join(
      person,
      'bin',
      'systemctl',
    ),
    `#!/bin/sh
verb=''
unit=''
property=''
for argument in "$@"; do
  case "$argument" in
    --user|--no-ask-password|--quiet|--value) ;;
    --property=*) property="\${argument#--property=}" ;;
    show|is-active|stop) verb="$argument" ;;
    *) if [ -z "$unit" ]; then unit="$argument"; fi ;;
  esac
done
case "$verb" in
  show)
    if [ "$property" = 'NRestarts' ]; then printf '%s\\n' "\${FAKE_NRESTARTS:-0}"; fi
    exit 0
    ;;
  is-active)
    if [ -f "$FAKE_UNIT_DIR/$unit.pid" ]; then
      pid=$(cat "$FAKE_UNIT_DIR/$unit.pid")
      if kill -0 "$pid" 2>/dev/null; then exit 0; fi
    fi
    exit 3
    ;;
  stop)
    if [ -f "$FAKE_UNIT_DIR/$unit.pid" ]; then
      pid=$(cat "$FAKE_UNIT_DIR/$unit.pid")
      kill -TERM "$pid" 2>/dev/null
      tries=0
      while kill -0 "$pid" 2>/dev/null && [ "$tries" -lt 200 ]; do
        sleep 0.05
        tries=$((tries + 1))
      done
      rm -f "$FAKE_UNIT_DIR/$unit.pid"
    fi
    exit 0
    ;;
esac
exit 0
`,
  );
  await writeStandIn(
    join(
      person,
      'bin',
      'systemd-run',
    ),
    `#!/bin/sh
unit=''
while [ "$#" -gt 0 ]; do
  case "$1" in
    --) shift; break ;;
    --unit=*) unit="\${1#--unit=}"; shift ;;
    --setenv=*) export "\${1#--setenv=}"; shift ;;
    -*) shift ;;
    *) break ;;
  esac
done
"$@" </dev/null >/dev/null 2>&1 &
pid=$!
printf '%s\\n' "$pid" > "$FAKE_UNIT_DIR/$unit.pid"
exit 0
`,
  );
}

/**
 Writes an executable stand-in program.

 @param path - file to write

 @param body - its shell text
 */
async function writeStandIn(path: string, body: string,): Promise<void> {
  await writeFile(path, body,);
  await chmod(path, 0o700,);
}

/**
 A disposable that stops a holder the test leaves behind.

 @param person - folder `layOutPerson` filled

 @returns the disposable that kills the holder's process
 */
function holderCleanup(person: string,) {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      /**
       Path of the holder's process id.
       */
      const pidFile = join(
        person,
        'units',
        `${ALERT_UNIT}.pid`,
      );
      try {
        /**
         The holder's process id.
         */
        const pid = Number(await readFile(pidFile, 'utf8',),);
        await rm(pidFile, { force: true, },);
        if (Number.isSafeInteger(pid,)) process.kill(pid, 'SIGKILL',);
      } catch (error) {
        if (!(Error.isError(error,)
          && ('code' in error)
          && ((error.code === 'ENOENT') || (error.code === 'ESRCH')))) {
          throw error;
        }
      }
    },
  };
}

/**
 Runs the program as the drop-in runs it for one backup run.

 @param options - the laid out person, bus address, restarts count and run outcome

 @returns how the program ended and what it wrote to standard error
 */
async function runForRun({
  person,
  address,
  restarts,
  outcome,
}: Readonly<{
  person: string;
  address: string;
  restarts: string;
  outcome: Readonly<{
    result: string;
    exitCode: string;
    exitStatus: string;
  }>;
}>): Promise<{ readonly ending: string; readonly errorOutput: string; }> {
  /**
   The drop-in's command line.
   */
  const command = await dropInCommand();
  /**
   This process's environment.
   */
  const { env, } = process;
  /**
   The running program.
   */
  const child = spawn(
    '/bin/sh',
    [
      '-c',
      command,
    ],
    {
      cwd: join(
        person,
        'home',
      ),
      env: {
        PATH: `${join(
          person,
          'bin',
        )}:${String(env.PATH,)}`,
        HOME: join(
          person,
          'home',
        ),
        XDG_DATA_HOME: join(
          person,
          'data',
        ),
        XDG_CONFIG_HOME: join(
          person,
          'config',
        ),
        XDG_STATE_HOME: join(
          person,
          'state',
        ),
        XDG_RUNTIME_DIR: join(
          person,
          'runtime',
        ),
        DBUS_SESSION_BUS_ADDRESS: address,
        FAKE_UNIT_DIR: join(
          person,
          'units',
        ),
        FAKE_NRESTARTS: restarts,
        SERVICE_RESULT: outcome.result,
        EXIT_CODE: outcome.exitCode,
        EXIT_STATUS: outcome.exitStatus,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both streams read to their end, and the end of the command.
   */
  const [, errorOutput,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    ending: child.signalCode ?? `exit ${String(child.exitCode,)}`,
    errorOutput,
  };
}

/**
 Waits until the recording service has at least one call.

 @param calls - asks the recording service what it recorded

 @returns the calls when at least one arrived

 @throws Error when none arrived within the budget
 */
async function untilOneCall(
  calls: () => Promise<readonly { readonly summary: string; readonly body: string; readonly channel?: string; readonly urgency: number; readonly appName: string; readonly expireTimeout: number; }[]>,
): Promise<readonly { readonly summary: string; readonly body: string; readonly channel?: string; readonly urgency: number; readonly appName: string; readonly expireTimeout: number; }[]> {
  /**
   When the wait ends.
   */
  const deadline = performance.now() + POST_BUDGET_MS;
  /**
   The calls seen last.
   */
  let seen = await calls();
  while ((seen.length === 0) && (performance.now() < deadline)) {
    // oxlint-disable-next-line no-await-in-loop -- each look comes after the pause
    await delay(LOOK_AGAIN_MILLISECONDS,);
    // oxlint-disable-next-line no-await-in-loop -- each look comes after the one before it
    seen = await calls();
  }
  if (seen.length === 0) throw new Error('the holder posted no notification in time',);
  return seen;
}

await describe({
  name: unreadableEntries.name,
  children: [
    it({
      name: 'names each file Kopia could not read and its innermost reason',
      fn: async function namesFiles() {
        expect(unreadableEntries(FAILED_JOURNAL,),).toEqual([
          'secret/master-keys/this-computer.sealed: permission denied',
        ],);
      },
    },),
    it({
      name: 'skips other lines, repeats, and keeps the file name when no reason follows',
      fn: async function skipsNoise() {
        expect(unreadableEntries([
          'Created snapshot with root k and ID i in 0s',
          'Error when processing "a/b.key": unable to open file: permission denied',
          'Error when processing "a/b.key": unable to open file: permission denied',
          'Error when processing "c/d.key":',
          'Error when processing "unterminated',
        ],),).toEqual([
          'a/b.key: permission denied',
          'c/d.key',
        ],);
      },
    },),
    it({
      name: 'names at most five entries of one run',
      fn: async function capsTheList() {
        /**
         Lines naming six distinct files.
         */
        const lines = Array.from(
          { length: 6, },
          function line(_, index,) {
            return `Error when processing "file-${String(index,)}": denied`;
          },
        );
        /**
         Entries read from those lines.
         */
        const entries = unreadableEntries(lines,);
        expect(entries,).toHaveLength(5,);
      },
    },),
  ],
},);

await describe({
  name: composeFailureBody.name,
  children: [
    it({
      name: 'names the files Kopia could not read, says the rest was saved, and names the log',
      fn: async function namesFilesAndSaved() {
        /**
         The body under test.
         */
        const body = composeFailureBody({
          unit: BACKUP_UNIT,
          journalLines: FAILED_JOURNAL,
          outcome: FAILED_RUN,
        },);
        expect(body,).toContain('Kopia could not read these files:',);
        expect(body,).toContain('  secret/master-keys/this-computer.sealed: permission denied',);
        expect(body,).toContain('The rest of the backup was saved: the journal says "Created snapshot".',);
        expect(body,).toContain(`Log: journalctl --user -u ${BACKUP_UNIT} --since today`,);
      },
    },),
    it({
      name: 'says nothing about saved snapshots when Kopia logged none',
      fn: async function nothingSaved() {
        /**
         The body under test.
         */
        const body = composeFailureBody({
          unit: BACKUP_UNIT,
          journalLines: ['Error when processing "a/b.key": permission denied',],
          outcome: FAILED_RUN,
        },);
        expect(body,).not.toContain('The rest of the backup was saved',);
      },
    },),
    it({
      name: 'quotes Kopia\'s own fatal summary when no line names a file',
      fn: async function fatalSummary() {
        /**
         The body under test.
         */
        const body = composeFailureBody({
          unit: BACKUP_UNIT,
          journalLines: [
            'Found 1 fatal error(s) while snapshotting user@baz:/home/user/.config.',
          ],
          outcome: FAILED_RUN,
        },);
        expect(body,).toContain('Found 1 fatal error(s) while snapshotting user@baz:/home/user/.config.',);
      },
    },),
    it({
      name: 'quotes the last lines of a run with neither a file nor a fatal summary',
      fn: async function lastLines() {
        /**
         The body under test.
         */
        const body = composeFailureBody({
          unit: BACKUP_UNIT,
          journalLines: ['first line', 'second line', '', 'repo unreachable',],
          outcome: FAILED_RUN,
        },);
        expect(body,).toContain('Last lines of the failed run:',);
        expect(body,).toContain('repo unreachable',);
      },
    },),
    it({
      name: 'says the run wrote nothing when its journal is empty',
      fn: async function emptyJournal() {
        /**
         The body under test.
         */
        const body = composeFailureBody({
          unit: BACKUP_UNIT,
          journalLines: [],
          outcome: FAILED_RUN,
        },);
        expect(body,).toContain('Exited with exit-code (exited status 1), and the run wrote nothing to its own log.',);
      },
    },),
  ],
},);

await describe({
  name: failureNotification.name,
  children: [
    it({
      name: 'posts critically on the Kopia backup channel and stays up',
      fn: async function notificationSettings() {
        expect(failureNotification('permission denied',),).toMatchObject({
          appName: 'Kopia backup',
          appIcon: 'dialog-error',
          title: 'Kopia backup failed',
          body: 'permission denied',
          urgency: 'critical',
          stays: true,
          channel: {
            name: 'monochromatic-kopia-backup-failed',
            title: 'Kopia backup failed',
            description: 'The Kopia backup of this computer failed',
            icon: 'dialog-error',
            startsWithoutPopUp: false,
          },
        },);
      },
    },),
  ],
},);

await describe({
  name: 'restart reading and holder arguments',
  children: [
    it({
      name: 'starts the holder with no update prompt, no variable expansion, and the notification environment',
      fn: async function holderArgumentsTest() {
        expect(holderArguments({
          unit: BACKUP_UNIT,
          body: 'a body',
          env: {
            HOME: '/home/example',
            DBUS_SESSION_BUS_ADDRESS: 'unix:path=/run/user/1000/bus',
          },
        },),).toEqual([
          '--user',
          '--no-ask-password',
          `--unit=${ALERT_UNIT}`,
          '--collect',
          '--description=Desktop alert for the failed Kopia backup',
          '--expand-environment=no',
          '--setenv=HOME',
          '--setenv=DBUS_SESSION_BUS_ADDRESS',
          process.execPath,
          join(import.meta.dirname, 'kopia-snapshot-all-alert.ts',),
          '--hold',
          BACKUP_UNIT,
          'a body',
        ],);
      },
    },),
  ],
},);

await describe({
  name: 'the Kopia backup alert program on a private bus',
  children: [
    it({
      name: 'a second failure stays silent, the third shows one notice that stays, and a success withdraws it, while a success with none shows nothing',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function thirdFailureAlerts() {
        await using folder = await usingTempDirectory({ prefix: 'kopia-alert-bus-', },);
        /**
         The folder the program runs see as the person's.
         */
        const person = folder.path;
        await layOutPerson(person,);
        await using service = await startRecordingService({ program: recordingService, },);
        await using _cleanup = holderCleanup(person,);
        //region Second failure: no notice yet
        /**
         The program's run for the second failure in a row.
         */
        const secondFailure = await runForRun({
          person,
          address: service.address,
          restarts: '1',
          outcome: FAILED_RUN,
        },);
        expect(secondFailure,).toMatchObject({ ending: 'exit 0', },);
        expect(await service.calls(),).toHaveLength(0,);
        //endregion Second failure: no notice yet

        //region Third failure: one notice appears
        /**
         The program's run for the third failure in a row.
         */
        const thirdFailure = await runForRun({
          person,
          address: service.address,
          restarts: '2',
          outcome: FAILED_RUN,
        },);
        expect(thirdFailure,).toMatchObject({ ending: 'exit 0', },);
        /**
         The one call the third failure's holder posted.
         */
        const calls = await untilOneCall(function callsNow() {
          return service.calls();
        },);
        expect(calls,).toHaveLength(1,);
        expect(calls[0]?.summary,).toBe('Kopia backup failed',);
        expect(calls[0]?.channel,).toBe('monochromatic-kopia-backup-failed',);
        expect(calls[0]?.urgency,).toBe(2,);
        expect(calls[0]?.appName,).toBe('Kopia backup',);
        expect(calls[0]?.expireTimeout,).toBe(0,);
        expect(calls[0]?.body,).toContain('  secret/master-keys/this-computer.sealed: permission denied',);
        expect(calls[0]?.body,).toContain('The rest of the backup was saved',);
        //endregion Third failure: one notice appears

        //region A fourth failure shows nothing more
        /**
         The program's run for a fourth failure while the notice stands.
         */
        const fourthFailure = await runForRun({
          person,
          address: service.address,
          restarts: '3',
          outcome: FAILED_RUN,
        },);
        expect(fourthFailure,).toMatchObject({ ending: 'exit 0', },);
        expect(await service.calls(),).toHaveLength(1,);
        //endregion A fourth failure shows nothing more

        //region A success withdraws the notice
        /**
         The program's run for the clean run after the failures.
         */
        const recovered = await runForRun({
          person,
          address: service.address,
          restarts: '0',
          outcome: CLEAN_RUN,
        },);
        expect(recovered,).toMatchObject({ ending: 'exit 0', },);
        expect(await service.calls(),).toHaveLength(1,);
        expect(await service.closed(),).toEqual([1,],);
        //endregion A success withdraws the notice

        //region A success with no notice shows nothing
        /**
         The program's run for a clean run with no notification up.
         */
        const quiet = await runForRun({
          person,
          address: service.address,
          restarts: '0',
          outcome: CLEAN_RUN,
        },);
        expect(quiet,).toMatchObject({ ending: 'exit 0', },);
        expect(await service.calls(),).toHaveLength(1,);
        expect(await service.closed(),).toEqual([1,],);
        //endregion A success with no notice shows nothing
      },
    },),
  ],
},);
