// Drops recorded reset lines once the previous boot's journal shows that it ended in order.
//
// A reset line is a past judgement of the start that wrote it. When journald returns the previous boot's
// shutdown lines only later, that start may have recorded a reset without a clean shutdown, or a tail it
// could not judge; this answer asks the journal again and stops counting the lines the clean ending
// supersedes.

import {
  RESET_TAIL_FINDING_KINDS,
  SHUTDOWN_TAIL_LINES,
} from './constants.ts';
import type { Found, } from './found.ts';
import {
  readJournal,
  type JournalReader,
} from './journal-reader.ts';
import type {
  Finding,
  Paths,
} from './types.ts';
import { endedCleanly, } from './reset.ts';
import { readBootTail, } from './start-reads.ts';

/**
 Builds a reader that asks this machine's journal, with the program the paths name.

 @param paths - every location, holding the journal program

 @returns a reader that runs that program

 @example
 ```ts
 const reader = journalFor(paths,);
 ```
 */
function journalFor(paths: Paths,): JournalReader {
  return async function readJournalOfPaths(
    args: Parameters<JournalReader>[0],
  ): Promise<Found<number>> {
    return await readJournal({
      ...args,
      program: paths.journalProgram,
    },);
  };
}

/**
 Drops recorded reset lines when the previous boot's journal now shows the clean ending.

 @param findings - the findings recorded since this boot began

 @param journal - the journal reader when a control passes one; otherwise this machine's journal

 @param paths - every location, holding the journal program

 @returns the findings this answer counts, and how many reset lines the clean ending superseded

 @example
 ```ts
 await withoutSupersededResets({ findings, paths, },);
 ```
 */
export async function withoutSupersededResets({
  findings,
  journal,
  paths,
}: Readonly<{
  findings: readonly Finding[];
  journal?: JournalReader;
  paths: Paths;
}>): Promise<Readonly<{
  findings: readonly Finding[];
  supersededResets: number;
}>> {
  /**
   The reset findings among them, which the previous boot's journal may now show were judged from a tail that
   was short or were attested as a reset before a shortened tail was known to be possible.
   */
  const resetFindings = findings.filter(function isResetRecord(finding,) {
    return (finding.source === 'reset')
      && RESET_TAIL_FINDING_KINDS.includes(finding.kind,);
  },);
  if (resetFindings.length === 0) {
    return {
      findings,
      supersededResets: 0,
    };
  }
  /**
   The reader that asks the journal about the previous boot: the caller's in a control, or this machine's.
   */
  const reader: JournalReader = journal ?? journalFor(paths,);
  /**
   The previous boot's tail as the journal returns it now.
   */
  const tail = await readBootTail({
    journal: reader,
    boot: -1,
    lines: SHUTDOWN_TAIL_LINES,
  },);
  if (!endedCleanly(tail,)) {
    return {
      findings,
      supersededResets: 0,
    };
  }
  return {
    findings: findings.filter(function notSuperseded(finding,) {
      return !((finding.source === 'reset')
        && RESET_TAIL_FINDING_KINDS.includes(finding.kind,));
    },),
    supersededResets: resetFindings.length,
  };
}
