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

import { spawnSync, } from 'node:child_process';
import { readFileSync, writeFileSync, } from 'node:fs';

const specPath = process.argv[2];
const tablePath = process.argv[3];
if (specPath === undefined || tablePath === undefined) {
  console.error('usage: node measure_the_ways_to_read_less.ts <spec.json> <table.json>');
  process.exit(2);
}
const spec = JSON.parse(readFileSync(specPath, 'utf8',),);

/**
 Writes each placeholder in, so one spec describes both a run here and a run inside a container. A placeholder is
 replaced wherever it stands inside a word, because a spec writes one inside a path (`<shadow-bin>/du`) and inside
 podman's own `--env=PATH=<shadow-bin>:...`. A run's own `placeholders` win over the spec's, because the same fixture
 stands at a different path on each side of a container.
 */
const fill = (words, placeholders) => {
  const filled = [];
  for (const word of words) {
    let replaced = word;
    for (const [name, value] of Object.entries(placeholders,)) {
      replaced = replaced.replaceAll(name, value,);
    }
    filled.push(replaced,);
  }
  return filled;
};

/**
 Runs one command and answers what the caller saw: the exit status, the bytes on standard output and the first line of
 standard output, which is where a tool prints its version.
 */
const run = (carrier, words, environment) => {
  const result = spawnSync(words[0], words.slice(1,), {
    encoding: 'buffer',
    maxBuffer: 1024 * 1024 * 1024,
    timeout: 900_000,
    env: environment,
  },);
  if (result.error !== undefined && result.error !== null) {
    throw result.error;
  }
  if (result.stdout === undefined) {
    throw new Error(`${words.join(' ')} answered no standard output: `
      + `status ${String(result.status)}, standard error ${String(result.stderr)}`);
  }
  return {
    status: result.status,
    bytes: result.stdout.length,
    firstLine: result.stdout.toString('utf8',).split('\n',)[0],
  };
};

const runs = [];
for (const toolRun of spec.runs) {
  // A tool this workstation has runs with the round's own home and path; the words of a container run already carry
  // the container's own, and podman itself needs the caller's environment to find its runtime folder.
  const environment = toolRun.carrier === 'host'
    ? { HOME: spec.home, PATH: spec.path, TMPDIR: spec.tmpdir }
    : process.env;
  // A run's own placeholders win, so one spec can name the fixture's path on this workstation for the tool here and
  // the fixture's path inside the container for the tools there.
  const placeholders = { ...spec.placeholders, ...(toolRun.placeholders ?? {}) };
  // The program's own name is filled too: a shadow's link stands in a folder of the round's, which the spec names as a
  // placeholder like any other.
  const program = (programName, arguments_) => {
    const programWords = fill([programName], placeholders);
    return run(toolRun.carrier, [...fill(toolRun.prefix, placeholders), ...programWords, ...arguments_], environment,);
  };
  const wholeArguments = fill(toolRun.arguments, placeholders);
  // The capped run goes through the shadow: its standard output is a pipe here, so the cap is on.
  const capped = program(toolRun.shadowProgram, wholeArguments,);
  if (capped.bytes !== spec.cap) {
    throw new Error(`${toolRun.tool}: the capped run printed ${capped.bytes} bytes, not the cap ${spec.cap}`);
  }
  // The same request with nothing in between is the answer the capped run was cut from.
  const whole = program(toolRun.program, wholeArguments,);
  if (whole.bytes <= spec.cap) {
    throw new Error(`${toolRun.tool}: the whole answer is ${whole.bytes} bytes, which the cap never stops`);
  }
  const options = [];
  for (const option of toolRun.options) {
    const measured = program(toolRun.program, fill(option.arguments, placeholders),);
    options.push({
      writtenInTheRow: option.writtenInTheRow,
      measuredArguments: option.arguments,
      bytes: measured.bytes,
      theRowQualifiesIt: option.theRowQualifiesIt ?? null,
    });
  }
  const version = program(toolRun.program, ['--version'],);
  runs.push({
    tool: toolRun.tool,
    carrier: toolRun.carrier,
    measuredIn: toolRun.measuredIn,
    program: toolRun.program,
    shadowProgram: toolRun.shadowProgram,
    versionLine: version.firstLine,
    cappedCommand: [toolRun.tool, ...toolRun.arguments].join(' ',),
    cappedBytes: capped.bytes,
    cappedExitStatus: capped.status,
    wholeAnswerBytes: whole.bytes,
    options,
  });
}

writeFileSync(tablePath, `${JSON.stringify({
  what: spec.what,
  generator: 'package/search-shadow/cli/tests/ways_to_read_less_measured/measure_the_ways_to_read_less.ts',
  fixtureBuilder: 'package/search-shadow/cli/tests/ways_to_read_less_measured/make_the_deep_forest_fixture.ts',
  measuredCommand: 'node tests/ways_to_read_less_measured/measure_the_ways_to_read_less.ts <spec.json> <table.json>',
  measuredAt: spec.measuredAt,
  placeholderNote: spec.placeholderNote,
  cap: spec.cap,
  runs,
}, null, 2,)}\n`,);
console.log(`wrote ${tablePath} with ${runs.length} runs`,);
