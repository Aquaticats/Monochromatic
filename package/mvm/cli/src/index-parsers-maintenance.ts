/**
 The subcommands that make, change and remove nothing: `leftovers` names folders
 a machine left behind, and `update` refreshes the image templates.

 They live beside the subcommands that make a machine because one file of them all
 is past the length this repository allows a file, and these two share no option
 parser with the rest: a split there would have to export parsers whose optique
 types cannot be written out.

 @module
 */

// TODO: deprecate Optique
import {
  object,
} from '@optique/core/constructs';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import { map, } from '@optique/core/modifiers';
// TODO: deprecate Optique
import { command, } from '@optique/core/primitives';

import type {
  MvmArgs,
  SubcommandParser,
} from './index-parsers.ts';

//region Subcommands that make nothing

/**
 TODO: deprecate Optique
 Parser for `leftovers` -- names the folders under the vms directory that no
 machine of the chosen backend is behind, removing nothing
 */
export const leftoversCmd: SubcommandParser = command(
  'leftovers',
  map(
    object({},),
    function toLeftoversArgs(): MvmArgs {
      return { cmd: 'leftovers', };
    },
  ),
  {
    brief:
      message`Name the folders under the account's vms directory that no machine of this backend is behind, and remove nothing; \`mvm destroy <name>\` ends one name's remains`,
  },
);

/**
 TODO: deprecate Optique
 Parser for `update` -- re-downloads and rebuilds all template images
 */
export const updateCmd: SubcommandParser = command(
  'update',
  map(
    object({},),
    function toUpdateArgs(): MvmArgs {
      return { cmd: 'update', };
    },
  ),
  { brief: message`Re-download and rebuild all template images`, },
);

//endregion Subcommands that make nothing
