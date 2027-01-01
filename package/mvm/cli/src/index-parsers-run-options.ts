/**
 Option parsers shared by `create`, `run`, `run-commit` and `sizes`: the
 report switch, standard input switch and rental kind.

 @module
 */

// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import {
  optional,
  withDefault,
} from '@optique/core/modifiers';
// TODO: deprecate Optique
import type { Parser, } from '@optique/core/parser';
// TODO: deprecate Optique
import {
  flag,
  option,
} from '@optique/core/primitives';
// TODO: deprecate Optique
import { choice, } from '@optique/core/valueparser';
import { RENTAL_KINDS, } from './backend/rental-kind.ts';
// TODO: deprecate Optique
import { SCREEN_MODES, } from './screen-mode.ts';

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
/**
 TODO: deprecate Optique
 Option parser for `--rental KIND`: rent only a spot or an on-demand machine.
 The words come from {@link RENTAL_KINDS}, so the option's help, its value
 parser and the refusal a word it does not take earns cannot disagree.
 */
export const rentalOption: Parser<'sync', any, any> = optional(
  option(
    '--rental',
    choice(
      RENTAL_KINDS,
      { metavar: 'KIND', },
    ),
    {
      description:
        message`Rent only a machine billed this way: spot is spare capacity the provider may take back, on-demand is a machine it keeps; omitted keeps today's order at every place; a place with no such machine free refuses as it does for lack of room and --backend auto moves on, while a backend that rents nothing refuses when named alone`,
    },
  ),
);
/**
 TODO: deprecate Optique
 Option parser for `--no-spot`, which asks for the same kept machine as
 `--rental on-demand` and is refused beside `--rental spot`.
 */
export const noSpotOption: Parser<'sync', any, any> = withDefault(
  flag(
    '--no-spot',
    {
      description:
        message`Rent a machine the provider keeps and does not take back, the same as --rental on-demand; refused beside --rental spot, which asks for spare capacity the provider may take back`,
    },
  ),
  false,
);
/**
 Optional `--screen` for `create` and `run`: whether a local guest gets a video
 card `mvm screenshot` reads.
 */
export const screenOption: Parser<'sync', any, any> = optional(
  option(
    '--screen',
    choice(
      SCREEN_MODES,
      { metavar: 'MODE', },
    ),
    {
      description:
        message`Whether the guest gets a video card whose picture mvm screenshot saves: on by default for windows and reactos guests, off for Linux guests; libvirt only, and refused beside --from, because a clone keeps its source's setting`,
    },
  ),
);

/* oxlint-enable typescript/no-explicit-any */
