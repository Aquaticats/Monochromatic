/**
 Runs the closure rule over the selected Rust packages of one matrix leg: families beside each other, the packages of
 one family one after another in a target folder of the family's own.

 Each package's output is buffered while it runs and printed as one `::group::` when it is done, so two packages' lines
 never mix. A package the deadline left unstarted is red and named, and a measured time is reported only when the pool
 ran one package at a time.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

import {
  fetchLockedPackage,
} from './cargo-fetch-locked-package.ts';
import {
  closureRunJudgementOf,
  type ClosureCheckPrinter,
  type ClosureProgramAnswer,
  type ClosureProgramRunner,
} from './ci-push-checks-closure-packages.ts';
import {
  closureFamilyOf,
  closurePackageMillisecondsOf,
  closureShardFoldersOf,
} from './ci-push-checks-closure-shards.ts';
import * as measuredTime from './ci-push-checks-measured-time.ts';
import type { OxlintShard, } from './ci-push-checks-oxlint-shards.ts';
import {
  CRATE_PROGRESS_INTERVAL_MILLISECONDS,
  CRATE_TIME_RAN_OUT_REASON,
  cratesAtOnceOf,
} from './ci-push-checks-rust-crates-at-once.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';

//region Checking the selected packages

/**
 The linter program the job installs before this check runs.
 */
const LINTER_PROGRAM = 'monochromatic-lint';

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 One package's measured time, after the linter ran.
 */
type ClosurePackageMeasurement = {
  readonly milliseconds: number;
  readonly passed: boolean;
};

/**
 Marks a package whose Cargo fetch failed before the linter ran, so it has no measured time.
 */
const NO_MEASUREMENT: unique symbol = Symbol('fetching failed before the closure linter ran',);

/**
 One family of packages the pool checks, one package after another.
 */
type ClosureFamilyItem = {
  readonly family: string;
  readonly folders: readonly string[];
};

/**
 The build variables of a machine with no runner temporary folder.

 @returns no variables, so Cargo keeps the folders the user's other builds use

 @example
 ```ts
 noBuildEnvironment(); // {}
 ```
 */
function noBuildEnvironment(): Readonly<Record<string, string>> {
  return {};
}

/**
 One buffered line of a package's output and the stream it belongs to.
 */
type ClosureBufferedLine = {
  readonly stream: 'out' | 'err';
  readonly line: string;
};

/**
 Prints the linter's own output, so a failing package's details stay in the log.

 @param answer - what the linter printed

 @param print - where standard output goes

 @param printError - where standard error goes

 @example
 ```ts
 sayLinterOutput({ answer, print: say, printError: sayOnStandardError });
 ```
 */
function sayLinterOutput({
  answer,
  print,
  printError,
}: {
  readonly answer: ClosureProgramAnswer;
  readonly print: ClosureCheckPrinter;
  readonly printError: ClosureCheckPrinter;
},): void {
  for (const line of answer.stdout
    .split('\n',)) {
    if (line !== '') print(line,);
  }
  for (const line of answer.stderr
    .split('\n',)) {
    if (line !== '') printError(line,);
  }
}

/**
 Fetches and checks each selected Rust package, families beside each other and the packages of one family one after
 another, and judges every run.

 @param packages - the plan's space-separated package list

 @param shard - the matrix shard whose packages this run checks

 @param cwd - the checkout root

 @param run - what runs Cargo and the linter

 @param buildEnvironmentOf - the variables a family's packages get, such as the family's Cargo target folder

 @param deadline - the moment after which no further package starts, in milliseconds since the epoch

 @param processors - whole processors the machine has, read from the machine at run time

 @param totalMemoryBytes - the machine's memory in bytes, read from the machine at run time

 @param progressIntervalMilliseconds - how often a line names the packages still running

 @param reportMeasuredTime - reports a package's measured time when the pool ran one package at a time

 @param afterFamily - runs after every package of one family finished, such as removing its target folder

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @param onRecord - receives the packages that are red after this run

 @returns 0 when every selected package passed

 @example
 ```ts
 const status = await closureChangedPackages({ packages: 'package/wg/cli-quicker-exempt', shard: { index: 1, total: 1 }, cwd, run, print, printError });
 ```
 */
export async function closureChangedPackages({
  packages,
  shard = {
    index: 1,
    total: 1,
  },
  cwd,
  run,
  buildEnvironmentOf = noBuildEnvironment,
  deadline = Number.POSITIVE_INFINITY,
  processors = availableParallelism(),
  totalMemoryBytes = totalmem(),
  progressIntervalMilliseconds = CRATE_PROGRESS_INTERVAL_MILLISECONDS,
  reportMeasuredTime = measuredTime.reportMeasuredTime,
  afterFamily,
  print = say,
  printError = sayOnStandardError,
  onRecord,
  now = Date.now,
}: {
  readonly packages: string;
  readonly shard?: OxlintShard;
  readonly cwd: string;
  readonly run: ClosureProgramRunner;
  readonly buildEnvironmentOf?: (family: string,) => Readonly<Record<string, string>>;
  readonly deadline?: number;
  readonly processors?: number;
  readonly totalMemoryBytes?: number;
  readonly progressIntervalMilliseconds?: number;
  readonly reportMeasuredTime?: (request: {
    readonly list: string;
    readonly item: string;
    readonly milliseconds: number;
    readonly listedMilliseconds: number;
    readonly passed: boolean;
  },) => void;
  readonly afterFamily?: (family: string,) => Promise<void>;
  readonly print?: ClosureCheckPrinter;
  readonly printError?: ClosureCheckPrinter;
  readonly onRecord?: (request: { readonly redPackages: readonly string[] }) => Promise<void>;
  readonly now?: () => number;
},): Promise<number> {
  /**
   This shard's folders, in their sorted order.
   */
  const folders = closureShardFoldersOf({
    packages,
    shard,
  },);
  // The plan starts this job only for packages to check and never more legs than packages, so an empty leg means the list
  // was lost on the way. Passing it would record that nothing is red.
  if (folders.length === 0) {
    printError('::error::PACKAGES names no Rust package for this shard, so nothing would be checked; the plan step writes the list',);
    return 1;
  }
  print(`Checking ${String(folders.length,)} Rust package(s) with the closure rule: ${folders.join(' ',)}`,);
  /**
   The families this leg checks, each with its folders in sorted order.
   */
  const families = Map.groupBy(
    folders,
    closureFamilyOf,
  );
  /**
   The work items of the pool: one family and its packages in the order they run.
   */
  const familyItems: readonly ClosureFamilyItem[] = [...families.entries(),]
    .map(function familyItem(entry: readonly [
      string,
      readonly string[],
    ],): ClosureFamilyItem {
      /**
       The family name and its folders.
       */
      const [family, familyFolders,] = entry;
      return {
        family,
        folders: familyFolders,
      };
    },);
  /**
   Each folder's position in the shard, for the group title and the reported time.
   */
  const indexOf = new Map<string, number>();
  for (const folder of folders) {
    indexOf.set(
      folder,
      indexOf.size,
    );
  }
  /**
   How many families run at once on this machine.
   */
  const atOnce = cratesAtOnceOf({
    processors,
    totalMemoryBytes,
  },);
  /**
   Packages the check judged red.
   */
  const redPackages: string[] = [];
  /**
   The packages running now, with when each started, so a progress line can name them.
   */
  const running = new Map<string, { readonly startedAt: number; }>();
  /**
   What names the running packages while the pool works.
   */
  const progress = setInterval(
    function nameRunningPackages(): void {
      if (running.size === 0) return;
      /**
       Each running package with the seconds it has run.
       */
      const names = [...running,].map(function named(
        entry: readonly [
          string,
          { readonly startedAt: number; },
        ],
      ): string {
        /**
         The package folder and when it started.
         */
        const [folder, state,] = entry;
        return `${folder} (${String(Math.round((now() - state.startedAt) / MILLISECONDS_PER_SECOND,),)} s)`;
      },);
      print(`packages still running: ${names.join(', ',)}`,);
    },
    progressIntervalMilliseconds,
  );
  /**
   Stops the progress timer when this run ends.
   */
  using _progressCleanup = {
    [Symbol.dispose](): void {
      clearInterval(progress,);
    },
  };

  /**
   Counts one package the deadline left unstarted as red and names it.

   @param folder - the package folder

   @example
   ```ts
   notLookedAt({ folder: 'package/a/core' });
   ```
   */
  function notLookedAt({ folder, }: { readonly folder: string; },): void {
    redPackages.push(folder,);
    printError(`::error::${folder} was not looked at: ${CRATE_TIME_RAN_OUT_REASON}`,);
  }

  /**
   Fetches and checks one package with the closure rule, buffering its output and printing it as one group when done.

   @param folder - the package folder

   @param family - the folder below `package/` that holds the package

   @example
   ```ts
   await checkPackage({ folder: 'package/a/core', family: 'package/a' });
   ```
   */
  async function checkPackage({
    folder,
    family,
  }: {
    readonly folder: string;
    readonly family: string;
  },): Promise<void> {
    if (now() >= deadline) {
      notLookedAt({ folder, },);
      return;
    }
    /**
     When this package's fetch and check started.
     */
    const startedAt = now();
    /**
     This package's buffered output, kept apart from every other package's.
     */
    const buffered: ClosureBufferedLine[] = [];
    /**
     Appends one line to this package's output on standard output.

     @param line - the line's text

     @example
     ```ts
     appendOut('Passed package/a/core');
     ```
     */
    function appendOut(line: string,): void {
      buffered.push({
        stream: 'out',
        line,
      },);
    }
    /**
     Appends one line to this package's output on standard error.

     @param line - the line's text

     @example
     ```ts
     appendErr('::error::package/a/core failed');
     ```
     */
    function appendErr(line: string,): void {
      buffered.push({
        stream: 'err',
        line,
      },);
    }
    /**
     Prints this package's one group, after its run ended whether it passed or failed.

     @example
     ```ts
     flushGroup();
     ```
     */
    function flushGroup(): void {
      print(`::group::${folder}: closure rule (${String((indexOf.get(folder,) ?? 0) + 1,)} of ${String(folders.length,)})`,);
      for (const entry of buffered) {
        if (entry.stream === 'out') print(entry.line,);
        else printError(entry.line,);
      }
      print('::endgroup::',);
    }
    /**
     The family's build variables, such as its Cargo target folder.
     */
    const environment = buildEnvironmentOf(family,);
    /**
     Fetches and checks this package, then closes its group and releases its place.

     @returns what the linter left, or the sentinel when fetching failed first

     @example
     ```ts
     const measurement = await check();
     ```
     */
    async function check(): Promise<ClosurePackageMeasurement | typeof NO_MEASUREMENT> {
      /**
       Closes this package's group and releases its place when the check ends.
       */
      using _packageCleanup = {
        [Symbol.dispose](): void {
          running.delete(folder,);
          flushGroup();
        },
      };
      /**
       What fetching this package's locked Cargo dependencies left.
       */
      const fetched = await fetchLockedPackage({
        folder,
        cwd,
        run,
        environment,
      },);
      if (fetched.status !== 0) {
        redPackages.push(folder,);
        appendErr(`::error::${folder} could not fetch its Cargo dependencies before the closure rule check (status ${String(fetched.status,)}); the package cannot be built`,);
        sayLinterOutput({
          answer: fetched,
          print: appendOut,
          printError: appendErr,
        },);
        return NO_MEASUREMENT;
      }
      /**
       What checking this package with the closure rule left.
       */
      const answer = await run({
        file: LINTER_PROGRAM,
        args: [folder,],
        cwd,
        environment,
      },);
      /**
       This package's red reason and closure warning count.
       */
      const judgement = closureRunJudgementOf({ answer, },);
      if (judgement.problem === '') {
        appendOut(`Passed ${folder}: the closure rule reported ${String(judgement.warnings,)} warning(s) and no error`,);
      }
      else {
        redPackages.push(folder,);
        appendErr(`::error::${folder} failed the closure rule check: ${judgement.problem}`,);
      }
      sayLinterOutput({
        answer,
        print: appendOut,
        printError: appendErr,
      },);
      return {
        milliseconds: now() - startedAt,
        passed: judgement.problem === '',
      };
    }
    running.set(
      folder,
      { startedAt, },
    );
    /**
     What the linter check left for this package.
     */
    const measurement = await check();
    if ((measurement !== NO_MEASUREMENT) && (atOnce === 1)) {
      reportMeasuredTime({
        list: measuredTime.MEASURED_TIME_LISTS
          .closurePackages,
        item: folder,
        milliseconds: measurement.milliseconds,
        listedMilliseconds: closurePackageMillisecondsOf({ folder, },),
        passed: measurement.passed,
      },);
    }
  }

  await runInBoundedPool({
    items: familyItems,
    atOnce,
    run: async function checkOneFamily({
      family,
      folders: familyFolders,
    }: ClosureFamilyItem,) {
      /**
       Removes this family's target folder when its packages are done.
       */
      await using _familyCleanup = {
        async [Symbol.asyncDispose](): Promise<void> {
          if (afterFamily !== undefined) await afterFamily(family,);
        },
      };
      // The packages of one family share one Cargo target folder, so Cargo's lock orders them and they run one after
      // another while other families run beside them.
      /* oxlint-disable eslint/no-await-in-loop -- the packages of one family share a target folder, so their runs are ordered. */
      for (const folder of familyFolders) {
        await checkPackage({
          folder,
          family,
        },);
      }
      /* oxlint-enable eslint/no-await-in-loop */
    },
  },);
  /**
   The packages that are red after this run, ordered and without repeats.
   */
  const red = [...new Set(redPackages,),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  if (onRecord !== undefined) await onRecord({ redPackages: red, },);
  return red.length > 0 ? 1 : 0;
}

//endregion Checking the selected packages
