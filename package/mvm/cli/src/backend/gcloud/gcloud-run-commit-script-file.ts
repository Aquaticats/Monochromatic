/**
 Writes and removes one `run-commit` guest script file on a Google Cloud
 machine, through the machine's own shell as root.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { RunCommitPort, } from '../run-commit/port.ts';
import { GcloudMachineNotFoundError, } from './find-machine.ts';
import { outputOf, } from './gcloud-guest-transfer-guest-commands.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region File

/**
 Writes one script's text to a file only its user may read.

 @param content - script text

 @param guestPath - absolute path of the file in the guest

 @param name - machine name without mvm's prefix
 */
async function writeGcloudScriptFile({
  content,
  guestPath,
  name,
}: {
  readonly content: string;
  readonly guestPath: string;
  readonly name: string;
},): Promise<void> {
  try {
    await outputOf({
      input: content,
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        'sh',
        '-c',
        'umask 077; cat > "$1"',
        'sh',
        guestPath,
      ],
    },);
  }
  catch (error: unknown) {
    if (!(error instanceof GcloudMachineNotFoundError))
      throw error;
    tagged({
      l,
      tag: writeGcloudScriptFile.name,
    },)
      .debug(`the machine ${name} is gone, so the script file ${guestPath} was not written: ${caughtValueText(error,)}`,);
  }
}

/**
 Removes the script file, also after the script failed.

 @param guestPath - absolute path of the file in the guest

 @param name - machine name without mvm's prefix
 */
async function removeGcloudScriptFile({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<void> {
  try {
    await outputOf({
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        'rm',
        '--force',
        '--',
        guestPath,
      ],
    },);
  }
  catch (error: unknown) {
    if (!(error instanceof GcloudMachineNotFoundError))
      throw error;
    tagged({
      l,
      tag: removeGcloudScriptFile.name,
    },)
      .debug(`the machine ${name} is gone, so the script file ${guestPath} need not be removed: ${caughtValueText(error,)}`,);
  }
}

/**
 The script-file operations of the Google Cloud `run-commit` port.
 */
export const gcloudRunCommitScriptFile: NonNullable<RunCommitPort['scriptFile']> = {
  remove: removeGcloudScriptFile,
  write: writeGcloudScriptFile,
};

//endregion File
