/**
 Prints what the last finished GitHub run of each release check of a crate found red, for whoever prepares its next
 release. It never stops a preparation: every failure to ask GitHub or to read a run's log becomes one plain line.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  defaultLastChecksGithubSeconds,
  lastChecksRequestLimit,
} from './constants.ts';
import {
  createBoundedAsker,
} from './last-check-github-ask.ts';
import {
  type ArtifactReader,
  createGithubReader,
} from './last-check-github-reader.ts';
import {
  findCandidates,
  redNamesOf,
} from './last-check-candidates.ts';
import {
  cancelledLine,
  commitsAfterText,
  greenLine,
  logGoneLine,
  noFinishedLine,
  redLine,
  runLink,
  unreachableLine,
  verdictOf,
} from './last-check-report-lines.ts';
import type {
  Lookup,
} from './lookup.ts';
import type {
  ReleaseCheckSpec,
} from './release-checks.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 Runs one GitHub request to completion.
 */
export type LastCheckRunner = (call: ProgramCall) => Promise<ProgramResult>;

/**
 Counts the commits of the package that came after a commit, up to the release's target commit.
 */
export type CommitsAfterCounter = (input: {
  readonly commit: string;
  readonly target: string;
}) => Promise<Lookup<number>>;

/**
 Find and print the report of every release check of one crate.

 @param checks - the crate's release checks

 @param root - repository root

 @param repo - optional repository

 @param targetCommit - commit whose history counts commits after the check

 @param run - GitHub request runner

 @param readArtifact - reader of an artifact file

 @param countCommitsAfter - counter of commits after a check

 @param print - line printer

 @param timeoutSeconds - time bound for asking GitHub

 @param requestLimit - request bound for asking GitHub

 @example
 ```ts
 await reportLastChecks({ checks, root: '/r', run, readArtifact, countCommitsAfter, print: console.log });
 ```
 */
export async function reportLastChecks({
  checks,
  root,
  repo,
  targetCommit = 'HEAD',
  run,
  readArtifact,
  countCommitsAfter,
  print,
  timeoutSeconds = defaultLastChecksGithubSeconds,
  requestLimit = lastChecksRequestLimit,
}: {
  readonly checks: readonly ReleaseCheckSpec[];
  readonly root: string;
  readonly repo?: string;
  readonly targetCommit?: string;
  readonly run: LastCheckRunner;
  readonly readArtifact: ArtifactReader;
  readonly countCommitsAfter: CommitsAfterCounter;
  readonly print: (line: string) => void;
  readonly timeoutSeconds?: number;
  readonly requestLimit?: number;
}): Promise<void> {
  if (checks.length === 0)
    return;
  /**
   Bounded asker of GitHub, shared by all checks of this report.
   */
  const ask = createBoundedAsker({
    run,
    timeoutSeconds,
    requestLimit,
  });
  /**
   Reads shared by all checks of this report.
   */
  const reader = createGithubReader({
    root,
    ...(repo === undefined ? {} : { repo }),
    ask,
    readArtifact,
  });
  /**
   Print one check's report, never throwing.

   @param check - the check to report
   */
  async function printCheck(check: ReleaseCheckSpec): Promise<void> {
    try {
      /**
       Candidate runs of this check.
       */
      const candidates = await findCandidates({
        reader,
        check,
      });
      if (!candidates.found) {
        print(unreachableLine({
          check,
          reason: candidates.reason,
        }));
        return;
      }
      if (candidates.value
        .length
        === 0) {
        print(noFinishedLine(check));
        return;
      }
      /**
       Newest finished candidate by its creation time.
       */
      const newest = candidates.value
        .reduce(function later(
          one,
          other
        ) {
          /**
           The first candidate's run.
           */
          const { run: oneRun } = one;
          /**
           The second candidate's run.
           */
          const { run: otherRun } = other;
          /**
           When the first run was created.
           */
          const oneTime = Date.parse(oneRun.createdAt);
          /**
           When the second run was created.
           */
          const otherTime = Date.parse(otherRun.createdAt);
          return otherTime > oneTime ? other : one;
        });
      /**
       The newest candidate's run.
       */
      const { run: newestRun } = newest;
      /**
       The commit the run looked at.
       */
      const {
        headSha,
        createdAt: checkedAt,
      } = newestRun;
      /**
       How many commits of the crate came after the checked commit.
       */
      const count = await countCommitsAfter({
        commit: headSha,
        target: targetCommit,
      });
      /**
       The details both the usual and the cancelled line carry.
       */
      const details = `commit ${headSha} at ${checkedAt}, ${commitsAfterText(count)}`;
      /**
       Link GitHub gives the run.
       */
      const link = runLink({
        candidate: newest,
        ...(repo === undefined ? {} : { repo }),
      });
      /**
       What this run says about the check.
       */
      const verdict = verdictOf(newest);
      if (verdict === 'cancelled') {
        print(cancelledLine({
          check,
          link,
          details,
        }));
        return;
      }
      if (verdict === 'green') {
        print(greenLine({
          check,
          link,
          details,
        }));
        return;
      }
      /**
       Names from the check's log sources, or why one log is gone.
       */
      const names = await redNamesOf({
        reader,
        check,
        candidate: newest,
      });
      if (!names.found) {
        print(logGoneLine({
          check,
          link,
          details,
          reason: names.reason,
        }));
        return;
      }
      /**
       The red names read from the sources.
       */
      const { value: redNames } = names;
      /**
       The red test names.
       */
      const redTests = redNames.tests;
      /**
       The red stage names.
       */
      const redStages = redNames.stages;
      print(redLine({
        check,
        link,
        details,
        tests: redTests,
        stages: redStages,
      }));
    }
    catch (error) {
      print(unreachableLine({
        check,
        reason: caughtValueText(error),
      }));
    }
  }
  for (const check of checks) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- checks print in declared order and share one GitHub request bound.
    await printCheck(check);
  }
}
