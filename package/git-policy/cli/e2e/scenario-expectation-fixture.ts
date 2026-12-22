/**
 Expectations a scenario attaches to its run:
 every attempt exited 0,
 or ended as one of the accepted design's outcomes.

 @module
 */

import {
  changedPaths,
  isAncestor,
  treeBytes,
} from './git-read-fixture.ts';
import type { RunObservation, } from './invariant-model-fixture.ts';
import type { AttemptRecord, } from './ledger-fixture.ts';
import {
  type ScenarioRepository,
  realGit,
} from './repository-fixture.ts';
import {
  amendLandingVerdict,
  isBranchKeptChanging,
} from './scenario-outcome-fixture.ts';

/**
 One expectation of a run.
 */
type Expectations = RunObservation['expectations'];

//region Expectation helpers

/**
 Expectation that every listed attempt exited 0.

 @param name - expectation name

 @param attempts - attempts the accepted design lets land

 @returns expectation record

 @example
 ```ts
 allSucceeded({ name: 'all-commits-succeed', attempts });
 ```
 */
export function allSucceeded({
  name,
  attempts,
}: Readonly<{
  name: string;
  attempts: readonly AttemptRecord[];
}>,): Expectations[number] {
  /**
   Attempts that did not exit 0.
   */
  const failed = attempts.filter(function nonZero(attempt,) {
    return attempt.outcome
      .exitCode
      !== 0;
  },);
  return {
    name,
    holds: failed.length === 0,
    detail: failed.map(function describe(attempt,) {
      /**
       Git explains "nothing to commit" on its standard output, while stderr then holds only the queue notice.
       */
      const standardOutput = attempt.outcome
        .stdout
        .trim()
        .split('\n',)
        .slice(-2,)
        .join(' | ',);
      return `${attempt.label} exited ${String(attempt.outcome
        .exitCode,)}: ${attempt.outcome
          .stderr
          .trim()
          .split('\n',)
          .slice(-2,)
          .join(' | ',)}; stdout: ${standardOutput}`;
    },)
      .join('; ',),
  };
}

/**
 Whether an attempt failed with the finding of a commit whose captured change overlaps what landed before it:
 exit 1, the `concurrent-commit/replay-conflict` core finding, and one of the attempt's own paths named in it.

 @param attempt - finished attempt

 @returns whether the attempt ended as a reported replay conflict

 @example
 ```ts
 isReportedConflict(attempt);
 ```
 */
export function isReportedConflict(attempt: Pick<AttemptRecord, 'outcome' | 'selectedPaths'>,): boolean {
  return (attempt.outcome
    .exitCode
    === 1)
    && attempt.outcome
      .stderr
      .includes('"code":"concurrent-commit/replay-conflict"',)
    && attempt.selectedPaths
      .some(function named(path,) {
        return attempt.outcome
          .stderr
          .includes(path,);
      },);
}

/**
 Whether an attempt ended because commits that landed while it was prepared already hold everything it changes:
 exit 1 and the `concurrent-commit/already-committed` core finding, as native `git commit` says "nothing to commit"
 for a path whose bytes an earlier commit took.

 @param attempt - finished attempt

 @returns whether the attempt ended with nothing left to commit

 @example
 ```ts
 isAlreadyCommitted(attempt);
 ```
 */
export function isAlreadyCommitted(attempt: Pick<AttemptRecord, 'outcome'>,): boolean {
  return (attempt.outcome
    .exitCode
    === 1)
    && attempt.outcome
      .stderr
      .includes('"code":"concurrent-commit/already-committed"',);
}

/**
 Expectation that every listed attempt landed its captured bytes merged onto the branch (exit 0),
 failed as a reported replay conflict,
 found its captured bytes already on the branch,
 or ended after the service's bounded retries, which are the accepted design's outcomes.

 @param name - expectation name

 @param attempts - attempts the accepted design lets land or conflict

 @returns expectation record

 @example
 ```ts
 landedOrConflicted({ name: 'all-commits-succeed', attempts });
 ```
 */
export function landedOrConflicted({
  name,
  attempts,
}: Readonly<{
  name: string;
  attempts: readonly AttemptRecord[];
}>,): Expectations[number] {
  return allSucceeded({
    name,
    attempts: attempts.filter(function neither(attempt,) {
      return ![
        isReportedConflict,
        isAlreadyCommitted,
        isBranchKeptChanging,
      ].some(function matches(outcome,) {
        return outcome(attempt,);
      },);
    },),
  },);
}

/**
 Whether one selected path's landed bytes equal the bytes the amend captured.

 @param captured - captured path bytes, absent for a deletion

 @param landed - landed tree bytes, absent when the tree lacks the path

 @returns whether the landed bytes are exactly the captured bytes
 */
function capturedBytesMatch({
  captured,
  landed,
}: Readonly<{
  captured: Readonly<{ bytes?: Buffer; }>;
  landed: Buffer | 'absent';
}>,): boolean {
  if (captured.bytes === undefined)
    return landed === 'absent';
  return (landed !== 'absent') && landed.equals(captured.bytes,);
}

/**
 Expectation that a successful amend landed as the specification makes it:
 replacing its requested base,
 or as a new commit whose parent descends from it when the branch moved,
 changing only its selected paths and keeping its captured bytes.

 @param repository - scenario repository

 @param amend - finished amend attempt

 @param requestedBase - commit the scenario asked the amend to replace

 @returns expectation record

 @example
 ```ts
 await amendLandedSafely({ repository, amend, requestedBase });
 ```
 */
export async function amendLandedSafely({
  repository,
  amend,
  requestedBase,
}: Readonly<{
  repository: ScenarioRepository;
  amend: AttemptRecord;
  requestedBase: string;
}>,): Promise<Expectations[number]> {
  if (amend.outcome
    .exitCode
    !== 0)
    return {
      name: 'amend-safe',
      holds: true,
      detail: '',
    };
  /**
   Commits whose message carries the amend token, with their parents.
   */
  const listed = await realGit({
    repository,
    args: [
      'log',
      '--branches',
      '--format=%H %P',
      '--fixed-strings',
      `--grep=[${amend.token}]`,
    ],
  },);
  /**
   Commits whose message carries the amend token, each with its parents.
   */
  const commits = listed.split('\n',)
    .map(function trimLine(line,) {
      return line.trim();
    },)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function parseCommit(line,) {
      /**
       Commit ID and parent IDs of one log line.
       */
      const [oid = '', ...parents] = line.split(' ',);
      return {
        oid,
        parents,
      };
    },);
  /**
   The one landed commit carrying the amend token.
   */
  const [landed,] = commits;
  if ((commits.length !== 1) || (landed === undefined)) {
    return {
      name: 'amend-safe',
      holds: false,
      detail: `amend token [${amend.token}] names ${String(commits.length,)} commits on local branches`,
    };
  }
  /**
   Parents of the commit `HEAD` named when the amend was invoked, empty for a root commit.
   */
  const requestedBaseLine = (await realGit({
    repository,
    args: [
      'rev-list',
      '--parents',
      '--max-count=1',
      requestedBase,
    ],
  },)).trim();
  /**
   Parents of the commit `HEAD` named when the amend was invoked.
   */
  const requestedBaseParents = (requestedBaseLine.split('\n',)[0] ?? '')
    .split(' ',)
    .slice(1,)
    .filter(function nonEmpty(parent,) {
      return parent !== '';
    },);
  /**
   Parents of the landed commit.
   */
  const observedParents = landed.parents;
  /**
   First parent of the landed commit, absent for a root commit.
   */
  const [observedParent,] = observedParents;
  /**
   Whether the landed commit has one observed parent.
   */
  const hasSingleParent = (observedParents.length === 1)
    && (observedParent !== undefined);
  /**
   Whether the requested base is an ancestor of the single observed parent.
   */
  const requestedBaseIsAncestorOfParent = hasSingleParent
    ? await isAncestor({
      repository,
      oid: requestedBase,
      ref: observedParent,
    },)
    : false;
  /**
   Paths the landed commit changes against its observed parent.
   */
  const changedAgainstParent = observedParent === undefined
    ? []
    : await changedPaths({
      repository,
      commit: {
        oid: landed.oid,
        parent: observedParent,
        message: '',
      },
    },);
  /**
   Paths the landed commit changes against the commit `HEAD` named at invocation.
   */
  const changedAgainstRequestedBase = await changedPaths({
    repository,
    commit: {
      oid: landed.oid,
      parent: requestedBase,
      message: '',
    },
  },);
  /**
   Landed bytes of each selected path, compared with its captured bytes.
   */
  const selectedPathBytes = await Promise.all(amend.selectedPaths
    .map(async function selectedBytes(path,) {
      /**
       Captured entry for this selected path.
       */
      const captured = amend.captured
        .find(function samePath(entry,) {
          return entry.path === path;
        },);
      if (captured === undefined)
        return {
          path,
          matchesCaptured: false,
        };
      /**
       Landed tree bytes of this selected path.
       */
      const landedBytes = await treeBytes({
        repository,
        commit: landed.oid,
        path,
      },);
      return {
        path,
        matchesCaptured: capturedBytesMatch({
          captured,
          landed: landedBytes,
        },),
      };
    },),);
  /**
   Verdict on the observed landing.
   */
  const verdict = amendLandingVerdict({
    requestedBase,
    observedBase: amend.headBefore,
    requestedBaseParents,
    observedParents: landed.parents,
    selectedPaths: amend.selectedPaths,
    changedAgainstParent,
    changedAgainstRequestedBase,
    requestedBaseIsAncestorOfParent,
    selectedPathBytes,
  },);
  return {
    name: 'amend-safe',
    holds: verdict.holds,
    detail: verdict.detail,
  };
}

//endregion Expectation helpers
