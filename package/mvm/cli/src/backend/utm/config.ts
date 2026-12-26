/**
 Constants and tunables of the UTM backend: where UTM's command stands on the
 Mac, how long one call to it may take, and where this computer keeps the keys
 of the machines it made.

 @module
 */

import { join, } from 'node:path';

import { parseToolCommand, } from '../../libvirt-tools.ts';

import { DATA_DIR, } from '../../config.ts';

//region Tunables

/**
 Environment variable naming the `utmctl` program on the Mac, for tests whose
 stand-in is found by name on a throwaway `PATH`.
 */
export const UTMCTL_COMMAND_ENV = 'MVM_UTMCTL_COMMAND';

/**
 Environment variable naming the milliseconds one `utmctl` call may take.
 */
export const UTMCTL_TIMEOUT_ENV = 'MVM_UTMCTL_TIMEOUT_MS';

/**
 Environment variable moving this computer's UTM data folder, for throwaway
 homes in tests.
 */
export const UTM_DATA_DIR_ENV = 'MVM_UTM_DATA_DIR';

/**
 Environment variable naming the folder on the Mac holding the base, for
 throwaway hosts in tests.
 */
export const UTM_BASE_FOLDER_ENV = 'MVM_UTM_BASE_FOLDER';

/**
 Environment variable naming the command that runs `ssh` to a guest, as a JSON
 array, for tests.
 */
export const UTM_SSH_COMMAND_ENV = 'MVM_UTM_SSH_COMMAND';

/**
 Where `utmctl` stands on the Mac unless the environment names another program.
 */
const DEFAULT_UTMCTL_COMMAND = '/opt/homebrew/bin/utmctl';

/**
 Longest one `utmctl` call may take. UTM's own start answers in a few seconds
 and its address within ten; a question at the Mac's screen blocks it for ever.

 Measured in the trial of 2026-12-25 on `m1`: list 0.1 s, start 0.1 s,
 address 7.9 s, stop 0.5 s, delete 0.9 s.
 */
const DEFAULT_UTMCTL_TIMEOUT_MS = 30_000;

/**
 Where UTM's bundles stand on the Mac, on the external drive, unless the
 environment names another folder.
 */
const DEFAULT_BASE_FOLDER = '/Volumes/MacData/mvm';

//endregion Tunables

//region Readers

/**
 @returns the program and leading words that run `utmctl` on the Mac

 @example
 ```ts
 const [program] = utmctlCommand(); // '/opt/homebrew/bin/utmctl'
 ```
 */
export function utmctlCommand(): readonly [
  string,
  ...string[]
] {
  /**
   Override the environment names, empty text when unset; a JSON array of words.
   */
  const override = (process.env[UTMCTL_COMMAND_ENV] ?? '').trim();
  if (override === '')
    return [DEFAULT_UTMCTL_COMMAND,];
  return parseToolCommand({
    example: JSON.stringify(['/opt/homebrew/bin/utmctl',],),
    value: override,
    variable: UTMCTL_COMMAND_ENV,
  },);
}

/**
 @returns milliseconds one `utmctl` call may take

 @example
 ```ts
 const timeoutMs = utmctlTimeoutMs();
 ```
 */
export function utmctlTimeoutMs(): number {
  /**
   Override the environment names, empty text when unset.
   */
  const value = (process.env[UTMCTL_TIMEOUT_ENV] ?? '').trim();
  if (value === '')
    return DEFAULT_UTMCTL_TIMEOUT_MS;
  /**
   Number the variable names.
   */
  const number = Number(value,);
  if ((!Number.isInteger(number,)) || (number <= 0)) {
    throw new Error(`${UTMCTL_TIMEOUT_ENV} must be a whole number above zero`,);
  }
  return number;
}

/**
 @returns folder on this computer holding UTM keys

 @example
 ```ts
 const dir = utmDataDir();
 ```
 */
export function utmDataDir(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[UTM_DATA_DIR_ENV] ?? '').trim();
  return (override === '') ? join(
    DATA_DIR,
    'utm',
  ) : override;
}

/**
 @returns folder on the Mac holding the base and mvm's own files

 @example
 ```ts
 const root = utmBaseFolder(); // '/Volumes/MacData/mvm'
 ```
 */
export function utmBaseFolder(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[UTM_BASE_FOLDER_ENV] ?? '').trim();
  return (override === '') ? DEFAULT_BASE_FOLDER : override;
}

//endregion Readers
