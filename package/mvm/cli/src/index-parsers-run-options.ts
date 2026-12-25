/**
 Option parsers shared by `run` and `run-commit`: the report switch and
 standard input switch.

 @module
 */

// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import { withDefault, } from '@optique/core/modifiers';
// TODO: deprecate Optique
import type { Parser, } from '@optique/core/parser';
// TODO: deprecate Optique
import { flag, } from '@optique/core/primitives';

/* oxlint-disable typescript/no-explicit-any -- Parser is invariant in TState; the option parser's state type is optique's own and no caller reads it */
/**
 TODO: deprecate Optique
 Option parser for `--no-run-report`, which leaves the run report lines off
 standard error and skips measuring for callers that parse that stream.
 */
export const noRunReportOption: Parser<'sync', any, any> = withDefault(
  flag(
    '--no-run-report',
    {
      description:
        message`Leave the run report lines off standard error and skip the guest measuring and record, for a caller that parses standard error or wants no measuring cost`,
    },
  ),
  false,
);

/**
 TODO: deprecate Optique
 Option parser for `--stdin`, which hands the guest's command this process's input.
 Absent unless given, and `false` when absent, so a caller reads one boolean.
 */
export const standardInputOption: Parser<'sync', any, any> = withDefault(
  flag(
    '--stdin',
    {
      description:
        message`Hand the guest's command this process's standard input, so a command that reads its input can be given one; without it the command reads an input that is already at its end, and a command that reads its input ends at once instead of waiting for input that never comes. Over ssh only: the libvirt backend reaches its guest through the QEMU guest agent, which passes a command no input this host could write to, so that backend refuses this flag`,
    },
  ),
  false,
);
/* oxlint-enable typescript/no-explicit-any */
