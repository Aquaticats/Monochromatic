// The one place a finding is appended, said on the watcher's own journal and shown on the screen.
//
// Every reader ends here: the journal's lookback, the live follower, the counter pass, a buffer line and a
// reset verdict. Keeping that in one module is what makes the answers uniform: a finding the log already
// holds is dropped, a finding the log refuses is still said and shown, and a later delivery of it tries the
// append again instead of losing the line.
//
// It is also the one place that decides between the screen and the count, and it asks `screenFor` rather than
// deciding itself. A counted finding is written to the log with its verdict and the reason it was counted,
// and said on the watcher's own journal as a counted symptom: the record is never dropped, and a person who
// asks what the machine saw is told the number.

import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import { SCREEN_COUNTED, } from './constants.ts';
import {
  findingKeys,
} from './pass.ts';
import type { DesktopNotification, } from '@monochromatic-dev/desktop-notification-core/ts';
import { notificationFor, } from './notify.ts';
import {
  screenFor,
  shownAt,
} from './screen.ts';
import { appendJsonLine, } from './state-files.ts';
import type {
  Finding,
  Paths,
} from './types.ts';

/**
 A recorder: it appends a finding, shows it once, and counts the lines that only look like signs.
 */
export type Recorder = {
  /**
   Appends the finding to the matches log and shows it, or drops it as a repeat.
   
   @returns whether this finding is news to this run: false when an earlier pass already recorded the same
   line, which is how the journal's copy and the buffer's copy of one kernel record stay one entry
   */
  readonly record: (
    finding: Finding,
    options?: Readonly<{ notify?: boolean }>
  ) => Promise<boolean>;
  /**
   Says, at the level a person reads, what happened.
   */
  readonly say: (finding: Finding) => void;
  /**
   Counts a line that only looks like a sign.
   */
  readonly countLookalike: (key: string) => void;
  /**
   The lookalikes counted so far, per kind.
   */
  readonly lookalikes: Record<string, number>;
};

/**
 Builds the recorder the watcher and its passes share.
 
 @param paths - where the log lives
 
 @param seen - keys of findings the log already holds, which this run must not append again
 
 @param notify - takes a finding's notification and returns at once, so posting never holds up a record
 
 @param l - the watcher's logger
 
 @returns the recorder

 @example
 ```ts
 const recorder = recorderFor({ paths, seen: new Set(), notify, l, },);
 ```
 */
export function recorderFor({
  paths,
  seen,
  notify,
  l,
}: Readonly<{
  paths: Paths;
  seen: Set<string>;
  notify?: (notification: DesktopNotification) => void;
  l: Logger;
}>): Recorder {
  /**
   The lookalikes counted so far, per kind.
   */
  const lookalikes: Record<string, number> = {};
  /**
   The keys this run has already said and shown, which a later delivery of the same line must not repeat even
   when the append it came with failed.
   */
  const announced = new Set<string>();
  return {
    lookalikes,
    countLookalike(key: string,): void {
      lookalikes[key] = (lookalikes[key] ?? 0) + 1;
      l.debug(`LOOKALIKE ${key}`,);
    },
    say(finding: Finding,): void {
      /**
       What this finding did with the screen, which the line names so a reader of the journal sees it.
       */
      const { screen, } = screenFor(finding,);
      /**
       The tier as a person reads it: the evidence, a symptom, or a symptom that stayed in the count.
       */
      const tier = finding.verdict === 'attested'
        ? 'HARDWARE-EVIDENCE'
        : screen === SCREEN_COUNTED
          ? 'SYMPTOM-COUNTED'
          : 'SYMPTOM';
      /**
       The line as a person reads it: the tier, the kind, and the evidence.
       */
      const line = `${tier} ${finding.kind} ${finding.message}`;
      if (finding.verdict === 'attested') l.warn(line,);
      else l.info(line,);
    },
    async record(
      finding: Finding,
      options = {},
    ): Promise<boolean> {
      /**
       Every key this finding answers to, which the log may already hold one of.
       */
      const keys = findingKeys(finding,);
      /**
       Whether the log already holds this finding.
       */
      const alreadyHeld = keys.some(function isHeld(key,) {
        return seen.has(key,);
      },);
      if (alreadyHeld) return false;
      /**
       Whether this run has already said and shown this finding, which a later delivery of it has not.
       */
      const news = keys.every(function isUnsaid(key,) {
        return !announced.has(key,);
      },);
      for (const key of keys) announced.add(key,);
      /**
       What this finding does with the screen, decided once so the log, the journal line and the screen all
       say the same thing.
       */
      const decision = screenFor(finding,);
      // A log that refuses the append must not end the watch, and it must not lose the line either: the
      // finding is said on the watcher's own journal now, and a later delivery of the same line tries the
      // append again.
      try {
        await appendJsonLine({
          path: paths.matchesLog,
          value: {
            ...finding,
            screen: decision.screen,
            ...(decision.screen === SCREEN_COUNTED ? { screenWhy: decision.why, } : {}),
          },
        },);
        for (const key of keys) seen.add(key,);
      } catch (error) {
        l.error(`RECORD-FAILED ${String(error,)}: this line was not recorded: ${finding.message}`,);
      }
      /**
       The urgency this finding is shown at, or the absence when it is counted and shown to nobody.
       */
      const urgency = shownAt(decision.screen,);
      /**
       Whether the caller wants a news finding shown at all: a lookback's symptom is recorded and not shown.
       */
      if (news
        && (options.notify !== false)
        && urgency.found
        && (notify !== undefined)) {
        notify(notificationFor({
          finding,
          screen: urgency.value,
        },),);
      }
      return news;
    },
  };
}
