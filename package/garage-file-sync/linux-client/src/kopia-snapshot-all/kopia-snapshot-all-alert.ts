#!/usr/bin/env node
/**
 Posts one desktop notification after the third failed Kopia backup run in a row and
 takes it away when a later run works.

 systemd runs this program from `ExecStopPost=` after every run of
 `kopia-snapshot-all.service`, with `SERVICE_RESULT`, `EXIT_CODE` and `EXIT_STATUS`
 describing the run. systemd counts the failed runs in a row itself, so this program
 keeps no count and no state of its own: `NRestarts` is 2 at the third failed run.

 The notification is posted by a small transient service that holds it with
 `postWithdrawableNotification` until a successful run stops that service, so the
 notice stays as long as the backup keeps failing.

 @module
 */

import {
  postWithdrawableNotification,
  type PostNotificationOptions,
} from '@monochromatic-dev/desktop-notification-core/ts';

import {
  readRunJournal,
  tailLines,
} from '../alert-journal.ts';
import { describeOutcome, } from '../alert-message.ts';
import {
  COMMAND_TIMEOUT_MS,
  runCommand,
} from '../run-command.ts';

/**
 Unit whose runs this program reports.
 */
export const BACKUP_UNIT = 'kopia-snapshot-all.service';

/**
 Transient service that holds the notification until a backup works.
 */
export const ALERT_UNIT = 'kopia-snapshot-all-alert.service';

/**
 `NRestarts` systemd reports while the third run in a row is failing: the two failed
 runs before it were restarts.
 */
export const RESTARTS_AT_THIRD_FAILURE = 2;

/**
 Prefix of a Kopia line that names one entry it could not read.
 */
const UNREADABLE_PREFIX = 'Error when processing "';

/**
 Word that marks Kopia's own summary line of a failed source.
 */
const FATAL_SUMMARY_MARKER = ' fatal error(s) while snapshotting ';

/**
 Text Kopia logs for every source it saved.
 */
const CREATED_SNAPSHOT_MARKER = 'Created snapshot';

/**
 Separator between a Kopia field and its text.
 */
const COLON_SPACE = ': ';

/**
 How many unreadable entries one notification names.
 */
const MAX_UNREADABLE_NAMED = 5;

/**
 How many of the run's last lines a notification quotes when no line names a file.
 */
const SUMMARY_TAIL_LINES = 3;

/**
 Environment variables the transient service needs to reach the person's desktop.
 */
const NOTIFICATION_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'XDG_DATA_HOME',
  'XDG_CONFIG_HOME',
  'XDG_STATE_HOME',
  'XDG_RUNTIME_DIR',
  'DBUS_SESSION_BUS_ADDRESS',
];

/**
 Reads the file and reason out of one Kopia error line.

 @param line - one trimmed journal line

 @returns `<path>: <reason>`, or an empty string when the line names no unreadable entry

 @example
 ```ts
 unreadableEntry('Error when processing "a/b.key": unable to open file: permission denied',);
 // 'a/b.key: permission denied'
 ```
 */
function unreadableEntry(line: string,): string {
  if (!line.startsWith(UNREADABLE_PREFIX,)) return '';
  /**
   Index where the entry name ends, after its closing quote.
   */
  const nameEnd = line.indexOf(
    '"',
    UNREADABLE_PREFIX.length,
  );
  if (nameEnd === (-1)) return '';
  /**
   Entry name Kopia could not read.
   */
  const name = line.slice(
    UNREADABLE_PREFIX.length,
    nameEnd,
  );
  /**
   Text after the entry name, without its colon and space.
   */
  const rest = line.slice(nameEnd + 1,);
  /**
   Text after the entry name and its separator.
   */
  const afterName = rest.startsWith(COLON_SPACE,)
    ? rest.slice(COLON_SPACE.length,)
    : (rest.startsWith(':',) ? rest.slice(1,) : rest);
  /**
   Index of the last colon-space, which starts the innermost reason.
   */
  const reasonAt = afterName.lastIndexOf(COLON_SPACE,);
  /**
   Reason the entry could not be read, or the whole text when it has no separator.
   */
  const reason = (reasonAt === (-1) ? afterName : afterName.slice(reasonAt + COLON_SPACE.length,)).trim();
  if (reason === '') return name;
  return `${name}: ${reason}`;
}

/**
 The distinct entries Kopia could not read in one run.

 @param lines - journal lines of one run

 @returns up to the limit of distinct `<path>: <reason>` lines, in journal order

 @example
 ```ts
 unreadableEntries(['Error when processing "a/b.key": unable to open file: permission denied',],);
 // ['a/b.key: permission denied']
 ```
 */
export function unreadableEntries(lines: readonly string[],): readonly string[] {
  /**
   Distinct entries, in journal order.
   */
  const entries: string[] = [];
  for (const line of lines) {
    /**
     Readable form of this line, empty when it names no entry.
     */
    const entry = unreadableEntry(line,);
    if ((entry !== '') && (!entries.includes(entry,))) entries.push(entry,);
  }
  return entries.slice(
    0,
    MAX_UNREADABLE_NAMED,
  );
}

/**
 Builds the body of the notification for one failed backup run.

 @param input - the failed unit, its outcome and its journal lines

 @returns body lines, the log command last

 @example
 ```ts
 composeFailureBody({ unit: 'kopia-snapshot-all.service', journalLines: [], outcome: { result: 'exit-code', exitCode: 'exited', exitStatus: '1', }, },);
 ```
 */
export function composeFailureBody(
  input: Readonly<{
    readonly unit: string;
    readonly journalLines: readonly string[];
    readonly outcome: {
      readonly result: string;
      readonly exitCode: string;
      readonly exitStatus: string;
    };
  }>,
): string {
  /**
   Body lines, filled in reading order.
   */
  const body: string[] = [];
  /**
   Entries Kopia logged it could not read.
   */
  const unreadable = unreadableEntries(input.journalLines,);
  if (unreadable.length > 0) {
    body.push('Kopia could not read these files:',);
    for (const entry of unreadable) {
      body.push(`  ${entry}`,);
    }
  } else {
    /**
     Kopia's own summary lines for sources it could not finish.
     */
    const summaries = [...new Set(input.journalLines
      .filter(function isFatalSummary(line,) {
        return line.includes(FATAL_SUMMARY_MARKER,);
      },),),];
    if (summaries.length > 0) {
      body.push(...summaries,);
    } else {
      /**
       Last lines of the failed run.
       */
      const tail = tailLines({
        lines: input.journalLines,
        count: SUMMARY_TAIL_LINES,
      },);
      if (tail.length > 0) {
        body.push(
          'Last lines of the failed run:',
          ...tail,
        );
      } else {
        body.push(`Exited with ${describeOutcome(input.outcome,)}, and the run wrote nothing to its own log.`,);
      }
    }
  }
  if (input.journalLines
    .some(function saysSaved(line,) {
      return line.includes(CREATED_SNAPSHOT_MARKER,);
    },)) {
    body.push('The rest of the backup was saved: the journal says "Created snapshot".',);
  }
  body.push(`Log: journalctl --user -u ${input.unit} --since today`,);
  return body.join('\n',);
}

/**
 The notification options for a failed backup run.

 @param body - the body built from the failed run's journal

 @returns the notification, on the Kopia backup channel and staying until withdrawn

 @example
 ```ts
 failureNotification('Kopia could not read these files:\n  a: denied',);
 ```
 */
export function failureNotification(body: string,): PostNotificationOptions {
  return {
    appName: 'Kopia backup',
    appIcon: 'dialog-error',
    title: 'Kopia backup failed',
    body,
    urgency: 'critical',
    stays: true,
    channel: {
      name: 'monochromatic-kopia-backup-failed',
      title: 'Kopia backup failed',
      description: 'The Kopia backup of this computer failed',
      icon: 'dialog-error',
      startsWithoutPopUp: false,
    },
  };
}

/**
 Asks systemd how many times the backup unit restarted.

 @param unit - unit whose `NRestarts` is read

 @returns the restart count, or the reason systemctl could not tell
 */
async function restartsOf(unit: string,): Promise<{
  readonly restarts?: number;
  readonly problem?: string
}> {
  /**
   The `systemctl show` run.
   */
  const result = await runCommand({
    command: 'systemctl',
    args: [
      '--user',
      '--no-ask-password',
      'show',
      unit,
      '--property=NRestarts',
      '--value',
    ],
  },);
  if (result.problem !== undefined) return { problem: result.problem, };
  if (result.exitCode !== 0) return { problem: `systemctl exited ${String(result.exitCode,)}`, };
  /**
   The value printed after trimming its line break.
   */
  const value = Number(result.stdout
    .trim(),);
  return ((!Number.isSafeInteger(value,)) || (value < 0))
    ? { problem: `NRestarts "${result.stdout
      .trim()}" is not a count`, }
    : { restarts: value, };
}

/**
 Whether the transient notification service is active.

 @returns true when systemd reports the alert unit active
 */
async function alertUnitActive(): Promise<boolean> {
  /**
   The `systemctl is-active` run.
   */
  const result = await runCommand({
    command: 'systemctl',
    args: [
      '--user',
      '--no-ask-password',
      'is-active',
      '--quiet',
      ALERT_UNIT,
    ],
  },);
  return (result.problem === undefined) && (result.exitCode === 0);
}

/**
 The arguments for starting the transient notification service.

 @param unit - the failed backup unit to name in the notification

 @param body - the notification body

 @param env - the environment whose notification variables are passed on

 @returns arguments after `systemd-run`

 @example
 ```ts
 holderArguments({ unit: 'kopia-snapshot-all.service', body: 'a body', env: { HOME: '/home/example', }, },);
 ```
 */
export function holderArguments({
  unit,
  body,
  env,
}: Readonly<{
  unit: string;
  body: string;
  env: Readonly<NodeJS.ProcessEnv>;
}>): readonly string[] {
  /**
   Arguments built in option order, with the command last.
   */
  const args: string[] = [
    '--user',
    '--no-ask-password',
    `--unit=${ALERT_UNIT}`,
    '--collect',
    '--description=Desktop alert for the failed Kopia backup',
    '--expand-environment=no',
  ];
  for (const key of NOTIFICATION_ENVIRONMENT_KEYS) {
    if (env[key] !== undefined) args.push(`--setenv=${key}`,);
  }
  args.push(
    process.execPath,
    import.meta.filename,
    '--hold',
    unit,
    body,
  );
  return args;
}

/**
 Starts the transient notification service that posts and holds the notice.

 @param unit - the failed backup unit to name in the notification
 */
async function showFailure(unit: string,): Promise<void> {
  /**
   The failed backup run's own environment values.
   */
  const {
    INVOCATION_ID: invocationId = '',
    SERVICE_RESULT: result = '',
    EXIT_CODE: exitCode = '',
    EXIT_STATUS: exitStatus = '',
  } = process.env;
  /**
   The failed run's own journal lines, or why they could not be read.
   */
  const journal = await readRunJournal({
    unit,
    invocationId,
  },);
  if (journal.problem !== undefined) {
    console.error(`${unit}: could not read the run's journal: ${journal.problem}`,);
  }
  /**
   Body of the notification, built from the failed run's journal.
   */
  const body = composeFailureBody({
    unit,
    journalLines: journal.lines,
    outcome: {
      result,
      exitCode,
      exitStatus,
    },
  },);

  /**
   The `systemd-run` run that starts the temporary holder service.
   */
  const ran = await runCommand({
    command: 'systemd-run',
    args: holderArguments({
      unit,
      body,
      env: process.env,
    },),
  },);
  if ((ran.problem !== undefined) || (ran.exitCode !== 0)) {
    console.error(`could not start ${ALERT_UNIT}: ${ran.problem
      ?? ran.stderr
        .trim()}`,);
  }
}

/**
 Stops the transient notification service so its holder withdraws the notice.
 */
async function withdrawFailure(): Promise<void> {
  if (!(await alertUnitActive())) return;
  /**
   The `systemctl stop` run.
   */
  const result = await runCommand({
    command: 'systemctl',
    args: [
      '--user',
      '--no-ask-password',
      'stop',
      ALERT_UNIT,
    ],
  },);
  if ((result.problem !== undefined) || (result.exitCode !== 0)) {
    console.error(`could not stop ${ALERT_UNIT}: ${result.problem
      ?? result.stderr
        .trim()}`,);
  }
}

/**
 Posts the notice and holds it until systemd stops the service.

 @param body - notification body
 */
async function holdNotification(body: string,): Promise<void> {
  /**
   The notice is held until systemd stops this process with SIGTERM.
   */
  const stopped = Promise.withResolvers<void>();
  /**
   Keeps this process alive while the notice stands.
   */
  const keepAlive = setInterval(
    function keepNotification() { process.hrtime
      .bigint(); },
    COMMAND_TIMEOUT_MS,
  );
  process.once(
    'SIGTERM',
    function stopOnTerm() { clearInterval(keepAlive,);
      stopped.resolve(); },
  );
  /**
   The notice this process posted and withdraws when stopping.
   */
  const notice = await postWithdrawableNotification(failureNotification(body,),);
  await stopped.promise;
  await notice.withdraw();
}

/**
 Handles one run of the backup unit, as systemd's `ExecStopPost=` reports it.

 @param unit - unit whose run ended

 @param env - environment of the `ExecStopPost=` program

 @example
 ```ts
 await handleRun({ unit: 'kopia-snapshot-all.service', env: process.env, },);
 ```
 */
export async function handleRun({
  unit,
  env,
}: Readonly<{
  unit: string;
  env: Readonly<NodeJS.ProcessEnv>;
}>): Promise<void> {
  /**
   The service result systemd reported.
   */
  const result = env.SERVICE_RESULT ?? '';
  if ((result === 'success') && (env.EXIT_CODE === 'exited')
    && (env.EXIT_STATUS === '0')) {
    await withdrawFailure();
    return;
  }
  if ((result === '') || (result === 'success')) return;
  /**
   Failed runs in a row before this one, as systemd counts them.
   */
  const read = await restartsOf(unit,);
  if (read.problem !== undefined) console.error(`${unit}: could not read NRestarts: ${read.problem}`,);
  if ((read.restarts ?? 0) < RESTARTS_AT_THIRD_FAILURE) return;
  if (await alertUnitActive()) return;
  await showFailure(unit,);
}

try {
  /**
   Arguments after the script path.
   */
  const [first = '', , body = '',] = process.argv
    .slice(2,);
  if (first === '--hold') await holdNotification(body,);
  if (first !== '--hold') {
    await handleRun({
      unit: first === '' ? BACKUP_UNIT : first,
      env: process.env,
    },);
  }
} catch (error: unknown) {
  console.error(`kopia-snapshot-all-alert: ${String(error,)}`,);
  process.exitCode = 1;
}
