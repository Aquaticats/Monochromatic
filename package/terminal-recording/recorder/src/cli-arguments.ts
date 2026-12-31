/**
 Parsing `terminal-recorder` command-line arguments.

 Kept apart from the command implementations so each file stays within the
 repository line budget and the parser can be tested without running a
 recording.
 */

import { CliUsageError, } from './errors.ts';
import {
  isRecordedShellName,
  RECORDED_SHELL_NAMES,
  type RecordedShellName,
} from './recorded-shell.ts';
import {
  parseReplayConcurrencyText,
} from './replay-concurrency.ts';

/**
 Count of arguments after `compare`, which is the subcommand and two cast files.
 */
const COMPARE_ARGUMENT_COUNT = 3;

/**
 Options of the `record` subcommand.
 */
export type RecordCommand = {
  readonly command: 'record';
  readonly scenarioPath: string;
  readonly cliPath: string;
  readonly commandName: string;
  readonly commandAliases: readonly string[];
  readonly outputPath: string;
  readonly image?: string;
  readonly stagingRoot?: string;
  readonly installInHome: boolean;
  readonly stagePackageSource: boolean;
  readonly shell?: RecordedShellName;
};

/**
 Options of the `remake` subcommand.
 */
export type RemakeCommand = {
  readonly command: 'remake';
  readonly packagePaths: readonly string[];
  readonly shell?: RecordedShellName;
  readonly concurrency?: number;
};

/**
 Options of the internal `run-in-container` subcommand.
 */
export type ContainerCommand = {
  readonly command: 'run-in-container';
  readonly scenarioPath: string;
  readonly castPath: string;
};

/**
 Options of the `replay` subcommand.
 */
export type ReplayCommand = {
  readonly command: 'replay';
  readonly packagePaths: readonly string[];
  readonly reportPath?: string;
  readonly updateIssue: boolean;
  readonly concurrency?: number;
};

/**
 Parsed command line.
 */
export type ParsedCommand =
  | { readonly command: 'help' }
    | {
      readonly command: 'compare';
      readonly leftPath: string;
      readonly rightPath: string;
    }
    | {
      readonly command: 'scan';
      readonly paths: readonly string[];
    }
    | RecordCommand
    | RemakeCommand
    | ReplayCommand
    | ContainerCommand;

/**
 Reads a flag's value from the next argument.

 @param argv - command-line arguments
 
 @param index - flag position
 
 @param flag - flag name for the error

 @returns the value after the flag
 */
function valueAfter({
  argv,
  index,
  flag,
}: {
  readonly argv: readonly string[];
  readonly index: number;
  readonly flag: string;
},): string {
  /**
   Value following the flag.
   */
  const value = argv[index + 1];
  if (value === undefined)
    throw new CliUsageError(`${flag} needs a value`,);
  return value;
}

/**
 Reads the value of `--shell`.

 @param value - text after the flag

 @returns checked shell name

 @throws CliUsageError when the recorder has no such shell
 */
function shellNamed(value: string,): RecordedShellName {
  if (!isRecordedShellName(value,))
    throw new CliUsageError(`--shell must be one of ${RECORDED_SHELL_NAMES.join(', ',)}, got ${value}`,);
  return value;
}

/**
 Parses the `remake` subcommand arguments.

 @param argv - arguments after `remake`

 @returns checked remake command

 @throws CliUsageError when no package is named or an option is unknown
 */
function parseRemake(argv: readonly string[],): RemakeCommand {
  /**
   Options collected while scanning the argument list.
   */
  const state: {
    packagePaths: string[];
    shell?: RecordedShellName;
    concurrency?: number;
  } = { packagePaths: [], };
  for (let index = 0; index < argv.length; index += 1) {
    /**
     One argument being inspected.
     */
    const argument = argv[index] ?? '';
    if (argument === '--shell') {
      state.shell = shellNamed(valueAfter({
        argv,
        index,
        flag: argument,
      },),);
      index += 1;
    }
    else if (argument === '--concurrency') {
      state.concurrency = parseReplayConcurrencyText(valueAfter({
        argv,
        index,
        flag: argument,
      },),);
      index += 1;
    }
    else if (argument.startsWith('-',))
      throw new CliUsageError(`unknown remake option ${argument}`,);
    else
      state.packagePaths
        .push(argument,);
  }
  if (state.packagePaths
    .length
    === 0)
    throw new CliUsageError('remake needs at least one package folder',);
  return {
    command: 'remake',
    ...state,
  };
}

/**
 Parses the `record` subcommand arguments.

 @param argv - arguments after `record`

 @returns the record command

 @throws CliUsageError when a required option or the scenario file is missing
 */
function parseRecord(argv: readonly string[],): RecordCommand {
  /**
   Options collected while scanning the argument list.
   */
  const state: {
    scenarioPath?: string;
    cliPath?: string;
    commandName?: string;
    commandAliases: string[];
    outputPath?: string;
    image?: string;
    stagingRoot?: string;
    installInHome: boolean;
    stagePackageSource: boolean;
    shell?: RecordedShellName;
  } = {
    installInHome: false,
    stagePackageSource: false,
    commandAliases: [],
  };
  for (let index = 0; index < argv.length; index += 1) {
    /**
     One argument being inspected.
     */
    const argument = argv[index];
    if (argument === undefined)
      continue;
    if (argument === '--cli') {
      state.cliPath = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    if (argument === '--name') {
      state.commandName = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    if (argument === '--alias') {
      /**
       Alias command name collected from this option.
       */
      const alias: string = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      state.commandAliases = [
        ...state.commandAliases,
        alias,
      ];
      index += 1;
      continue;
    }
    if (argument === '--out') {
      state.outputPath = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    if (argument === '--image') {
      state.image = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    if (argument === '--staging-root') {
      state.stagingRoot = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    if (argument === '--shell') {
      state.shell = shellNamed(valueAfter({
        argv,
        index,
        flag: argument,
      },),);
      index += 1;
      continue;
    }
    if (argument === '--install-in-home') {
      state.installInHome = true;
      continue;
    }
    if (argument === '--stage-package-source') {
      state.stagePackageSource = true;
      continue;
    }
    if (argument.startsWith('-',))
      throw new CliUsageError(`unknown record option ${argument}`,);
    if (state.scenarioPath !== undefined)
      throw new CliUsageError(`record takes one scenario file, got ${argument}`,);
    state.scenarioPath = argument;
  }
  if (state.scenarioPath === undefined)
    throw new CliUsageError('record needs a scenario .ts file',);
  if (state.cliPath === undefined)
    throw new CliUsageError('record needs --cli <built-cli>',);
  if (state.commandName === undefined)
    throw new CliUsageError('record needs --name <command>',);
  if (state.outputPath === undefined)
    throw new CliUsageError('record needs --out <asset/readme/name.cast>',);
  if ((state.stagePackageSource) && (!state.installInHome))
    throw new CliUsageError('--stage-package-source needs --install-in-home',);
  return {
    command: 'record',
    scenarioPath: state.scenarioPath,
    cliPath: state.cliPath,
    commandName: state.commandName,
    commandAliases: state.commandAliases,
    outputPath: state.outputPath,
    ...state.image === undefined ? {} : { image: state.image, },
    ...state.stagingRoot === undefined ? {} : { stagingRoot: state.stagingRoot, },
    installInHome: state.installInHome,
    stagePackageSource: state.stagePackageSource,
    ...state.shell === undefined ? {} : { shell: state.shell, },
  };
}

/**
 Parses the `replay` subcommand arguments.

 @param argv - arguments after `replay`

 @returns package selection, optional report path and issue flag

 @throws CliUsageError when an option is missing or unknown
 */
function parseReplay(argv: readonly string[],): ReplayCommand {
  /**
   Package folders named on the command line, in argument order.
   */
  const packagePaths: string[] = [];
  /**
   Options collected while scanning the argument list.
   */
  const state: {
    reportPath?: string;
    updateIssue: boolean;
    concurrency?: number;
  } = { updateIssue: false, };
  for (let index = 0; index < argv.length; index += 1) {
    /**
     One argument being inspected.
     */
    const argument = argv[index];
    if (argument === undefined)
      continue;
    if (argument === '--report') {
      if (state.reportPath !== undefined)
        throw new CliUsageError('replay takes one --report file',);
      state.reportPath = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    if (argument === '--update-issue') {
      state.updateIssue = true;
      continue;
    }
    if (argument === '--concurrency') {
      if (state.concurrency !== undefined)
        throw new CliUsageError('replay takes one --concurrency count',);
      state.concurrency = parseReplayConcurrencyText(valueAfter({
        argv,
        index,
        flag: argument,
      },),);
      index += 1;
      continue;
    }
    if (argument.startsWith('-',))
      throw new CliUsageError(`unknown replay option ${argument}`,);
    packagePaths.push(argument,);
  }
  return {
    command: 'replay',
    packagePaths,
    updateIssue: state.updateIssue,
    ...state.reportPath === undefined ? {} : { reportPath: state.reportPath, },
    ...state.concurrency === undefined ? {} : { concurrency: state.concurrency, },
  };
}

/**
 Parses the `run-in-container` subcommand arguments.

 @param argv - arguments after `run-in-container`

 @returns the internal container command

 @throws CliUsageError when an option is missing or unknown
 */
function parseContainer(argv: readonly string[],): ContainerCommand {
  /**
   Options collected while scanning the argument list.
   */
  const state: {
    scenarioPath?: string;
    castPath?: string;
  } = {};
  for (let index = 0; index < argv.length; index += 1) {
    /**
     One argument being inspected.
     */
    const argument = argv[index];
    if (argument === undefined)
      continue;
    if (argument === '--scenario') {
      state.scenarioPath = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    if (argument === '--cast') {
      state.castPath = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    throw new CliUsageError(`unknown run-in-container option ${argument}`,);
  }
  if (state.scenarioPath === undefined)
    throw new CliUsageError('run-in-container needs --scenario <path>',);
  if (state.castPath === undefined)
    throw new CliUsageError('run-in-container needs --cast <path>',);
  return {
    command: 'run-in-container',
    scenarioPath: state.scenarioPath,
    castPath: state.castPath,
  };
}

/**
 Parses the whole command line.

 @param argv - arguments after the program name

 @returns the parsed command

 @throws CliUsageError when the command or its arguments are incomplete

 @example
 ```ts
 const command = parseCliArguments(['compare', 'a.cast', 'b.cast']);
 ```
 */
export function parseCliArguments(argv: readonly string[],): ParsedCommand {
  /**
   First argument naming the subcommand.
   */
  const first = argv.at(0,);
  if ((first === undefined) || (first === '--help')
    || (first === '-h'))
    return { command: 'help', };
  if (first === 'record')
    return parseRecord(argv.slice(1,),);
  if (first === 'remake')
    return parseRemake(argv.slice(1,),);
  if (first === 'replay')
    return parseReplay(argv.slice(1,),);
  if (first === 'run-in-container')
    return parseContainer(argv.slice(1,),);
  if (first === 'compare') {
    /**
     Left cast file path argument.
     */
    const leftPath = argv.at(1,);
    /**
     Right cast file path argument.
     */
    const rightPath = argv.at(2,);
    if ((leftPath === undefined) || (rightPath === undefined))
      throw new CliUsageError('compare needs two .cast files',);
    if (argv.length > COMPARE_ARGUMENT_COUNT)
      throw new CliUsageError('compare takes exactly two .cast files',);
    return {
      command: 'compare',
      leftPath,
      rightPath,
    };
  }
  if (first === 'scan') {
    /**
     Cast file paths to scan.
     */
    const paths = argv.slice(1,);
    if (paths.length === 0)
      throw new CliUsageError('scan needs at least one .cast file',);
    return {
      command: 'scan',
      paths,
    };
  }
  throw new CliUsageError(
    `unknown command ${first}; run terminal-recorder --help`,
  );
}
