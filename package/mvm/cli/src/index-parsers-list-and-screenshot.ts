/**
 Command-line parsers for the `list`, `ls` and `spot-providers` commands and
 the `screenshot` command, kept out of `index-parsers-cmds.ts` for its line
 budget.

 @module
 */

import { object, } from '@optique/core/constructs';

import { message, } from '@optique/core/message';

import {
  map,
  optional,
} from '@optique/core/modifiers';

import {
  argument,
  command,
  option,
} from '@optique/core/primitives';

import { string, } from '@optique/core/valueparser';

import type {
  MvmArgs,
  SubcommandParser,
} from './index-parsers.ts';

/**
 TODO: deprecate Optique
 Value parser for VM names, displayed as NAME in help
 */
const name = string({ metavar: 'NAME', },);

/**
 TODO: deprecate Optique
 Option parser for `--prefix PREFIX`, the letters one round's machines begin with.
 */
const prefixOption = optional(
  option(
    '--prefix',
    string({ metavar: 'PREFIX', },),
    {
      description:
        message`Show only the machines whose name begins this round's own prefix, as yd-, and count the machines of other rounds without naming them; a listing printed whole names machines other rounds rented`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Parser for `list [--prefix PREFIX]`
 */
export const listCmd: SubcommandParser = command(
  'list',
  map(
    object({ prefix: prefixOption, },),
    function toListArgs(v,): MvmArgs {
      return {
        cmd: 'list',
        ...(v.prefix !== undefined ? { prefix: v.prefix, } : {}),
      };
    },
  ),
  { brief: message`Show all VMs and their state; --prefix shows only one round's own machines and counts the others without naming them`, },
);

/**
 TODO: deprecate Optique
 Parser for `ls` (hidden alias of `list`)
 */
export const lsCmd: SubcommandParser = command(
  'ls',
  map(
    object({ prefix: prefixOption, },),
    function toLsArgs(v,): MvmArgs {
      return {
        cmd: 'list',
        ...(v.prefix !== undefined ? { prefix: v.prefix, } : {}),
      };
    },
  ),
  { hidden: true, },
);

/**
 TODO: deprecate Optique
 Parser for `spot-providers`
 */
export const spotProvidersCmd: SubcommandParser = command(
  'spot-providers',
  map(
    object({},),
    function toSpotProvidersArgs(): MvmArgs {
      return { cmd: 'spotProviders', };
    },
  ),
  { brief: message`Show each spot provider this computer rented from as good or naughty, with its kept and taken-away counts and its naughty window`, },
);

/**
 TODO: deprecate Optique
 Parser for `screenshot NAME FILE`
 */
export const screenshotCmd: SubcommandParser = command(
  'screenshot',
  map(
    object({
      name: argument(name,),
      file: argument(string({ metavar: 'FILE', },),),
    },),
    function toScreenshotArgs(v,): MvmArgs {
      return {
        cmd: 'screenshot',
        file: v.file,
        name: v.name,
      };
    },
  ),
  { brief: message`Save a picture of a local guest's screen or a Hyper-V machine's screen to FILE; a guest made with --screen off, and a rented machine, have none`, },
);
