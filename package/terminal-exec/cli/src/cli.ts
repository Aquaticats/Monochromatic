/**
 Parses CLI arguments for `xdg-terminal-exec`.
 Supports `--app-id=VALUE`, `--title=VALUE`, `--dir=VALUE`, `--hold`,
 and `--` or `-e` to delimit the command to execute.
 
 @module
 */
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { UserOptions, } from './build-command.ts';

/**
 Logger root for terminal-exec after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l: parentLogger, },);
 ```
 */
const parentLogger = tagged({ tag: 'terminal-exec', },);

/**
 Tagged logger for this module.
 */
const l = tagged({
  tag: 'cli',
  l: parentLogger,
},);

/**
 Parses process arguments into structured user options.
 Arguments before `--` or `-e` are xdg-terminal-exec options;
 arguments after are the command to execute in the terminal.
 
 @param argv - Raw process arguments (excluding Node and script path).
 
 @returns launch options or a request that must never execute a terminal
 
 @example
 ```ts
 parseArgs({ argv: ['--title=My Shell', '--', 'bash', '-l'] })
 // { title: 'My Shell', command: ['bash', '-l'], appId: '', dir: '', hold: false }
 ```
 */
export function parseArgs(
  { argv, }: { readonly argv: readonly string[]; },
): UserOptions | 'help' | 'unsupported-preview' {
  /**
   Option accumulator mutated by the parse loop below; let because reassigned conditionally.
   */
  let appId = '';
  /**
   Same shape as appId; the parse loop populates each option in turn.
   */
  let title = '';
  /**
   Same shape as appId; the parse loop populates each option in turn.
   */
  let dir = '';
  /**
   Same shape as appId; the parse loop populates each option in turn.
   */
  let hold = false;
  /**
   Cursor into argv; advanced as options are consumed and used to slice the command remainder.
   */
  let i = 0;

  while (i < argv
    .length) {
    /**
     Current argv slot, scoped to the loop iteration.
     */
    const arg = argv[i];
    if (arg === undefined)
      break;

    if ((arg === '--') || (arg === '-e')) {
      l.debug(`found delimiter '${arg}'`,);
      i++;
      break;
    }

    // These modes of the reference script never launch the supplied command.
    // Keep them behind the same option boundary as the other launcher arguments.
    if ((arg === '--help') || (arg === '-h'))
      return 'help';
    if ((arg === '--test') || arg.startsWith('--print-',))
      return 'unsupported-preview';

    if (arg.startsWith('--app-id=',)) {
      appId = arg.slice('--app-id='.length,);
      l.debug('app ID supplied',);
      i++;
      continue;
    }

    if (arg.startsWith('--title=',)) {
      title = arg.slice('--title='.length,);
      l.debug('title supplied',);
      i++;
      continue;
    }

    if (arg.startsWith('--dir=',)) {
      dir = arg.slice('--dir='.length,);
      l.debug('working directory supplied',);
      i++;
      continue;
    }

    if (arg === '--hold') {
      hold = true;
      l.debug('hold=true',);
      i++;
      continue;
    }

    if (arg.startsWith('-',)) {
      l.debug('ignoring unknown option',);
      i++;
      continue;
    }

    /**
     First non-option argument starts the command.
     */
    l.debug('treating the first positional argument as the command',);
    break;
  }

  /**
   Remainder after the delimiter is the command to execute.
   */
  const command = argv.slice(i,);

  l.debug(`command token count: ${String(command.length,)}`,);
  /**
   Bound to a local before return so the helper-shape allowlist accepts the function-root `let` declarations above.
   */
  const result: UserOptions = {
    appId,
    title,
    dir,
    hold,
    command,
  };
  return result;
}
