/**
 What a task's own output must say before a green exit status counts, for the tasks that leave no report to read.

 A Pants task that exits 0 may have run nothing, so each check looks for the words the suite or tool prints when it did
 its work. The lines matched here are the ones cargo-nextest, cargo-ndk with Cargo, Node's test runner and Gradle printed
 for this package's tasks on 2026-12-24.

 @module
 */

//region The words each tool prints

/**
 The two ABIs the app is built for, which Clippy checks one after the other.
 */
export const ANDROID_APP_ABIS: readonly string[] = [
  'arm64-v8a',
  'x86_64',
];

/**
 The words that begin the line a Rust task prints when the restored cached Rust part at its key is already in place and
 the task costs no compile or Clippy check. The app's `BUILD` file prints the same words.
 */
export const RUST_PART_CACHED_LEAD: string = 'RUST PART CACHED:';

/**
 The words after the number of tests in cargo-nextest's summary line.
 */
const NEXTEST_WORDS = ' tests run:';
/**
 What Node's test runner writes before its count of tests: its `spec` reporter and its `tap` reporter.
 */
const NODE_COUNT_LEADS: readonly string[] = [
  'ℹ tests ',
  '# tests ',
];
/**
 The line Gradle prints for the detekt task when it ran it; an up-to-date task adds words after it.
 */
const DETEKT_TASK_LINE = '> Task :detektCheck';

//endregion The words each tool prints

/**
 Whether one ABI's build finished.
 */
type AbiBuild = {
  /**
   The ABI.
   */
  readonly abi: string;
  /**
   Whether Cargo finished its build.
   */
  readonly done: boolean;
};

/**
 What one task left to show that it did its work.
 */
export type AndroidAppEvidence = {
  /**
   Whether the work was done.
   */
  readonly found: boolean;
  /**
   Whether a test failed, which tells a failed suite apart from one that never ran.
   */
  readonly testsFailed: boolean;
  /**
   What to print about it.
   */
  readonly lines: readonly string[];
};

/**
 The word before a position of a line, when it is a whole number above zero.

 @param line - one line

 @param at - where the words after the number start

 @returns the number, or zero

 @example
 ```ts
 numberBefore({ line: '181 tests run: 181 passed', at: 3 }); // 181
 ```
 */
function numberBefore({
  line,
  at,
}: {
  readonly line: string;
  readonly at: number;
},): number {
  /**
   The words before the position.
   */
  const words = line.slice(
    0,
    at,
  )
    .trim()
    .split(' ',);
  /**
   The last of them as a number.
   */
  const count = Number(words.at(-1,) ?? '',);
  return Number.isInteger(count,) && (count > 0) ? count : 0;
}

/**
 Evidence that a Rust task of the app was skipped because the restored cache entry at its key already built or checked
 exactly these inputs.

 @param lines - what the task printed

 @returns the evidence, with `found` false when the task printed no cached-pass line

 @example
 ```ts
 cachedRustPartEvidenceOf(['RUST PART CACHED: //package/music-player/android-app:lint.clippy']).found; // true
 ```
 */
export function cachedRustPartEvidenceOf(lines: readonly string[],): AndroidAppEvidence {
  /**
   The cached-pass line, when the task printed one.
   */
  const cachedLine = lines.find(function isCached(candidate: string,): boolean {
    return candidate.includes(RUST_PART_CACHED_LEAD,);
  },);
  return {
    found: cachedLine !== undefined,
    testsFailed: false,
    lines: cachedLine === undefined ? [] : [cachedLine.trim(),],
  };
}

/**
 Evidence that the Rust host tests ran: nextest's summary with a number of tests.

 @param lines - what the task printed

 @returns whether tests ran, with the summary line

 @example
 ```ts
 nativeTestEvidenceOf(['     Summary [   7.379s] 181 tests run: 181 passed, 0 skipped']).found; // true
 ```
 */
export function nativeTestEvidenceOf(lines: readonly string[],): AndroidAppEvidence {
  /**
   Nextest's summary line.
   */
  const summary = lines.findLast(function isSummary(line: string,): boolean {
    return line.includes(NEXTEST_WORDS,);
  },);
  /**
   How many tests it says ran.
   */
  const tests = summary === undefined ? 0 : numberBefore({
    line: summary,
    at: summary.indexOf(NEXTEST_WORDS,),
  },);
  return {
    found: tests > 0,
    testsFailed: (summary ?? '').includes(' failed',),
    lines: [summary === undefined ? 'cargo-nextest printed no summary, so no Rust test is known to have run' : summary.trim(),],
  };
}

/**
 Evidence that the TypeScript tests of `bin/` ran: the count Node's test runner prints.

 @param lines - what the task printed

 @returns whether tests ran, with each count

 @example
 ```ts
 typeScriptTestEvidenceOf(['ℹ tests 9']).found; // true
 ```
 */
export function typeScriptTestEvidenceOf(lines: readonly string[],): AndroidAppEvidence {
  /**
   How many tests each test file ran.
   */
  const counts = lines.flatMap(function countOf(line: string,): readonly number[] {
    for (const lead of NODE_COUNT_LEADS) {
      /**
       Where the count's lead stands.
       */
      const at = line.indexOf(lead,);
      if (at !== (-1)) return [Number(line.slice(at + lead.length,)
        .trim(),),];
    }
    return [];
  },);
  /**
   How many ran in all.
   */
  const tests = counts.reduce(
    function add(
      sum: number,
      count: number,
    ): number {
      return sum + count;
    },
    0,
  );
  return {
    found: tests > 0,
    testsFailed: false,
    lines: [`${String(tests,)} TypeScript tests ran in ${String(counts.length,)} file(s)`,],
  };
}

/**
 Evidence that Clippy checked both ABIs: cargo-ndk names each ABI it builds, and Cargo says when it finished.

 @param lines - what the task printed

 @returns whether both ABIs finished, with one line per ABI

 @example
 ```ts
 clippyEvidenceOf(['Building arm64-v8a (aarch64-linux-android)', 'Finished \`release\` profile']).found; // false
 ```
 */
export function clippyEvidenceOf(lines: readonly string[],): AndroidAppEvidence {
  /**
   The cached-pass evidence, when the task skipped the check.
   */
  const cached = cachedRustPartEvidenceOf(lines,);
  if (cached.found) return cached;
  /**
   Whether each ABI's build reached Cargo's finishing line before the next ABI started.
   */
  const finished = ANDROID_APP_ABIS.map(function finishedOf(abi: string,): AbiBuild {
    /**
     Where this ABI's build starts.
     */
    const startAt = lines.findIndex(function isStart(line: string,): boolean {
      return line.includes(`Building ${abi} (`,);
    },);
    /**
     The first line after it that ends this build or starts another.
     */
    const end = startAt === (-1) ? undefined : lines.slice(startAt + 1,)
      .find(function endsIt(line: string,): boolean {
        return line.includes('Finished ',) || line.includes('Building ',);
      },);
    return {
      abi,
      done: (end ?? '').includes('Finished ',),
    };
  },);
  return {
    found: finished.every(function isDone(build: AbiBuild,): boolean {
      return build.done;
    },),
    testsFailed: false,
    lines: finished.map(function lineOf(build: AbiBuild,): string {
      return `Clippy ${build.abi}: ${build.done ? 'finished' : 'did not finish'}`;
    },),
  };
}

/**
 Evidence that detekt read the app's sources: Gradle ran its task and said the build succeeded.

 A wrong input folder cannot pass unseen, because detekt ends red for a path that does not exist.

 @param lines - what the task printed

 @returns whether detekt ran

 @example
 ```ts
 detektEvidenceOf(['> Task :detektCheck', 'BUILD SUCCESSFUL in 23s']).found; // true
 ```
 */
export function detektEvidenceOf(lines: readonly string[],): AndroidAppEvidence {
  /**
   Whether Gradle ran the task rather than finding it up to date.
   */
  const ran = lines.some(function isTask(line: string,): boolean {
    return line.endsWith(DETEKT_TASK_LINE,);
  },);
  /**
   Whether the build succeeded.
   */
  const succeeded = lines.some(function isSuccess(line: string,): boolean {
    return line.includes('BUILD SUCCESSFUL',);
  },);
  return {
    found: ran && succeeded,
    testsFailed: false,
    lines: [`detekt: the task ${ran ? 'ran' : 'did not run'}`,],
  };
}
