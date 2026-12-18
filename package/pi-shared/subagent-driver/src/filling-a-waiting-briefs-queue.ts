/**
 One run of the command that starts each waiting brief as a place frees, reading the queue, started and level files on every look
 and starting the launcher without waiting for it, so a slow start holds up no other.

 @module
 */

import {
  appendFile,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { env, } from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { failedWaitingBriefStartOf, } from './a-failed-waiting-brief-start.ts';
import { environmentForTheChild, } from './a-round-tool-that-starts-another.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  AT_ONCE,
  FREE_GIB,
  GIB_FOR_A_START,
  LEVEL_FILE_NAME,
  QUEUE_FILE_NAME,
  READINGS_BEFORE_A_START,
  STARTED_FILE_NAME,
  agentsAtWorkLineOf,
  basenameOfFolder,
  clockTextOf,
  emptyQueueLineOf,
  levelOf,
  memoryShortLineOf,
  queueTextWithoutLine,
  startedWaitingBriefLineOf,
  startsGoingLineOf,
  startingWaitingBriefLineOf,
  waitingBriefNotStartedLineOf,
} from './filling-each-place-of-a-waiting-queue.ts';
import { WAITING_BRIEF_FILLER_COMMAND, } from './parse-waiting-brief-filling-options.ts';
import {
  type GoingStart,
  agentsNow,
  cacheTargetNow,
  logFileOf,
  queueLines,
  startWaitingBrief,
} from './reading-and-starting-the-waiting-briefs.ts';

/**
 What one run of the filler works with.
 */
export type WaitingBriefsFilling = {
  /**
   The folder holding `queue.txt`, `started.txt`, `level.txt` and the starts' logs.
   */
  readonly folder: string;

  /**
   The file that starts one waiting brief.
   */
  readonly launcher: string;

  /**
   The program that runs the launcher.
   */
  readonly launcherCommand: string;

  /**
   The words the launcher program takes before the launcher's path.
   */
  readonly wordsBeforeLauncher: readonly string[];

  /**
   How long the run may last, in seconds.
   */
  readonly deadlineSeconds: number;

  /**
   How long the run waits between two looks, in seconds.
   */
  readonly periodSeconds: number;

  /**
   The file whose `c` line says how large ZFS wants its file cache to be.
   */
  readonly arcstatsFile: string;
};

/**
 Writes one line to standard output.

 @param line - the whole line, with its clock when it has one

 @example
 ```ts
 printLine('12:00:00 the queue is empty');
 ```
 */
function printLine(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Runs the filler until its deadline has passed and every start is done.

 @param folder - the folder holding the queue, started and level files

 @param launcher - the file that starts one waiting brief

 @param launcherCommand - the program that runs the launcher

 @param wordsBeforeLauncher - words the program takes before the launcher's path

 @param deadlineSeconds - how long the run may last, in seconds

 @param periodSeconds - how long the run waits between two looks, in seconds

 @param arcstatsFile - the file whose `c` line says how large ZFS wants its file cache to be

 @example
 ```ts
 await fillWaitingBriefs({ folder: '/state', launcher: '/l.ts', launcherCommand: process.execPath, wordsBeforeLauncher: [], deadlineSeconds: 60, periodSeconds: 5, arcstatsFile: '/proc/spl/kstat/zfs/arcstats', },);
 ```
 */
export async function fillWaitingBriefs({
  folder,
  launcher,
  launcherCommand,
  wordsBeforeLauncher,
  deadlineSeconds,
  periodSeconds,
  arcstatsFile,
}: WaitingBriefsFilling,): Promise<void> {
  /**
   The file holding the folders of waiting briefs, in order.
   */
  const queueFile = join(
    folder,
    QUEUE_FILE_NAME,
  );
  /**
   The file a started brief's folder is appended to.
   */
  const startedFile = join(
    folder,
    STARTED_FILE_NAME,
  );
  /**
   The file holding how many agents may run at once.
   */
  const levelFile = join(
    folder,
    LEVEL_FILE_NAME,
  );
  /**
   The environment every launcher gets, with this command named as its starter.
   */
  const childEnvironment = environmentForTheChild({
    command: WAITING_BRIEF_FILLER_COMMAND,
    environment: env,
  },);
  /**
   The clock this run reads its deadline from.
   */
  const deadline = Date.now() + (deadlineSeconds * MILLISECONDS_PER_SECOND);
  /**
   The starts going now, by their queued folder line.
   */
  const going = new Map<string, GoingStart>();
  /**
   The last readings of the ZFS file cache target, in GiB.
   */
  const recent: number[] = [];
  /**
   What the command said last through the deduplicating line printer.
   */
  const said = { value: '', };
  /**
   Writes a holding line unless it is the same as the last one, as the scratch script did so a wait prints once rather than every
   look.

   @param line - the line's words, without its clock

   @example
   ```ts
   say('the queue is empty');
   ```
   */
  function say(line: string,): void {
    if (line === said.value) {
      return;
    }
    said.value = line;
    printLine(`${clockTextOf({ date: new Date(), },)} ${line}`,);
  }
  /* oxlint-disable eslint/no-await-in-loop -- one look at the queue follows another while the deadline runs, which is what
     this command is. See doc/lint/sequential-awaits.md. */
  while ((Date.now() < deadline) || (going.size > 0)) {
    for (const record of Array.from(going.values(),)) {
      /**
       Whether this start's launcher has ended.
       */
      const { value: hasEnded } = record.done;
      if (!hasEnded) {
        continue;
      }
      /**
       How many other starts were still going when this one ended, counted as the scratch script counted them.
       */
      const otherStartsGoing = going.size - 1;
      /**
       What the launcher ended with.
       */
      const output = await record.promise;
      going.delete(record.folder,);
      /**
       Both streams of the launcher, as the log keeps them.
       */
      const combined = `${output.stdout}${output.stderr}`;
      await writeFile(
        logFileOf({
          folder,
          name: record.name,
        },),
        combined,
        'utf8',
      );
      /**
       Why the start failed, or an object naming no reason when it started its brief.
       */
      const ending = failedWaitingBriefStartOf({ output, },);
      /**
       How many seconds the start took.
       */
      const seconds = Math.round((Date.now() - record.startedAt) / MILLISECONDS_PER_SECOND);
      /**
       The line this ended start prints.
       */
      const line = (ending.reason === undefined)
        ? startedWaitingBriefLineOf({
          name: record.name,
          seconds,
          otherStartsGoing,
        },)
        : waitingBriefNotStartedLineOf({
          name: record.name,
          seconds,
          otherStartsGoing,
          reason: ending.reason,
        },);
      printLine(`${clockTextOf({ date: new Date(), },)} ${line}`,);
      said.value = '';
    }
    recent.push(await cacheTargetNow({ arcstatsFile, },),);
    if (recent.length > READINGS_BEFORE_A_START) {
      recent.splice(
        0,
        recent.length - READINGS_BEFORE_A_START,
      );
    }
    /**
     The waiting briefs' folders now.
     */
    const lines = await queueLines({ queueFile, },);
    /**
     Whether this look started a brief, which sends the loop straight to another look as the scratch script did.
     */
    let startedOne = false;
    if ((Date.now() < deadline) && (lines.length > 0)) {
      /**
       The agents that systemd lists as active or activating.
       */
      const agents = await agentsNow();
      /**
       Everything already holding a place: the agents running and the starts going.
       */
      const atWork = new Set([
        ...agents,
        ...Array.from(
          going.values(),
          function nameOfStart(record,) {
            return record.name;
          },
        ),
      ],);
      /**
       How many places are taken now.
       */
      const taken = atWork.size;
      /**
       How many agents the level allows.
       */
      const most = levelOf({
        text: await readFile(
          levelFile,
          'utf8',
        ),
      },);
      /**
       The smallest of the latest cache target readings.
       */
      const room = Math.min(...recent,);
      if (taken >= most) {
        say(agentsAtWorkLineOf({
          level: most,
          waiting: lines.length,
        },),);
      }
      else if (going.size >= AT_ONCE) {
        say(startsGoingLineOf({
          atOnce: AT_ONCE,
          waiting: lines.length,
        },),);
      }
      else if (recent.length >= READINGS_BEFORE_A_START) {
        if ((room - (GIB_FOR_A_START * going.size)) < FREE_GIB) {
          say(memoryShortLineOf({ waiting: lines.length, },),);
        }
        else {
          /**
           The next waiting brief's folder.
           */
          const folderLine = lines[0] ?? '';
          /**
           The queue as it stands now, which may have changed while the last start was going.
           */
          const currentQueue = await readFile(
            queueFile,
            'utf8',
          );
          await writeFile(
            `${queueFile}.new`,
            queueTextWithoutLine({
              text: currentQueue,
              line: folderLine,
            },),
            'utf8',
          );
          await rename(
            `${queueFile}.new`,
            queueFile,
          );
          await appendFile(
            startedFile,
            `${folderLine}\n`,
            'utf8',
          );
          /**
           The brief's name.
           */
          const name = basenameOfFolder({ folder: folderLine, },);
          await writeFile(
            logFileOf({
              folder,
              name,
            },),
            '',
            'utf8',
          );
          going.set(
            folderLine,
            startWaitingBrief({
              folderLine,
              name,
              launcher,
              launcherCommand,
              wordsBeforeLauncher,
              childEnvironment,
            },),
          );
          printLine(`${clockTextOf({ date: new Date(), },)} ${startingWaitingBriefLineOf({
            name,
            count: taken + 1,
            level: most,
            room,
          },)}`,);
          said.value = '';
          startedOne = true;
        }
      }
    }
    else if ((lines.length === 0) && (going.size === 0)) {
      say(emptyQueueLineOf(),);
    }
    if (startedOne) {
      continue;
    }
    await wait(periodSeconds * MILLISECONDS_PER_SECOND,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
