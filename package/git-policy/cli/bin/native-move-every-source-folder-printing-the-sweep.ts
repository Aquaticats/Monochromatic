/**
 What one every-folder run prints: every folder it attempted with each file placed or refused, the folders already at
 their targets, the folders the order never names, the folders this crate does not hold, the folders left, and the
 folders the run stopped at.

 The summary's own clauses and the run's status are read here too, so no caller decides by counting lines it printed.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import type { MoveReport, } from './native-source-folder-move.ts';

/**
 One folder this run attempted, with where its files go.
 */
export type AttemptedFolder = {
  /**
   The folder's path under `src/`, as in `lock`.
   */
  readonly folder: string;
  /**
   What the move answered.
   */
  readonly report: MoveReport;
};

/**
 One folder a run records, with the sentence that recorded it.
 */
export type TheStop = {
  /**
   The folder's path under `src/`, as in `lock`.
   */
  readonly folder: string;
  /**
   The sentence the data or the move gave, which the run prints.
   */
  readonly message: string;
};

/**
 One folder a run found already at its target, with how many files the data places for it.
 */
export type AFolderAtItsTarget = {
  /**
   The folder's path under `src/`, as in `lock`.
   */
  readonly folder: string;
  /**
   How many files the data places for the folder.
   */
  readonly files: number;
};

/**
 Prints what the sweep attempted, what it stopped at and what is left.

 @param attempted - every folder this run attempted, with what its move answered

 @param missing - the folders the data names that this crate does not hold

 @param left - the folders no move of this run reached

 @param stops - the folders this run stopped at, which a real run holds one of

 @param refusedFolders - the folders a dry run read and refused

 @param already - the folders a second sweep meets already at their targets

 @param unnamed - the folders standing under the source root that the order never names

 @param dryRun - whether the run wrote nothing

 @example
 ```ts
 printSweep({ attempted, missing, left, stops: [], dryRun: true });
 ```
 */
export function printSweep({
  attempted,
  missing,
  left,
  stops,
  refusedFolders = [],
  already = [],
  unnamed = [],
  dryRun,
}: {
  readonly attempted: readonly AttemptedFolder[];
  readonly missing: readonly string[];
  readonly left: readonly string[];
  readonly stops: readonly TheStop[];
  readonly refusedFolders?: readonly TheStop[];
  readonly already?: readonly AFolderAtItsTarget[];
  readonly unnamed?: readonly string[];
  readonly dryRun: boolean;
},): void {
  console.log(`native-move-every-source-folder: ${dryRun ? 'dry run of' : 'moved'} every folder the data places, in the order the plan's "Move order" gives`,);
  for (const attempt of attempted) printOneAttempt({
    attempt,
    dryRun,
  },);
  for (const atTarget of already) console.log(`already at its target: ${atTarget.folder} (${String(atTarget.files,)} files)`,);
  for (const folder of unnamed) console.log(`UNNAMED ${folder}: the order does not name this folder, and no move visits it`,);
  for (const refused of refusedFolders) console.log(`REFUSED ${refused.folder}: ${refused.message}`,);
  for (const folder of missing) console.log(`not in this crate: '${folder}'`,);
  for (const stop of stops) console.log(`stopped at '${stop.folder}': ${stop.message}`,);
  /**
   The summary's own clauses, each on its own line.
   */
  const clauses: readonly string[] = [
    `folders: ${String(attempted.length,)} ${dryRun ? 'read' : 'moved'},`,
    `${String(refusedFolders.length,)} refused,`,
    `${String(already.length,)} already at their target,`,
    `${String(missing.length,)} not in this crate,`,
    `${String(left.length,)} left${left.length === 0 ? '' : ` (${left.join(', ')})`},`,
    `${String(unnamed.length,)} unnamed`,
  ];
  console.log(clauses.join(' ',),);
  /**
   Every file this run placed, which each attempt's report counts.
   */
  const placed: number = attempted.reduce(
    function counted(
      sum,
      attempt
    ): number {
      return sum
        + attempt.report
          .placements
          .length;
    },
    0,
  );
  /**
   Every file this run refused, which each attempt's report counts.
   */
  const refused: number = attempted.reduce(
    function counted(
      sum,
      attempt
    ): number {
      return sum
        + attempt.report
          .refused
          .length;
    },
    0,
  );
  console.log(`placements: ${String(placed,)} placed, ${String(refused,)} refused`,);
}

/**
 Prints the folders the run stopped at, each with the sentence its refusal gave.

 @param stops - the folders this run stopped at, and one at most

 @example
 ```ts
 printTheStops({ stops: [] });
 ```
 */
export function printTheStops({ stops, }: {
  readonly stops: readonly TheStop[];
},): void {
  for (const stop of stops) {
    console.error(`native-move-every-source-folder: stopped at '${stop.folder}': ${stop.message}`,);
  }
}

/**
 Whether the run failed, which is whether it stopped, refused a folder or left one unnamed.

 @param stops - the folders this run stopped at

 @param refusedFolders - the folders the run refused

 @param unnamed - the folders standing under the source root that the order never names

 @returns whether the run ends with a status that is not 0

 @example
 ```ts
 process.exitCode = theRunFailed({ stops, refusedFolders, unnamed }) ? 1 : 0;
 ```
 */
export function theRunFailed({
  stops,
  refusedFolders,
  unnamed,
}: {
  readonly stops: readonly TheStop[];
  readonly refusedFolders: readonly TheStop[];
  readonly unnamed: readonly string[];
},): boolean {
  return (stops.length > 0) || (refusedFolders.length > 0)
    || (unnamed.length > 0);
}

/**
 Prints one folder's placements, refusals, widenings and commit.

 @param attempt - the folder and what its move answered

 @param dryRun - whether the run wrote nothing

 @example
 ```ts
 printOneAttempt({ attempt, dryRun: true });
 ```
 */
function printOneAttempt({
  attempt,
  dryRun,
}: {
  readonly attempt: AttemptedFolder;
  readonly dryRun: boolean;
},): void {
  /**
   What the move answered for this folder.
   */
  const report: MoveReport = attempt.report;
  /**
   The counts this attempt's own line prints.
   */
  /**
   How many files this folder's move placed.
   */
  const placed: number = report.placements
    .length;
  /**
   How many files this folder's move refused.
   */
  const refused: number = report.refused
    .length;
  console.log(`${dryRun ? 'would move' : 'moved'} ${attempt.folder}: ${String(placed,)} placed, ${String(refused,)} refused`);
  for (const placement of report.placements) console.log(`  ${placement.target} <- ${placement.source} (${placement.rule})`,);
  for (const one of report.refused) console.log(`  REFUSED ${one.message}`,);
  for (const wide of report.widened) console.log(`  widened ${wide.file}:${String(wide.line,)} ${wide.item} to pub(crate): used by ${wide.usedBy} in ${wide.folder}`,);
  /**
   How many lines this folder's move widened, and how many of them stand outside tests.
   */
  const { widening, } = report;
  console.log(`  widened ${String(widening.lines,)} lines, ${String(widening.outsideTests,)} of them outside tests`,);
  console.log(`  widened fields: ${String(widening.fields,)} (an upper bound: a field's users are reached through the value of its type, not by a path)`,);
  if (report.levelTake !== undefined) console.log(`  level take: the source root's own level goes, and ${String(report.levelTake
    .entries,)} entries move up with it`,);
  if (report.commit !== undefined) {
    /**
     The commit this folder's move made.
     */
    const {commit} = report;
    console.log(`  committed ${commit.hash}: ${String(commit.paths
      .length,)} paths`,);
  }
}
