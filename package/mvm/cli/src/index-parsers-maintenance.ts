/**
 The maintenance subcommands: `leftovers` names what a machine or template left
 behind, `remove-template` removes one kept run-commit template, and `update`
 refreshes the image templates.

 They live beside the subcommands that make a machine because one file of them all
 is past the length this repository allows a file, and these share no option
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
import {
  map,
  withDefault,
} from '@optique/core/modifiers';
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

import { DEV_TOOLS_SYSTEMS, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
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
      message`Name the folders under the account's vms directory that no machine of this backend is behind and any kept run-commit templates, each with the command that removes it, and remove nothing`,
  },
);

/**
 TODO: deprecate Optique
 Parser for `remove-template <name>` -- removes one kept run-commit template
 that no machine uses
 */
export const removeTemplateCmd: SubcommandParser = command(
  'remove-template',
  map(
    object({ name: argument(string({ metavar: 'NAME', },),), },),
    function toRemoveTemplateArgs(v,): MvmArgs {
      return {
        cmd: 'removeTemplate',
        name: v.name,
      };
    },
  ),
  {
    brief:
      message`Remove one kept run-commit template that no machine uses, naming what was removed and exiting nonzero when it removed nothing`,
  },
);

/**
 TODO: deprecate Optique
 Parser for `remove-network <router-name>` -- removes one kept Cloud Router and
 Cloud NAT pair that mvm made
 */
export const removeNetworkCmd: SubcommandParser = command(
  'remove-network',
  map(
    object({ name: argument(string({ metavar: 'NAME', },),), },),
    function toRemoveNetworkArgs(v,): MvmArgs {
      return {
        cmd: 'removeNetwork',
        name: v.name,
      };
    },
  ),
  {
    brief:
      message`Remove one kept Cloud Router and Cloud NAT pair that mvm made, naming what was removed and exiting nonzero when it removed nothing`,
  },
);

/**
 TODO: deprecate Optique
 Parser for `remove-image <name>` -- removes one stored dev-tools image mvm made
 */
export const removeImageCmd: SubcommandParser = command(
  'remove-image',
  map(
    object({ name: argument(string({ metavar: 'NAME', },),), },),
    function toRemoveImageArgs(v,): MvmArgs {
      return {
        cmd: 'removeImage',
        name: v.name,
      };
    },
  ),
  {
    brief:
      message`Remove one stored dev-tools image mvm made, refusing an image without mvm's label`,
  },
);

/**
 TODO: deprecate Optique
 Parser for `bake-stored-image` (hidden), which a create starts in a user unit
 of its own
 */
export const bakeStoredImageCmd: SubcommandParser = command(
  'bake-stored-image',
  map(
    object({},),
    function toBakeStoredImageArgs(): MvmArgs {
      return { cmd: 'bakeStoredImage', };
    },
  ),
  {
    brief: message`Bake one stored dev-tools image in a backend that keeps one`,
    hidden: true,
  },
);

/**
 TODO: deprecate Optique
 Parser for `bake-windows-dev-tools` (hidden), which a create starts in a user
 unit of its own
 */
export const bakeWindowsDevToolsCmd: SubcommandParser = command(
  'bake-windows-dev-tools',
  map(
    object({},),
    function toBakeWindowsDevToolsArgs(): MvmArgs {
      return { cmd: 'bakeWindowsDevTools', };
    },
  ),
  {
    brief: message`Bake one Windows dev-tools layer template beside the create that started it`,
    hidden: true,
  },
);

/**
 TODO: deprecate Optique
 Parser for `bake-dev-tools-template` (hidden), which a create starts in a
 user unit of its own
 */
export const bakeDevToolsTemplateCmd: SubcommandParser = command(
  'bake-dev-tools-template',
  map(
    object({},),
    function toBakeDevToolsTemplateArgs(): MvmArgs {
      return { cmd: 'bakeDevToolsTemplate', };
    },
  ),
  {
    brief: message`Bake one local dev-tools template in the background unit a create starts`,
    hidden: true,
  },
);

/**
 TODO: deprecate Optique
 Parser for `bake-dev-tools-image` (hidden), which a create starts in a user
 unit of its own
 */
export const bakeDevToolsImageCmd: SubcommandParser = command(
  'bake-dev-tools-image',
  map(
    object({
      system: withDefault(
        option(
          '--system',
          choice(
            DEV_TOOLS_SYSTEMS,
            { metavar: 'SYSTEM', },
          ),
          {
            description:
              message`System the baked image prepares: ubuntu, the default, or cachyos`,
          },
        ),
        'ubuntu',
      ),
    },),
    function toBakeDevToolsImageArgs(v,): MvmArgs {
      return {
        cmd: 'bakeDevToolsImage',
        system: v.system,
      };
    },
  ),
  {
    brief: message`Bake one local Podman dev-tools image in the background unit a create starts`,
    hidden: true,
  },
);

/**
 TODO: deprecate Optique
 Parser for `update` -- re-downloads and rebuilds all template images, or with
 `--only-what-changed` renews only the images whose publisher, base image or
 recipe changed
 */
export const updateCmd: SubcommandParser = command(
  'update',
  map(
    object({
      'only-what-changed': withDefault(
        flag(
          '--only-what-changed',
          {
            description:
              message`Renew only what changed: download a base image only when its publisher offers other bytes, rebuild a template only when its base image or its recipe changed, and renew an aged Windows evaluation template; without this flag every image is downloaded and every template rebuilt`,
          },
        ),
        false,
      ),
    },),
    function toUpdateArgs(v,): MvmArgs {
      return {
        cmd: 'update',
        onlyWhatChanged: v['only-what-changed'],
      };
    },
  ),
  {
    brief:
      message`Re-download and rebuild all template images, or with --only-what-changed renew only the images whose source changed`,
  },
);

//endregion Subcommands that make nothing
