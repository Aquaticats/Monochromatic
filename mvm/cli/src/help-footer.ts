/**
 The last lines of `mvm --help`: the options that stand before the command, with every backend by name.

 @module
 */

// TODO: deprecate Optique
import {
  message,
  text,
  type Message,
} from '@optique/core/message';

import { BACKENDS, } from './backend/registry.ts';

/**
 Names a person may give `--backend`, in the order of the alphabet.
 */
const BACKEND_NAMES: string = Object
  .keys(BACKENDS,)
  .toSorted()
  .join('|',);

/**
 The footer of the help text.
 */
export const HELP_FOOTER: Message =
  message`Pass --verbose before the subcommand to enable debug logging. Pass --backend <${text(BACKEND_NAMES,)}> (or set MVM_BACKEND) to name the backend. There is no default. A branch scan with --live-listing and spot-providers need no backend.`;
