#!/usr/bin/env node

/**
 Command that checks what the conversation layer returns for a Claude Code
 session file against one request of that file's own request log. It prints
 counts, kinds and a verdict only, never session text, and exits non-zero on
 disagreement or when no request can be compared.
 
 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { parseArgs, } from 'node:util';

import { REQUEST_SELECTORS, } from './api-request-log-reading.ts';
import {
  EXIT_AGREEMENT,
  EXIT_NOT_COMPARABLE,
  exitStatusOfReport,
  parseRequestSelector,
  reportTextOf,
} from './check-session-transcript-against-request-log.ts';
import { compareSessionTranscriptAgainstRequestLog, } from './conversation-against-request-log.ts';

/**
 Fixed usage text printed for `--help`.
 */
const USAGE_TEXT = [
  'Usage: session-transcript-check-against-request-log [options] <session-file>',
  '',
  'Compares the conversation layer with one request from the session file\'s own request log.',
  'Prints a JSON report of counts and kinds only and never prints session text.',
  '',
  'Options:',
  '  --session-file <path>   Session JSONL file (alternatively the first positional argument)',
  `  --request <selector>    Which request to compare: ${REQUEST_SELECTORS.join(', ')}`,
  '                          (default: latest)',
  '  --help                  Print this help and exit',
  '',
  'Exit status: 0 agreement, 1 disagreement, 2 no comparable request or usage error.',
  '',
].join('\n',);

/**
 Reads the session file path and selector from command-line arguments.

 @param argv - arguments after the script path

 @returns session path, canonical selector, or a help request

 @throws Error when arguments are missing, conflicting or unsupported
 */
function parseCommandArguments({ argv, }: {
  readonly argv: readonly string[];
},): Readonly<{
  readonly help: boolean;
  readonly sessionFile?: string;
  readonly selector?: ReturnType<typeof parseRequestSelector>;
}> {
  /**
   Parsed options and positionals.
   */
  const parsed = parseArgs({
    args: [...argv,],
    allowPositionals: true,
    options: {
      'session-file': { type: 'string', },
      request: { type: 'string', },
      help: {
        type: 'boolean',
        default: false,
      },
    },
  },);
  if (parsed.values
    .help) return { help: true, };
  /**
   Session file named by option, when present.
   */
  const optionFile = parsed.values['session-file'];
  /**
   First positional argument, when present.
   */
  const [positionalFile,] = parsed.positionals;
  if ((optionFile !== undefined) && (positionalFile !== undefined)) {
    throw new Error('Name the session file once: either --session-file <path> or one positional path.',);
  }
  if (parsed.positionals
    .length
    > 1) {
    throw new Error('Pass one session file path.',);
  }
  /**
   Session file path chosen from the option or positional.
   */
  const sessionFile = optionFile ?? positionalFile;
  if ((sessionFile === undefined) || (sessionFile.length === 0)) {
    throw new Error('Name a session file path, either as the first positional argument or with --session-file <path>.',);
  }
  /**
   Request selector text, defaulting to the latest request.
   */
  const selectorText = parsed.values
    .request
    ?? 'latest';
  return {
    help: false,
    sessionFile,
    selector: parseRequestSelector({ value: selectorText, },),
  };
}

/**
 Runs the command and returns its process exit status.

 @param argv - arguments after the script path

 @returns process exit status
 */
async function main({ argv, }: {
  readonly argv: readonly string[];
},): Promise<number> {
  try {
    /**
     Parsed arguments of this invocation.
     */
    const parsed = parseCommandArguments({ argv, },);
    if (parsed.help) {
      process.stdout
        .write(USAGE_TEXT,);
      return EXIT_AGREEMENT;
    }
    if ((parsed.sessionFile === undefined) || (parsed.selector === undefined)) {
      process.stderr
        .write(USAGE_TEXT,);
      return EXIT_NOT_COMPARABLE;
    }
    /**
     Report of the comparison.
     */
    const report = await compareSessionTranscriptAgainstRequestLog({
      transcriptPath: parsed.sessionFile,
      selector: parsed.selector,
    },);
    process.stdout
      .write(reportTextOf({ report, },),);
    return exitStatusOfReport({ report, },);
  }
  catch (error: unknown) {
    process.stderr
      .write(`Could not check the session file: ${caughtValueText(error,)}\n`,);
    return EXIT_NOT_COMPARABLE;
  }
}

process.exitCode = await main({ argv: process.argv
  .slice(2,), },);
