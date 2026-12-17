/**
 Parses the arguments after `opensnitch-rules` into the validated command line.

 @module
 */

import { isAbsolute, } from 'node:path';
import { parseArgs, } from 'node:util';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { CliUsageError, } from './errors.ts';
import { parseAnswerQuestionOptions, } from './opensnitch-rules-answer-options.ts';
import {
  OPENSNITCH_RULES_OPTIONS,
  type OpenSnitchRulesArgs,
  type OpenSnitchRulesParseConfig,
  USAGE,
} from './opensnitch-rules-command-usage.ts';

export type { OpenSnitchRulesArgs, } from './opensnitch-rules-command-usage.ts';

/**
 Module logger for `opensnitch-rules` argument parsing.
 */
const l = tagged({ tag: 'opensnitch-rules-arguments', },);

/**
 Requires a path option to be absolute,
 so a privileged run and the caller resolve the same directory.

 @param name - Option name for the diagnostic.

 @param value - Supplied value.

 @returns The same value.

 @throws {@link CliUsageError} when the value is relative.

 @example
 ```ts
 requireAbsolute({ name: '--rules-directory', value: '/etc/opensnitchd/rules' });
 ```
 */
function requireAbsolute(
  {
    name,
    value,
  }: {
    readonly name: string;
    readonly value: string;
  },
): string {
  if (!isAbsolute(value,))
    throw new CliUsageError(`${name} must be an absolute path: ${value}`,);
  return value;
}

/**
 Splits the arguments after `opensnitch-rules` into positionals and options.

 @param argv - Arguments after the subcommand name.

 @returns Parsed positionals and option values.

 @throws {@link CliUsageError} when an option is unrecognized or lacks a value.

 @example
 ```ts
 readOpenSnitchRulesTokens({ argv: ['apply', '--dry-run',] });
 ```
 */
function readOpenSnitchRulesTokens(
  { argv, }: { readonly argv: readonly string[]; },
): ReturnType<typeof parseArgs<OpenSnitchRulesParseConfig>> {
  try {
    return parseArgs({
      args: [...argv,],
      allowPositionals: true,
      options: OPENSNITCH_RULES_OPTIONS,
    },);
  }
  catch (error) {
    l.error(`argument error: ${String(error,)}`,);
    throw new CliUsageError(
      USAGE,
      { cause: error, },
    );
  }
}

/**
 Reports whether the command line names connection words that only `answer` accepts.

 @param port - Raw `--port` text when given.

 @param host - Raw `--host` text when given.

 @param address - Raw `--address` text when given.

 @param protocol - Raw `--protocol` text when given.

 @returns Whether any destination, host, address or protocol option is present.

 @example
 ```ts
 hasQuestionWords({ port: '443' }); // true
 ```
 */
function hasQuestionWords(
  {
    port,
    host,
    address,
    protocol,
  }: {
    readonly port?: string;
    readonly host?: string;
    readonly address?: string;
    readonly protocol?: string;
  },
): boolean {
  return (port !== undefined) || (host !== undefined)
    || (address !== undefined)
    || (protocol !== undefined);
}

/**
 Parses the arguments after `opensnitch-rules`.

 @param argv - Arguments after the subcommand name.

 @returns Validated command line.

 @throws {@link CliUsageError} when the action is unknown,
 an option is unrecognized,
 or a path is relative.

 @example
 ```ts
 parseOpenSnitchRulesArgs({ argv: ['apply', '--dry-run',] });
 ```
 */
export function parseOpenSnitchRulesArgs({ argv, }: { readonly argv: readonly string[]; },): OpenSnitchRulesArgs {
  /**
   Positionals and typed option values.
   */
  const {
    positionals,
    values,
  } = readOpenSnitchRulesTokens({ argv, },);
  /**
   Positional action and any further words.
   */
  const [action, ...extra] = positionals;
  if ((action !== 'apply') && (action !== 'status')
    && (action !== 'remove')
    && (action !== 'remove-superseded')
    && (action !== 'answer'))
    throw new CliUsageError(USAGE,);
  /**
   Command lines given with `--command-line`.
   */
  const commandLines = values['command-line'] ?? [];
  if (action === 'answer') {
    if ((extra.length === 0) && (commandLines.length === 0))
      throw new CliUsageError(USAGE,);
    if (((values['repository-root'] ?? []).length > 0) || (values['data-home'] !== undefined)
      || (values['cargo-home'] !== undefined)
      || (values['rustup-home'] !== undefined)
      || (values['backup-directory'] !== undefined)
      || (values['dry-run'] === true))
      throw new CliUsageError(USAGE,);
  }
  else {
    if (extra.length > 0)
      throw new CliUsageError(USAGE,);
    if (commandLines.length > 0)
      throw new CliUsageError(USAGE,);
    if (hasQuestionWords({
      ...(values.port === undefined ? {} : { port: values.port, }),
      ...(values.host === undefined ? {} : { host: values.host, }),
      ...(values.address === undefined ? {} : { address: values.address, }),
      ...(values.protocol === undefined ? {} : { protocol: values.protocol, }),
    },))
      throw new CliUsageError(USAGE,);
  }
  /**
   Validated connection words for an answer command,
   empty for every other action.
   */
  const questionOptions = action === 'answer'
    ? parseAnswerQuestionOptions({
      ...(values.port === undefined ? {} : { port: values.port, }),
      ...(values.host === undefined ? {} : { host: values.host, }),
      ...(values.address === undefined ? {} : { address: values.address, }),
      ...(values.protocol === undefined ? {} : { protocol: values.protocol, }),
    },)
    : {};
  return {
    action,
    ...questionOptions,
    repositoryRoots: (values['repository-root'] ?? []).map(function checkRoot(value,): string {
      return requireAbsolute({
        name: '--repository-root',
        value,
      },);
    },),
    dryRun: values['dry-run'] === true,
    programs: action === 'answer' ? extra : [],
    commandLines: action === 'answer' ? commandLines : [],
    ...(values['rules-directory'] === undefined
      ? {}
      : { rulesDirectory: requireAbsolute({
        name: '--rules-directory',
        value: values['rules-directory'],
      },), }),
    ...(values['data-home'] === undefined
      ? {}
      : { dataHome: requireAbsolute({
        name: '--data-home',
        value: values['data-home'],
      },), }),
    ...(values['cargo-home'] === undefined
      ? {}
      : { cargoHome: requireAbsolute({
        name: '--cargo-home',
        value: values['cargo-home'],
      },), }),
    ...(values['rustup-home'] === undefined
      ? {}
      : { rustupHome: requireAbsolute({
        name: '--rustup-home',
        value: values['rustup-home'],
      },), }),
    ...(values['backup-directory'] === undefined
      ? {}
      : { backupDirectory: requireAbsolute({
        name: '--backup-directory',
        value: values['backup-directory'],
      },), }),
  };
}
