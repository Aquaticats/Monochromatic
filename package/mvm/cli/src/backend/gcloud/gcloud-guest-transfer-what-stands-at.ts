/**
 What stands at a path on a Google Cloud machine, asked while the machine still
 stands, for a transfer's failure words.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  maskGcloudText,
  shortProjectForm,
} from './masking.ts';
import { gcloudExec, } from './ssh.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Prints each step of the path with its type, owner and permissions, then the
 entry itself with its size, or why there is none.
 */
const LOOK_SCRIPT = '{ namei --long -- "$1"; ls --directory -l -- "$1"; } 2>&1';

/**
 What stands at a path on the machine, in the machine's own words. Only the
 project id is masked in them: the other masking would hide long file names.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @param project - project id to mask, or empty text

 @returns the words, or why the machine could not be asked

 @example
 ```ts
 await whatStandsAt({ guestPath: '/tmp/a', name: 'dev', project: '' });
 ```
 */
export async function whatStandsAt({
  guestPath,
  name,
  project,
}: {
  readonly guestPath: string;
  readonly name: string;
  readonly project: string;
},): Promise<string> {
  try {
    /**
     What looking answered. A missing file makes the command exit nonzero, and
     its words still say so.
     */
    const {
      stderr,
      stdout,
    } = await gcloudExec({
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        'sh',
        '-c',
        LOOK_SCRIPT,
        'sh',
        guestPath,
      ],
    },);
    /**
     The machine's listing with the project id shortened.
     */
    const listing = (project === '')
      ? stdout
      : stdout.split(project,)
        .join(shortProjectForm(project,),);
    return `${listing}\n${
      maskGcloudText({
        project,
        text: stderr,
      },)
    }`.trim();
  }
  catch (error: unknown) {
    /**
     Why the machine could not be asked, masked.
     */
    const why = maskGcloudText({
      project,
      text: caughtValueText(error,),
    },);
    tagged({
      tag: whatStandsAt.name,
      l,
    },)
      .warn(`could not look at ${guestPath} on ${name}: ${why}`,);
    return `the machine could not be asked: ${why}`;
  }
}
