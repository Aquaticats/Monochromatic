/**
 Time to check a Containerfile and to name a base image after its build inputs grows with their text, not with its
 square.

 A caller hands in the Containerfile text and the build arguments text a base image build is given, whose length it
 does not choose: the gate's build arguments carry whole files. Each timing checks one text at two sizes in turns on
 this thread's processor time and checks the ratio of the two, never an absolute time. Work in proportion to the text
 measures near 2 and work in proportion to its square near 4. No container is built or started.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  baseImageInstructions,
  containerfileBaseProblem,
  NO_PROBLEM,
} from './native-fuzz-base-image.ts';
import { testBaseTag, } from './native-test-base-the-base-image.ts';

//region Bound

/**
 Time ratio per doubling that separates the two growths for the Containerfile check. The bound is one and a half
 times the highest ratio measured on unchanged code, rounded up to a half: five Google Cloud runs on 2026-12-25 on an
 n4-standard-2 (2 vCPUs, 8 GiB) measured 1.95 to 2.12.
 */
const CONTAINERFILE_MAX_GROWTH_PER_DOUBLING = 3.5;

/**
 Time ratio per doubling that separates the two growths for naming the base image. The bound is one and a half times
 the highest ratio measured on unchanged code, rounded up to a half: the same five Google Cloud runs measured 2.47 to
 2.93.
 */
const TAG_MAX_GROWTH_PER_DOUBLING = 4.5;

/**
 Lines the smaller timed Containerfile holds, after its base instructions.
 */
const CONTAINERFILE_LINE_COUNT = 20_000;

/**
 Lines the smaller timed build arguments text holds.
 */
const BUILD_ARGUMENT_LINE_COUNT = 200_000;

/**
 Image repository the timed tag is named under.
 */
const FIXTURE_REPOSITORY = 'localhost/fixture-base';

/**
 Made-up image identifier standing in for a pulled image's ID: the tag keeps its first twelve characters.
 */
const FIXTURE_IMAGE_ID = 'fixtureimage';

//endregion Bound

/**
 One line of a Containerfile that neither names a base nor holds a digest nor a bare image ID.

 @param lineNumber - Position of the line after the base instructions

 @returns Instruction line
 */
function instructionLineOf(lineNumber: number,): string {
  return `RUN echo building-step-${String(lineNumber,)}`;
}

/**
 One line of a build argument's text, as the lock file and the download program the gate base is given carry.

 @param lineNumber - Position of the line

 @returns Argument text line
 */
function argumentLineOf(lineNumber: number,): string {
  return `argument line ${String(lineNumber,)} holds its text`;
}

/**
 Builds a Containerfile that names its base through the resolver's argument and holds the requested number of further
 instructions.

 @param lineCount - Instruction lines after the base instructions

 @returns Containerfile text
 */
function containerfileOfLines({ lineCount, }: { readonly lineCount: number; },): string {
  /**
   Lines of the Containerfile, beginning with the base instructions every fuzz image carries.
   */
  const lines = [...baseImageInstructions(),];
  for (let lineNumber = 0; lineNumber < lineCount; lineNumber += 1) {
    lines.push(instructionLineOf(lineNumber,),);
  }
  return `${lines.join('\n',)}\n`;
}

/**
 Builds the text of the build arguments one base image build is given, one line per position.

 @param lineCount - Lines to write

 @returns Build arguments text
 */
function buildArgumentsOfLines({ lineCount, }: { readonly lineCount: number; },): string {
  /**
   Lines of the arguments text.
   */
  const lines: string[] = [];
  for (let lineNumber = 0; lineNumber < lineCount; lineNumber += 1) {
    lines.push(argumentLineOf(lineNumber,),);
  }
  return lines.join('\n',);
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: containerfileBaseProblem.name,
  concurrency: 1,
  children: [
    it({
      name: 'checks a long Containerfile in time that grows with its text',
      fn: async () => {
        /**
         Containerfiles already made, by line count.
         */
        const made = new Map<number, string>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (lineCount,) => {
            /**
             Containerfile of this size, made on the first round that asks.
             */
            const existing = made.get(lineCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made Containerfile for this size.
             */
            const created = containerfileOfLines({ lineCount, },);
            made.set(
              lineCount,
              created,
            );
            return created;
          },
          run: (text,) => {
            expect(containerfileBaseProblem({
              containerfile: 'Containerfile',
              text,
            },),).toBe(NO_PROBLEM,);
          },
          size: CONTAINERFILE_LINE_COUNT,
          maxRatio: CONTAINERFILE_MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'Containerfile lines',
          measurement,
        },);
      },
    },),
  ],
},);

await describe({
  name: testBaseTag.name,
  concurrency: 1,
  children: [
    it({
      name: 'names a base image from long build arguments in time that grows with their text',
      fn: async () => {
        /**
         Build arguments texts already made, by line count.
         */
        const made = new Map<number, string>();
        /**
         Containerfile whose text the tag hashes beside the arguments; it holds no instruction line.
         */
        const containerfile = containerfileOfLines({ lineCount: 0, },);
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (lineCount,) => {
            /**
             Build arguments text of this size, made on the first round that asks.
             */
            const existing = made.get(lineCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made build arguments text for this size.
             */
            const created = buildArgumentsOfLines({ lineCount, },);
            made.set(
              lineCount,
              created,
            );
            return created;
          },
          run: (buildArgumentsText,) => {
            /**
             Tag naming the derived base image after its inputs.
             */
            const tag = testBaseTag({
              repository: FIXTURE_REPOSITORY,
              cachyosImageId: FIXTURE_IMAGE_ID,
              containerfileText: containerfile,
              buildArgumentsText,
            },);
            expect(tag.startsWith(`${FIXTURE_REPOSITORY}:`),).toBe(true,);
            /**
             Hex digits of the inputs hash the tag ends with.
             */
            const tagHash = tag.slice(tag.lastIndexOf('-',) + 1,);
            expect(tagHash,).toHaveLength(12,);
          },
          size: BUILD_ARGUMENT_LINE_COUNT,
          maxRatio: TAG_MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'build argument lines',
          measurement,
        },);
      },
    },),
  ],
},);
