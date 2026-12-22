/**
 The stages one rented gate's log and samples show, each read from the line that ends it.

 The gate prints its own progress, so the file says where each phase of it started and stopped:

 - `podman build` prints one `STEP n/m: ...` line per instruction and one `COMMIT <image>` line when an image is written,
   and the gate builds two images, the derived base and the test image that holds the compile;
 - the gate prints the name of each container before it starts it, and the sampler records which containers `podman ps`
   names once a second, so a container's life is the first and last sample that named it;
 - the gate's script stamps one line into the log when its own program has answered, which is the gate's end even though
   the checks' lines follow it.

 A stage a file cannot show is absent rather than guessed: a machine that already held the derived base prints no commit
 for it, so such a run has no image-build stage, and a log that ends before its test image's commit has no compile stage.
 An absent answer is its own shape here rather than a nullish one, because this repository models absence without nullish
 unions.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import type {
  MachineSample,
  TimedLine,
} from './native-rented-gate-log-lines.ts';
import {
  GATE_END_MARK,
} from './native-rented-gate-script.ts';
import {
  secondsRounded,
} from './native-rented-gate-step.ts';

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

/**
 The highest memory one machine's samples report, present only when a sample held a reading.
 */
export type MemoryPeak = {
  /**
   Marks a file whose samples held a reading of memory in use.
   */
  readonly found: true;
  /**
   The highest reading, in MiB in use.
   */
  readonly peakMib: number;
} | {
  /**
   Marks a file whose samples held no reading at all.
   */
  readonly found: false;
};

/**
 Where one marker stands in a log, or that no line holds it.
 */
type LinePosition = {
  /**
   Marks a line the marker was found on.
   */
  readonly kind: 'found';
  /**
   The line itself, with its own clock.
   */
  readonly line: TimedLine;
} | {
  /**
   Marks a log no line of which holds the marker.
   */
  readonly kind: 'absent';
};

/**
 One container's life, or that no sample named the container.
 */
type ContainerLife = {
  /**
   Marks a container the sampler saw.
   */
  readonly kind: 'seen';
  /**
   The container's first and last moment.
   */
  readonly span: StageSpan;
} | {
  /**
   Marks a container no sample named.
   */
  readonly kind: 'unseen';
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
 The repository of the derived base image, which `package/test-container/core/src/native-test-base.ts` builds first.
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

//endregion The lines a stage is read from

//region Reading the stages

/**
 The length of the span between two clocks, in seconds.

 @param startMilliseconds - the span's first moment

 @param endMilliseconds - the span's last moment

 @returns the span, its length rounded to hundredths of a second

 @example
 ```ts
 spanOf({ startMilliseconds: 1_000, endMilliseconds: 61_000 });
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
    seconds: secondsRounded({ milliseconds: endMilliseconds - startMilliseconds, }),
  };
}

/**
 Where a line with one marker stands, in the order the machine wrote the lines.

 @param lines - the log's lines

 @param marker - the text the line begins with

 @param after - the line to search from, which is the whole log when it is absent

 @returns the position of the first line at or after that index which begins with the marker, or that none does

 @example
 ```ts
 lineIndexOf({ lines, marker: 'STEP ', after: 0 });
 ```
 */
function lineIndexOf({
  lines,
  marker,
  after,
}: {
  readonly lines: readonly TimedLine[];
  readonly marker: string;
  readonly after?: TimedLine;
},): LinePosition {
  /**
   Where the search stopped, which is one place past the last line for a marker nothing holds.
   */
  const at = lines.findIndex(function begins(line: TimedLine,): boolean {
    /**
     The line's own text, which is what a marker is looked for in.
     */
    const { text, } = line;
    if ((after !== undefined) && (line.atMilliseconds < after.atMilliseconds))
      return false;
    return text.startsWith(marker,);
  },);
  if (at === (-1))
    return { kind: 'absent', };
  /**
   The line the marker was found on, read at the place the search stopped.
   */
  const line = lines.at(at,);
  if (line === undefined)
    return { kind: 'absent', };
  return {
    kind: 'found',
    line,
  };
}

/**
 One stage's span, or that the lines it needs are not all in the log.
 */
type ShownSpan = {
  /**
   Marks a span both of its lines bound.
   */
  readonly kind: 'shown';
  /**
   The span itself.
   */
  readonly span: StageSpan;
} | {
  /**
   Marks a span the log cannot show.
   */
  readonly kind: 'absent';
};

/**
 One stage's span between two lines, which exists only when both of them stand in the log.

 @param start - where the stage's first line stands

 @param end - where the stage's last line stands

 @returns the span, or that the log cannot show it

 @example
 ```ts
 spanOfPositions({ start: baseStart, end: baseCommit });
 ```
 */
function spanOfPositions({
  start,
  end,
}: {
  readonly start: LinePosition;
  readonly end: LinePosition;
},): ShownSpan {
  if ((start.kind === 'absent') || (end.kind === 'absent'))
    return { kind: 'absent', };
  /**
   The start line, whose own clock is where the span begins.
   */
  const startLine = start.line;
  /**
   The end line, whose own clock is where the span ends.
   */
  const endLine = end.line;
  return {
    kind: 'shown',
    span: spanOf({
      startMilliseconds: startLine.atMilliseconds,
      endMilliseconds: endLine.atMilliseconds,
    },),
  };
}

/**
 The first and last moment one container is named by a sample, which is the container's life as the sampler saw it.

 The name is looked for anywhere in a sample's own names rather than at their end: a control group's name is
 `libpod-<id>.scope` and a container's is `gpc-gate-<run>-<role>`, so the name this reads is the one inside the parenthesised
 control group a `podman ps` name carries, which ends the whole name.

 @param samples - every sample of the machine's file, in order

 @param suffix - the end of the container's own name, such as `-suite`

 @returns the container's life, or that no sample named it

 @example
 ```ts
 containerLifeOf({ samples, suffix: '-suite' });
 ```
 */
function containerLifeOf({
  samples,
  suffix,
}: {
  readonly samples: readonly MachineSample[];
  readonly suffix: string;
},): ContainerLife {
  /**
   Every sample that named a container whose name ends with the suffix, in order.
   */
  const named = samples.filter(function namesTheRole(sample: MachineSample,): boolean {
    /**
     The containers this sample named.
     */
    const { containers, } = sample;
    /**
     Whether this sample named a container whose name holds the role's own end.
     */
    const namesIt = containers.some(function names(name: string,): boolean {
      return name.includes(suffix,);
    },);
    return namesIt;
  },);
  /**
   The first of them, which is the container's start.
   */
  const [first,] = named;
  /**
   The last of them, which is the container's end.
   */
  const last = named.at(-1,);
  if ((first === undefined) || (last === undefined))
    return { kind: 'unseen', };
  return {
    kind: 'seen',
    span: spanOf({
      startMilliseconds: first.atMilliseconds,
      endMilliseconds: last.atMilliseconds,
    },),
  };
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
  const [first,] = lines;
  /**
   The line the gate's script stamped after its own program answered, which is where the gate ended.
   */
  const gateEnd = lines.find(function ended(line: TimedLine,): boolean {
    /**
     The line's own text, which is what the stamp is looked for in.
     */
    const { text, } = line;
    /**
     Whether this line is the stamp the gate's script wrote after its program answered.
     */
    const endedTheGate = text.startsWith(GATE_END_MARK,);
    return endedTheGate;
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
   Where the derived base's build began, which is the first step line of all.
   */
  const baseStart = lineIndexOf({
    lines,
    marker: STEP_MARK,
  },);
  /**
   Where the test image's build began, which is the first step line after the derived base's commit.
   */
  const compileStart = lineIndexOf({
    lines,
    marker: STEP_MARK,
    ...(baseCommit.kind === 'found' ? { after: baseCommit.line, } : {}),
  },);
  /**
   The derived base's build, which exists only when the log shows its first step, its commit and the first step of the
   build after it; a machine that already held the base has none of the three.
   */
  const imageBuild = spanOfPositions({
    start: baseStart,
    end: baseCommit,
  },);
  /**
   The test image's build, from its first step line to the commit that ends it.
   */
  const compile = spanOfPositions({
    start: compileStart,
    end: testCommit,
  },);
  /**
   The suite's container, as the sampler saw it.
   */
  const suite = containerLifeOf({
    samples,
    suffix: SUITE_CONTAINER_SUFFIX,
  },);
  /**
   Clippy's container, as the sampler saw it.
   */
  const clippy = containerLifeOf({
    samples,
    suffix: CLIPPY_CONTAINER_SUFFIX,
  },);
  return {
    ...(first && { startMilliseconds: first.atMilliseconds }),
    ...(gateEnd && { endMilliseconds: gateEnd.atMilliseconds }),
    ...(imageBuild.kind === 'shown' ? { imageBuild: imageBuild.span, } : {}),
    ...(compile.kind === 'shown' ? { compile: compile.span, } : {}),
    ...(suite.kind === 'seen' ? { suite: suite.span, } : {}),
    ...(clippy.kind === 'seen' ? { clippy: clippy.span, } : {}),
  };
}

/**
 The highest memory one machine's samples report in use, in MiB.

 @param samples - every sample of the machine's file

 @returns the highest reading, or that no sample held one

 @example
 ```ts
 highestMemoryMibOf({ samples }); // { found: true, peakMib: 6043 }
 ```
 */
export function highestMemoryMibOf({ samples, }: { readonly samples: readonly MachineSample[]; },): MemoryPeak {
  /**
   Every reading the samples hold, in the order the machine wrote them.
   */
  const readings = samples.map(function used(sample: MachineSample,): number {
    /**
     The reading this sample holds, which is `-1` for one that could not read the machine's memory.
     */
    const { usedMib, } = sample;
    return usedMib ?? (-1);
  },)
    .filter(function held(reading: number,): boolean {
      return reading >= 0;
    },);
  /**
   The first reading, which is none at all for a file whose samples held none.
   */
  const [first,] = readings;
  if (first === undefined)
    return { found: false, };
  return {
    found: true,
    peakMib: readings.reduce(function highest(
      high: number,
      reading: number,
    ): number {
      return Math.max(
        high,
        reading,
      );
    },),
  };
}

//endregion Reading the stages
