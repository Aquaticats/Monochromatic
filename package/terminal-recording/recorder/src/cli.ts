#!/usr/bin/env node

/**
 `terminal-recorder` CLI: record a committed TypeScript scenario into an
 asciinema `.cast`, compare two recordings with declared masks, and scan a
 cast for private data.

 Run inside the recording container as `run-in-container` by the host record
 command; that subcommand is internal and starts `node-pty` around asciinema.
 */

import {
  readFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  parseCliArguments,
  type ContainerCommand,
  type ParsedCommand,
  type RecordCommand,
} from './cli-arguments.ts';
import {
  compareCasts,
} from './compare.ts';
import {
  runScenarioInContainer,
} from './container-run.ts';
import {
  defaultPrivateDataScanOptions,
  loadScenarioFile,
  recordScenarioToReadme,
} from './record.ts';
import {
  describePrivateDataFindings,
  scanCastText,
  type PrivateDataScanOptions,
} from './private-data-scan.ts';
import {
  readStagedSampleFiles,
} from './sample-files.ts';

/**
 Lines `--help` prints, including the phrase the sample scenario waits for.
 */
const HELP_LINES: readonly string[] = [
  'terminal-recorder',
  '',
  'Usage:',
  '  terminal-recorder record <scenario.ts> --cli <built-cli> --name <command> --out <asset/readme/name.cast> [--image <image>] [--staging-root <folder>]',
  '  terminal-recorder compare <left.cast> <right.cast>',
  '  terminal-recorder scan <cast...>',
  '',
  'Record a terminal scenario into an asciinema .cast file inside a throwaway',
  'Podman container, scan it for private data, and compare replays with masks',
  'over clocks, durations, versions and process numbers.',
  '',
  'Record options:',
  '  --cli <built-cli>      built CLI entry staged as the recorded command',
  '  --name <command>       command name the scenario types in the shell',
  '  --out <path>           output path in a package asset/readme/ folder',
  '  --image <image>        recording image, default localhost/monochromatic/terminal-recording:latest',
  '  --staging-root <dir>   parent folder for the temporary staging folder',
  '',
  'Compare prints a match or the first differing line; exit 1 means changed.',
  'Scan prints findings without the matched value; exit 1 means private data.',
  '',
  'The final scenario step must be waitForExit, so writing stops before the',
  'program exits.',
];

/**
 Prints the help text.
 */
function printHelp(): void {
  console.log(HELP_LINES.join('\n',),);
}

/**
 Runs `record`.

 @param command - parsed record command

 @returns process exit status
 */
async function runRecord(command: RecordCommand,): Promise<number> {
  /**
   Result of recording and scanning the scenario.
   */
  const result = await recordScenarioToReadme({
    scenarioFilePath: command.scenarioPath,
    cliExecutablePath: command.cliPath,
    commandName: command.commandName,
    outputPath: command.outputPath,
    recorderBundlePath: import.meta.filename,
    ...command.image === undefined ? {} : { image: command.image, },
    ...command.stagingRoot === undefined ? {} : { stagingRoot: command.stagingRoot, },
  },);
  console.log(`recorded: ${result.castPath}`,);
  console.log(`image: ${result.imageReference}`,);
  return 0;
}

/**
 Runs `compare`.

 @param command - parsed compare command

 @returns 0 on match, 1 on a difference
 */
async function runCompare(
  command: Extract<ParsedCommand, { command: 'compare' }>,
): Promise<number> {
  /**
   Cast texts read for both sides of the comparison.
   */
  const [left, right,] = await Promise.all([
    readFile(
      command.leftPath,
      'utf8',
    ),
    readFile(
      command.rightPath,
      'utf8',
    ),
  ],);
  /**
   Comparison result for the two casts.
   */
  const comparison = compareCasts({
    left,
    right,
    leftName: command.leftPath,
    rightName: command.rightPath,
  },);
  if (comparison.equal) {
    console.log(`match: ${comparison.report}`,);
    return 0;
  }
  console.error(`changed: ${comparison.report}`,);
  return 1;
}

/**
 Runs `scan`.

 @param command - parsed scan command

 @returns 0 when every cast is clean, 1 when any has a finding
 */
async function runScan(
  command: Extract<ParsedCommand, { command: 'scan' }>,
): Promise<number> {
  /**
   Scan options built from host-private values.
   */
  const options: PrivateDataScanOptions = await defaultPrivateDataScanOptions();
  /**
   Cast paths with their file contents.
   */
  const casts = await Promise.all(command.paths
    .map(async function readOne(path,) {
      return {
        path,
        text: await readFile(
          path,
          'utf8',
        ),
      };
    },),);
  /**
   Whether any scanned cast had a finding.
   */
  const state = { found: false, };
  for (const cast of casts) {
    /**
     Findings for this cast.
     */
    const findings = scanCastText({
      text: cast.text,
      options,
    },);
    if (findings.length === 0) {
      console.log(`clean: ${cast.path}`,);
      continue;
    }
    state.found = true;
    console.error(describePrivateDataFindings({
      findings,
      sourceName: cast.path,
    },),);
  }
  return state.found ? 1 : 0;
}

/**
 Runs the internal container subcommand.

 @param command - parsed container command

 @returns 0 on a completed matching exit, 1 on failure
 */
async function runContainer(command: ContainerCommand,): Promise<number> {
  /**
   Scenario loaded inside the recording container.
   */
  const scenario = await loadScenarioFile(command.scenarioPath,);
  /**
   Sample files staged beside the scenario on the host.
   */
  const sampleFiles = await readStagedSampleFiles(dirname(command.scenarioPath,),);
  await runScenarioInContainer({
    scenario,
    castPath: command.castPath,
    sampleFiles,
  },);
  return 0;
}

/**
 Runs one parsed command.

 @param argv - command-line arguments after the program name

 @returns process exit status

 @example
 ```ts
 const status = await runCli(['scan', 'demo.cast']);
 ```
 */
export async function runCli(argv: readonly string[],): Promise<number> {
  try {
    /**
     Parsed command line.
     */
    const command = parseCliArguments(argv,);
    if (command.command === 'help') {
      printHelp();
      return 0;
    }
    if (command.command === 'record')
      return await runRecord(command,);
    if (command.command === 'compare')
      return await runCompare(command,);
    if (command.command === 'scan')
      return await runScan(command,);
    return await runContainer(command,);
  }
  catch (error) {
    console.error(`terminal-recorder: ${caughtValueText(error,)}`,);
    return 1;
  }
}

if (import.meta.main) {
  process.exitCode = await runCli(process.argv
    .slice(2,),);
}
