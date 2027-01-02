/**
 Subcommand parsers for `destroy`, and for its hidden `rm` alias: one word that
 names the machines to end, `--by` to say how that word is read, or `--all`.

 `--by` takes exactly one of `id`, `name` and `run-name`, at most once, so the
 grammar itself refuses a second reading and a reading that is neither. Which
 readings a backend
 honours is the backend's to decide; the parser only spells the two words.

 @module
 */

// TODO: deprecate Optique
import {
  object,
  or,
} from '@optique/core/constructs';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import {
  map,
  optional,
  withDefault,
} from '@optique/core/modifiers';
// TODO: deprecate Optique
import type { Parser, } from '@optique/core/parser';
// TODO: deprecate Optique
import {
  argument,
  command,
  flag,
  option,
} from '@optique/core/primitives';
// TODO: deprecate Optique
import {
  choice,
  string,
} from '@optique/core/valueparser';

import type { MvmArgs, } from './index-parsers.ts';

/**
 TODO: deprecate Optique
 Subcommand parser producing {@link MvmArgs}.
 Uses `any` for TState because Parser is invariant in TState
 and the deeply-nested state types are opaque implementation details.
 */
// oxlint-disable-next-line typescript/no-explicit-any -- Parser is invariant in TState; opaque nested state types can't use unknown
type SubcommandParser = Parser<'sync', MvmArgs, any>;

//region The one word and its reading

/**
 TODO: deprecate Optique
 Value parser for the word a destroy names its machines by, displayed as NAME.
 */
const name = string({ metavar: 'NAME', },);

/**
 TODO: deprecate Optique
 Option parser for `--by READING`, which says how a destroy reads its one word.
 */
const byOption = optional(
  option(
    '--by',
    choice(
      [
        'id',
        'name',
        'run-name',
      ],
      { metavar: 'READING', },
    ),
    {
      description:
        message`Which reading the one word of a destroy takes: id, the machine's provider identifier, which only the OVHcloud backend reads; name, every machine the project's listing holds under that name on OVHcloud and the one machine of that name on every other backend; or run-name, every Google Cloud machine a run-commit of that name made, which only the Google Cloud backend reads. With no --by, a word that fits one reading is read that way, and a word that is both a machine's name and another machine's identifier is refused with the two commands that settle it`,
    },
  ),
);

//endregion The one word and its reading

//region The all form's words

/**
 TODO: deprecate Optique
 Option parser for `--prefix PREFIX`, the round's machines a sweep ends.
 */
const destroyPrefixOption = optional(
  option(
    '--prefix',
    string({ metavar: 'PREFIX', },),
    {
      description:
        message`With --all, end only the machines whose name begins this round's own prefix, as yd-, with or without mvm- in front`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Flag parser for `--no-enforce-one-round`, which ends every machine on purpose.
 */
const noEnforceOneRoundOption = withDefault(
  flag(
    '--no-enforce-one-round',
    {
      description:
        message`With --all, end every managed VM even though no prefix names one round`,
    },
  ),
  false,
);

//endregion The all form's words

//region The two forms

/**
 TODO: deprecate Optique
 Parser for `destroy --all` -- destroys every managed VM
 */
const destroyAllParser = map(
  object({
    all: flag(
      '--all',
      { description: message`Destroy the machines of one round; write --prefix to name that round, or --no-enforce-one-round to end every managed VM`, },
    ),
    by: byOption,
    noEnforceOneRound: noEnforceOneRoundOption,
    prefix: destroyPrefixOption,
  },),
  function toDestroyAllArgs(v,): MvmArgs {
    return {
      cmd: 'destroy',
      all: true,
      ...(v.by === undefined ? {} : { by: v.by, }),
      ...(v.noEnforceOneRound ? { noEnforceOneRound: true, } : {}),
      ...(v.prefix === undefined ? {} : { prefix: v.prefix, }),
    };
  },
);

/**
 TODO: deprecate Optique
 Parser for `destroy [--by id|name] <word>` -- destroys the machines one word names
 */
const destroyNameParser = map(
  object({
    name: argument(name,),
    by: byOption,
    noEnforceOneRound: noEnforceOneRoundOption,
    prefix: destroyPrefixOption,
  },),
  function toDestroyNameArgs(v,): MvmArgs {
    return {
      cmd: 'destroy',
      name: v.name,
      all: false,
      ...(v.by === undefined ? {} : { by: v.by, }),
      ...(v.noEnforceOneRound ? { noEnforceOneRound: true, } : {}),
      ...(v.prefix === undefined ? {} : { prefix: v.prefix, }),
    };
  },
);

/**
 TODO: deprecate Optique
 Parser for sweep words that stand without --all, so their refusal names both ways on.
 */
const destroySweepWordsParser = map(
  object(
    {
      by: byOption,
      noEnforceOneRound: noEnforceOneRoundOption,
      prefix: destroyPrefixOption,
    },
    { hidden: true, },
  ),
  function toDestroySweepWordsArgs(v,): MvmArgs {
    return {
      cmd: 'destroy',
      all: false,
      ...(v.by === undefined ? {} : { by: v.by, }),
      ...(v.noEnforceOneRound ? { noEnforceOneRound: true, } : {}),
      ...(v.prefix === undefined ? {} : { prefix: v.prefix, }),
    };
  },
);

/**
 TODO: deprecate Optique
 Parser for `destroy`
 */
export const destroyCmd: SubcommandParser = command(
  'destroy',
  or(
    destroySweepWordsParser,
    destroyAllParser,
    destroyNameParser,
  ),
  { brief: message`Stop and delete the machines one word names: on OVHcloud --by name ends every machine the listing holds under the name and --by id ends the one machine with that identifier; on Google Cloud --by run-name ends every machine a run-commit of that name made; --all ends nothing without --prefix, which ends one round's machines, or --no-enforce-one-round, which ends every managed VM`, },
);

/**
 TODO: deprecate Optique
 Parser for `rm` (hidden alias of `destroy`)
 */
export const rmCmd: SubcommandParser = command(
  'rm',
  or(
    destroySweepWordsParser,
    destroyAllParser,
    destroyNameParser,
  ),
  { hidden: true, },
);

//endregion The two forms
