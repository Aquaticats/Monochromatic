/**
 The stages one rented gate's log and samples show, each read from the line that ends it.

 The gate prints its own progress, so the file says where each phase of it started and stopped:

 - `podman build` prints one `STEP n/m: ...` line per instruction and one `COMMIT <image>` line when an image is written,
   and the gate builds two images, the derived base and the test image that holds the compile;
 - the gate prints the name of each container before it starts it, and the sampler records which containers `podman ps`
   names once a second, so a container's life is the first and last sample that named it;
 - the gate's unit writes its own exit status as its log's last line
   (`bin/native-gate-unit.ts`, `gateExitStatusMarker`).

 A stage a file cannot show is absent rather than guessed: a machine that already held the derived base prints no commit
 for it, so such a run has no image-build stage, and a log that ends before its test image's commit has no compile stage.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import type {
  MachineSample,
  TimedLine,
} from './native-rented-gate-log-lines.ts';
import { GATE_END_MARK, } from './native-rented-gate-script.ts';

//region What a reader gets

/**
 One stage of a run, as its start, its end and its length.
 */
export type StageSpan = {
  /**
   The machine's clock at the stage's first moment, in milliseconds.
   */
  readonly startMilliseconds: number;
  /**
   The machine's clock at the stage's last moment, in milliseconds.
   */
  readonly endMilliseconds: number;
  /**
   The stage's own length in seconds, at two decimal places.
   */
  readonly seconds: number;
};

/**
 The stages one gate log and one samples file show, each absent when the file that shows it does not.

 The two container stages overlap in time, because the gate starts Clippy beside the suite, so a caller adds neither to
 the others.
 */
export type GateStages = {
  /**
   The machine's clock at the gate's first line.
   */
  readonly startMilliseconds?: number;
  /**
   The machine's clock at the gate's own end line, absent when the log holds none.
   */
  readonly endMilliseconds?: number;
  /**
   The derived base image's build, absent when the machine already held one.
   */
  readonly imageBuild?: StageSpan;
  /**
   The test image's build, which holds the compile, absent when the log holds no commit for it.
   */
  readonly compile?: StageSpan;
  /**
   The suite's container, as the sampler saw it, absent when no sample named it.
   */
  readonly suite?: StageSpan;
  /**
   Clippy's container, as the sampler saw it, absent when no sample named it.
   */
  readonly clippy?: StageSpan;
};

//endregion What a reader gets

//region The lines a stage is read from

/**
 The line that ends a `podman build` of one image, which names the image it wrote.
 */
const COMMIT_MARK = 'COMMIT ';

/**
 The prefix of every build step line, which is a build's first line and its boundary with the next build.
 */
const STEP_MARK = 'STEP ';

/**
 The repository of the derived base image, which `bin/native-test-base.ts` builds first.
 */
const DERIVED_BASE_REPOSITORY = 'localhost/git-policy-native-test-base:';

/**
 The repository of the test image, which holds the compile.
 */
const TEST_IMAGE_REPOSITORY = 'localhost/git-policy-native-test:';

/**
 The suffix the gate gives its suite container's name.
 */
const SUITE_CONTAINER_SUFFIX = '-suite';

/**
 The suffix the gate gives Clippy's container's name.
 */
const CLIPPY_CONTAINER_SUFFIX = '-clippy';

/**
 Milliseconds in one second, which is the unit a stage's length is reported in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The number of hundredths a length is rounded to, so a printed length is a real reading rather than a display.
 */
const HUNDREDTHS = 100;

//endregion The lines a stage is read from

//region Reading the stages

/**
 The length of the span between two clocks, in seconds.

 @param startMilliseconds - the span's first moment

 @param endMilliseconds - the span's last moment

 @returns the span, its length rounded to hundredths of a second

 @example
 ```ts
 spanOf({ startMilliseconds: 1_000, endMilliseconds: 61_000 }); // { startMilliseconds: 1000, endMilliseconds: 61000, seconds: 60 }
 ```
 */
function spanOf({
  startMilliseconds,
  endMilliseconds,
}: {
  readonly startMilliseconds: number;
  readonly endMilliseconds: number;
},): StageSpan {
  return {
    startMilliseconds,
    endMilliseconds,
    seconds: Math.round((endMilliseconds - startMilliseconds) / MILLISECONDS_PER_SECOND * HUNDREDTHS,) / HUNDREDTHS,
  };
}

/**
 Where a line with one marker stands, in the order the machine wrote the lines.

 @param lines - the log's lines

 @param marker - the text the line begins with

 @param after - the index to search from, which is the whole log when it is absent

 @returns the index of the first line at or after that index which begins with the marker, absent when none does

 @example
 ```ts
 lineIndexOf({ lines, marker: 'STEP ', after: 0 });
 ```
 */
function lineIndexOf({
  lines,
  marker,
  after = 0,
}: {
  readonly lines: readonly TimedLine[];
  readonly marker: string;
  readonly after?: number;
},): number | undefined {
  /**
   Where the search stopped, which is one place past the last line for a marker nothing holds.
   */
  const at = lines.findIndex(function begins(
    line: TimedLine,
    index: number,
  ): boolean {
    return (index >= after) && line.text.startsWith(marker,);
  },);
  return at === (-1) ? undefined : at;
}

/**
 The first and last moment one container is named by a sample, which is the container's life as the sampler saw it.

 @param samples - every sample of the machine's file, in order

 @param suffix - the end of the container's own name, such as `-suite`

 @returns the container's life, absent when no sample named it

 @example
 ```ts
 containerSpanOf({ samples, suffix: '-suite' });
 ```
 */
function containerSpanOf({
  samples,
  suffix,
}: {
  readonly samples: readonly MachineSample[];
  readonly suffix: string;
},): StageSpan | undefined {
  /**
   Every sample that named a container whose name ends with the suffix, in order.
   */
  const named = samples.filter(function names(sample: MachineSample,): boolean {
    return sample.containers.some(function ends(name: string,): boolean {
      return name.endsWith(suffix,);
    },);
  },);
  /**
   The first and the last of them, which are the container's start and its end.
   */
  const first = named[0];
  const last = named.at(-1,);
  if ((first === undefined) || (last === undefined))
    return undefined;
  return spanOf({
    startMilliseconds: first.atMilliseconds,
    endMilliseconds: last.atMilliseconds,
  },);
}

/**
 The image build, the compile, the suite and Clippy as one gate log and one samples file show them.

 The build stages are read from the lines `podman build` prints for the two images the gate builds: a commit of the
 derived base's repository ends the first stage, and the first step line after it begins the second, which the test
 image's own commit ends. A machine that already held the derived base prints no such commit, so its log shows no
 image-build stage, and the compile is read from the gate's first step line.

 @param lines - every timestamped line of the gate's log

 @param samples - every sample of the machine's samples file

 @returns each stage the two files show

 @example
 ```ts
 const stages = gateStagesOf({ lines: timedLinesOf({ text }), samples: machineSamplesOf({ text: sampleText }) });
 ```
 */
export function gateStagesOf({
  lines,
  samples,
}: {
  readonly lines: readonly TimedLine[];
  readonly samples: readonly MachineSample[];
},): GateStages {
  /**
   The gate's first line, which is the first line this reader can place on the machine's clock.
   */
  const first = lines[0];
  /**
   Where the gate answered, which is the line its own script stamped after it ran; the checks' lines follow it, so the
   gate's end is never the file's last line.
   */
  const gateEnd = lines.find(function ended(line: TimedLine,): boolean {
    return line.text.startsWith(GATE_END_MARK,);
  },);
  /**
   Where the derived base's build ended, which is no place at all when the machine held one already.
   */
  const baseCommit = lineIndexOf({
    lines,
    marker: `${COMMIT_MARK}${DERIVED_BASE_REPOSITORY}`,
  },);
  /**
   Where the test image's build ended, which is where the compile ended.
   */
  const testCommit = lineIndexOf({
    lines,
    marker: `${COMMIT_MARK}${TEST_IMAGE_REPOSITORY}`,
  },);
  /**
   Where the derived base's build began: the first step line of all.
   */
  const baseStart = lineIndexOf({
    lines,
    marker: STEP_MARK,
  },);
  /**
   Where the test image's build began: the first step line after the derived base's commit, or the first one of all
   when no derived base was built.
   */
  const compileStart = lineIndexOf({
    lines,
    marker: STEP_MARK,
    after: baseCommit === undefined ? 0 : baseCommit,
  },);
  /**
   The derived base's build, which needs both of its ends.
   */
  const baseStartLine = baseStart === undefined ? undefined : lines[baseStart];
  const baseCommitLine = baseCommit === undefined ? undefined : lines[baseCommit];
  const compileStartLine = compileStart === undefined ? undefined : lines[compileStart];
  const testCommitLine = testCommit === undefined ? undefined : lines[testCommit];
  const imageBuild = ((baseStartLine === undefined) || (baseCommitLine === undefined) || (compileStartLine === undefined))
    ? undefined
    : spanOf({
      startMilliseconds: baseStartLine.atMilliseconds,
      endMilliseconds: baseCommitLine.atMilliseconds,
    },);
  /**
   The test image's build, from its first step line to the commit that ends it.
   */
  const compile = ((compileStartLine === undefined) || (testCommitLine === undefined))
    ? undefined
    : spanOf({
      startMilliseconds: compileStartLine.atMilliseconds,
      endMilliseconds: testCommitLine.atMilliseconds,
    },);
  /**
   The suite's container, as the sampler saw it.
   */
  const suite = containerSpanOf({
    samples,
    suffix: SUITE_CONTAINER_SUFFIX,
  },);
  /**
   Clippy's container, as the sampler saw it.
   */
  const clippy = containerSpanOf({
    samples,
    suffix: CLIPPY_CONTAINER_SUFFIX,
  },);
  return {
    ...(first && { startMilliseconds: first.atMilliseconds }),
    ...(gateEnd && { endMilliseconds: gateEnd.atMilliseconds }),
    ...(imageBuild && { imageBuild }),
    ...(compile && { compile }),
    ...(suite && { suite }),
    ...(clippy && { clippy }),
  };
}

/**
 The highest memory one machine's samples report in use, in MiB.

 @param samples - every sample of the machine's file

 @returns the highest reading, absent when no sample held one

 @example
 ```ts
 highestMemoryMibOf({ samples }); // 6043
 ```
 */
export function highestMemoryMibOf({ samples, }: { readonly samples: readonly MachineSample[]; },): number | undefined {
  /**
   Every reading the samples hold.
   */
  const readings = samples.map(function used(sample: MachineSample,): number | undefined {
    return sample.usedMib;
  },)
    .filter(function held(reading: number | undefined,): reading is number {
      return reading !== undefined;
    },);
  const first = readings[0];
  if (first === undefined)
    return undefined;
  return readings.reduce(function highest(
    high: number,
    reading: number,
  ): number {
    return Math.max(
      high,
      reading,
    );
  },);
}

//endregion Reading the stages
