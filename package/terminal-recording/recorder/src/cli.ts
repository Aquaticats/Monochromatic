#!/usr/bin/env node

/**
 `terminal-recorder` CLI: record a committed TypeScript scenario into an
 asciinema `.cast`, compare two recordings with declared masks, and scan a
 cast for private data.

 Run inside the recording container as `run-in-container` by the host record
 command; that subcommand is internal and starts `node-pty` around asciinema.
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  resolve,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  parseCliArguments,
  type ContainerCommand,
  type ParsedCommand,
  type RecordCommand,
  type RemakeCommand,
  type ReplayCommand,
} from './cli-arguments.ts';
import {
  compareCasts,
} from './compare.ts';
import {
  writeMissingContainerRequirementReport,
} from './container-requirement-report.ts';
import {
  isMissingContainerRequirementError,
} from './errors.ts';
import {
  updateRecordingsIssue,
} from './recordings-issue.ts';
import {
  describeReplayResult,
} from './replay-result.ts';
import {
  replayRecordings,
  replayReportHasProblems,
} from './recordings-replay.ts';
import {
  interruptedExitStatus,
  replaySignalAbort,
} from './replay-signal-abort.ts';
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
  shellNameOfExecutable,
} from './recorded-shell.ts';
import {
  remakeRecordings,
} from './remake-recordings.ts';
import {
  readStagedSampleFiles,
} from './sample-files.ts';
import {
  scenarioInShell,
} from './scenario-in-shell.ts';

/**
 Lines `--help` prints, including the phrase the sample scenario waits for.
 */
const HELP_LINES: readonly string[] = [
  'terminal-recorder',
  '',
  'Usage:',
  '  terminal-recorder record <scenario.ts> --cli <built-cli> --name <command> [--alias <command>...] --out <asset/readme/name.cast> [--image <image>] [--staging-root <folder>]',
  '  terminal-recorder remake <package-folder...> [--shell <name>] [--concurrency <count>]',
  '  terminal-recorder replay [package-folder...] [--concurrency <count>] [--report <file>] [--update-issue]',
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
  '  --alias <command>      another name staged for the same built CLI; repeatable',
  '  --out <path>           output path in a package asset/readme/ folder',
  '  --image <image>        recording image, default built from this checkout\'s inputs',
  '  --staging-root <dir>   parent folder for the temporary staging folder',
  '  --install-in-home      stage the built entry as an installed home package',
  '  --stage-package-source also stage the package src and declared workspace dependencies (needs --install-in-home)',
  '',
  '  --shell <name>         shell to record in, for a scenario recorded in every shell',
  '',
  'Remake rebuilds each package program and records its scenarios again, each in',
  'every shell it is recorded in, or only in the one --shell names.',
  '',
  'Replay rebuilds each package program, replays every scenario and reports',
  'changed or unreplayable recordings; no package folder means all packages.',
  '--concurrency <count> limits how many recordings replay at once; its default',
  'is the number of processors Node reports.',
  'With --update-issue it opens, updates or closes the weekly GitHub issue.',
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
   Aliases staged for the same built CLI.
   */
  const aliases = command.commandAliases;
  /**
   Result of recording and scanning the scenario.
   */
  const result = await recordScenarioToReadme({
    scenarioFilePath: command.scenarioPath,
    cliExecutablePath: command.cliPath,
    commandName: command.commandName,
    ...aliases.length === 0 ? {} : { commandAliases: aliases, },
    outputPath: command.outputPath,
    recorderBundlePath: import.meta.filename,
    ...command.image === undefined ? {} : { image: command.image, },
    ...command.stagingRoot === undefined ? {} : { stagingRoot: command.stagingRoot, },
    installInHome: command.installInHome,
    stagePackageSource: command.stagePackageSource,
    ...command.shell === undefined ? {} : { shell: command.shell, },
  },);
  console.log(`recorded: ${result.castPath}`,);
  console.log(`image: ${result.imageReference}`,);
  return 0;
}

/**
 Runs `replay`.

 @param command - parsed replay command

 @returns 0 when all match or the issue was updated, 1 on problems otherwise
 */
async function runReplay(command: ReplayCommand,): Promise<number> {
  /**
   Signal handlers that stop running replays and clean them up.
   */
  using abort = replaySignalAbort();
  /**
   Report produced by replaying the selected recordings.
   */
  const report = await replayRecordings({
    repositoryRoot: process.cwd(),
    packagePaths: command.packagePaths,
    recorderBundlePath: import.meta.filename,
    ...command.concurrency === undefined ? {} : { concurrency: command.concurrency, },
    signal: abort.signal,
  },);
  for (const result of report.results) {
    if (result.kind === 'match')
      console.log(describeReplayResult(result,),);
    else
      console.error(describeReplayResult(result,),);
  }
  /**
   Signal that interrupted this run, when one did.
   */
  const { signalName: interruptedSignal, } = abort.interruption();
  if (interruptedSignal !== undefined) {
    console.error(`terminal-recorder: replay interrupted by ${interruptedSignal}`,);
    return interruptedExitStatus(interruptedSignal,);
  }
  if (command.reportPath !== undefined) {
    /**
     Absolute path of the JSON report file.
     */
    const reportPath = resolve(command.reportPath,);
    await mkdir(
      dirname(reportPath,),
      { recursive: true, },
    );
    await writeFile(
      reportPath,
      `${JSON.stringify(
        report,
        null,
        2,
      )}\n`,
      'utf8',
    );
    console.log(`report: ${reportPath}`,);
  }
  if (command.updateIssue) {
    /**
     Workflow token used to update the recordings issue.
     */
    const token = process.env
      .GITHUB_TOKEN
      ?? '';
    /**
     Repository name in owner/name form.
     */
    const repository = process.env
      .GITHUB_REPOSITORY
      ?? '';
    /**
     GitHub API base URL named by the runner, when present.
     */
    const apiBaseUrl = process.env
      .GITHUB_API_URL;
    /**
     Result of opening, updating or closing the issue.
     */
    const update = await updateRecordingsIssue({
      report,
      repository,
      token,
      ...apiBaseUrl === undefined ? {} : { apiBaseUrl, },
    },);
    console.log(`issue: ${update.action}${update.issueNumber === undefined ? '' : ` #${String(update.issueNumber,)}`}`,);
    return 0;
  }
  return replayReportHasProblems(report,) ? 1 : 0;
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
 Runs the `remake` subcommand.

 @param command - parsed remake command

 @returns exit status 0 when every recording was made, 1 otherwise
 */
async function runRemake(command: RemakeCommand,): Promise<number> {
  /**
   What became of each recording.
   */
  const results = await remakeRecordings({
    repositoryRoot: process.cwd(),
    packagePaths: command.packagePaths,
    recorderBundlePath: import.meta.filename,
    ...command.shell === undefined ? {} : { shell: command.shell, },
    ...command.concurrency === undefined ? {} : { concurrency: command.concurrency, },
  },);
  for (const {
    castPath,
    failure,
  } of results) {
    if (failure === undefined)
      console.log(`recorded: ${castPath}`,);
    else
      console.error(`failed: ${castPath}: ${failure}`,);
  }
  return results.some(function failed({ failure, },): boolean {
    return failure !== undefined;
  },) ? 1 : 0;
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
  const scenario = scenarioInShell({
    scenario: await loadScenarioFile(command.scenarioPath,),
    shell: shellNameOfExecutable(process.env
      .SHELL
      ?? '',),
  },);
  /**
   Sample files staged beside the scenario on the host.
   */
  const sampleFiles = await readStagedSampleFiles(dirname(command.scenarioPath,),);
  try {
    await runScenarioInContainer({
      scenario,
      castPath: command.castPath,
      sampleFiles,
      inputDirectory: dirname(command.scenarioPath,),
    },);
  }
  catch (error) {
    if (isMissingContainerRequirementError(error,)) {
      await writeMissingContainerRequirementReport({
        directory: dirname(command.castPath,),
        kind: error.requirementKind,
        name: error.requirementName,
        detail: error.requirementDetail,
      },);
    }
    throw error;
  }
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
    if (command.command === 'remake')
      return await runRemake(command,);
    if (command.command === 'replay')
      return await runReplay(command,);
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
