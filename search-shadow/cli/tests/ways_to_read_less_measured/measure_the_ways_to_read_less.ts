#!/usr/bin/env node
/**
 Measures, for each of the four whole-tree readers this crate shadows, one run whose answer passes the output cap and
 every option that tool's row in the stop line names, and writes the result as the table the crate's test
 `src/output_cap/ways_to_read_less_measured_tests.rs` holds those rows against.

 Usage: `node measure_the_ways_to_read_less.ts <spec.json> <table.json>`

 The spec names, for each tool, the words that reach the tool (`prefix`, for example `podman exec --env=... <container>`),
 the program, the arguments of the capped request and of each option, and where it stands (`carrier`: `host` for a tool
 this workstation has, `container` for one it does not). A host run gets a `HOME`, a `PATH` and a `TMPDIR` of the
 round's own, so no tool reads this workstation's home; a container run gets the caller's environment, because podman
 needs the caller's runtime folder, and the container's own paths are in the prefix. The spec beside this file is the
 one the 2026-12-01 round used, and its `<...>` placeholders name that round's folders, which no later reader has.

 Each run is recorded with:
 - `cappedBytes` and `cappedExitStatus`: what the shadow passed on and how it ended;
 - `wholeAnswerBytes`: what the real tool printed on the same request with nothing in between;
 - per option, `bytes`: what the real tool printed with that option added, which is the number that decides whether
   the option narrows the answer at all.

 Nothing here is a stand-in: every count comes from a real tool, and the capped run is the real shadow's.
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

import {
  parseSpec,
  type Spec,
} from './measure_the_ways_to_read_less.spec.ts';
import {
  runMeasuredCommand,
  type RunResult,
} from './run_the_measured_command.ts';

/**
 Command-line slot of the spec path.
 */
const SPEC_ARGUMENT = 2;

/**
 Command-line slot of the output table path.
 */
const TABLE_ARGUMENT = 3;

/**
 Exit status for a missing or malformed usage.
 */
const EXIT_USAGE = 2;

/**
 Writes each placeholder in, so one spec describes both a run here and a run inside a container. A placeholder is
 replaced wherever it stands inside a word, because a spec writes one inside a path (`<shadow-bin>/du`) and inside
 podman's own `--env=PATH=<shadow-bin>:...`. A run's own `placeholders` win over the spec's, because the same fixture
 stands at a different path on each side of a container.

 @param words - words to expand

 @param placeholders - placeholder text and its replacement

 @returns the expanded words
 */
function fill({
  words,
  placeholders,
}: {
  readonly words: readonly string[];
  readonly placeholders: Readonly<Record<string, string>>;
},): readonly string[] {
  /**
   Expanded words, in order.
   */
  const filled: string[] = [];
  for (const word of words) {
    /**
     Word after each placeholder is replaced.
     */
    let replaced: string = word;
    for (const [name, value,] of Object.entries(placeholders,)) {
      replaced = replaced.replaceAll(
        name,
        value,
      );
    }
    filled.push(replaced,);
  }
  return filled;
}

/**
 Expands the program name and its words for one tool run and starts it.

 @param prefix - words before the program, such as a container runner

 @param placeholders - placeholder text and its replacement

 @param environment - environment the run gets

 @param programName - program path or name

 @param arguments_ - program arguments

 @returns what the caller saw
 */
function runProgram({
  prefix,
  placeholders,
  environment,
  programName,
  arguments_,
}: {
  readonly prefix: readonly string[];
  readonly placeholders: Readonly<Record<string, string>>;
  readonly environment: NodeJS.ProcessEnv;
  readonly programName: string;
  readonly arguments_: readonly string[];
},): Promise<RunResult> {
  /**
   Expanded program word.
   */
  const programWords: readonly string[] = fill({
    words: [programName,],
    placeholders,
  },);
  return runMeasuredCommand({
    words: [
      ...fill({
        words: prefix,
        placeholders,
      },),
      ...programWords,
      ...arguments_,
    ],
    environment,
  },);
}

/**
 Measures every tool the spec names and writes the table.

 @param specPath - spec JSON path

 @param tablePath - output table JSON path
 */
async function measure({
  specPath,
  tablePath,
}: {
  readonly specPath: string;
  readonly tablePath: string;
},): Promise<void> {
  /**
   The spec read from disk.
   */
  const spec: Spec = parseSpec(await readFile(
    specPath,
    'utf8',
  ),);
  /**
   One output row per measured tool.
   */
  const runs: Record<string, unknown>[] = [];
  for (const toolRun of spec.runs) {
    // A tool this workstation has runs with the round's own home and path; the words of a container run already carry
    // the container's own, and podman itself needs the caller's environment to find its runtime folder.
    /**
     Environment the tool runs with.
     */
    const environment: NodeJS.ProcessEnv = toolRun.carrier === 'host'
      ? {
        HOME: spec.home,
        PATH: spec.path,
        TMPDIR: spec.tmpdir,
      }
      : process.env;
    // A run's own placeholders win, so one spec can name the fixture's path on this workstation for the tool here and
    // the fixture's path inside the container for the tools there.
    /**
     Placeholders this tool run expands.
     */
    const placeholders: Readonly<Record<string, string>> = {
      ...spec.placeholders,
      ...toolRun.placeholders,
    };
    // The program's own name is filled too: a shadow's link stands in a folder of the round's, which the spec names as a
    // placeholder like any other.
    /**
     Expanded arguments of the whole request.
     */
    const wholeArguments: readonly string[] = fill({
      words: toolRun.arguments,
      placeholders,
    },);
    // The capped run goes through the shadow: its standard output is a pipe here, so the cap is on.
    /**
     Run of the shadow under the output cap.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- tool runs stay in spec order and one at a time so the real tools do not contend while measured
    const capped: RunResult = await runProgram({
      prefix: toolRun.prefix,
      placeholders,
      environment,
      programName: toolRun.shadowProgram,
      arguments_: wholeArguments,
    },);
    if (capped.bytes !== spec.cap) {
      throw new Error(`${toolRun.tool}: the capped run printed ${capped.bytes} bytes, not the cap ${spec.cap}`,);
    }
    // The same request with nothing in between is the answer the capped run was cut from.
    /**
     Run of the real tool with nothing in between.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- whole answers are measured in spec order so the table keeps the spec's order
    const whole: RunResult = await runProgram({
      prefix: toolRun.prefix,
      placeholders,
      environment,
      programName: toolRun.program,
      arguments_: wholeArguments,
    },);
    if (whole.bytes <= spec.cap) {
      throw new Error(`${toolRun.tool}: the whole answer is ${whole.bytes} bytes, which the cap never stops`,);
    }
    /**
     Measured option rows.
     */
    const options: Record<string, unknown>[] = [];
    for (const option of toolRun.options) {
      /**
       Expanded words of this option request.
       */
      const optionArguments: readonly string[] = fill({
        words: option.arguments,
        placeholders,
      },);
      /**
       Run of the real tool with this option.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- options are measured in spec order and one at a time so the table keeps that order
      const measured: RunResult = await runProgram({
        prefix: toolRun.prefix,
        placeholders,
        environment,
        programName: toolRun.program,
        arguments_: optionArguments,
      },);
      options.push({
        writtenInTheRow: option.writtenInTheRow,
        measuredArguments: option.arguments,
        bytes: measured.bytes,
        theRowQualifiesIt: option.theRowQualifiesIt ?? null,
      },);
    }
    /**
     Run of the real tool printing its version.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the version run is the last measurement of this tool
    const version: RunResult = await runProgram({
      prefix: toolRun.prefix,
      placeholders,
      environment,
      programName: toolRun.program,
      arguments_: ['--version',],
    },);
    runs.push({
      tool: toolRun.tool,
      carrier: toolRun.carrier,
      measuredIn: toolRun.measuredIn,
      program: toolRun.program,
      shadowProgram: toolRun.shadowProgram,
      versionLine: version.firstLine,
      cappedCommand: [
        toolRun.tool,
        ...toolRun.arguments,
      ].join(' ',),
      cappedBytes: capped.bytes,
      cappedExitStatus: capped.status,
      wholeAnswerBytes: whole.bytes,
      options,
    },);
  }
  await writeFile(
    tablePath,
    `${JSON.stringify(
      {
      what: spec.what,
      generator: 'package/search-shadow/cli/tests/ways_to_read_less_measured/measure_the_ways_to_read_less.ts',
      fixtureBuilder: 'package/search-shadow/cli/tests/ways_to_read_less_measured/make_the_deep_forest_fixture.ts',
      measuredCommand: 'node tests/ways_to_read_less_measured/measure_the_ways_to_read_less.ts <spec.json> <table.json>',
      measuredAt: spec.measuredAt,
      placeholderNote: spec.placeholderNote,
      cap: spec.cap,
      runs,
    },
      null,
      2,
    )}\n`,
  );
  console.log(`wrote ${tablePath} with ${runs.length} runs`,);
}

/**
 Spec file path, taken from the script's first argument.
 */
const specPath = process.argv[SPEC_ARGUMENT];

/**
 Output table path, taken from the script's second argument.
 */
const tablePath = process.argv[TABLE_ARGUMENT];

if ((specPath === undefined) || (tablePath === undefined)) {
  console.error('usage: node measure_the_ways_to_read_less.ts <spec.json> <table.json>',);
  process.exitCode = EXIT_USAGE;
}
else {
  await measure({
    specPath,
    tablePath,
  },);
}
