/**
 Local folders of a Hyper-V machine's data and keypair on this computer.
 */

import { join, } from 'node:path';

import { DATA_DIR, } from '../../config.ts';
import { HYPER_V_DATA_DIR_ENV, } from './operations.ts';

/**
 Local folder holding Hyper-V machine data.

 @returns directory path

 @example
 ```ts
 hyperVDataDir();
 ```
 */
export function hyperVDataDir(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HYPER_V_DATA_DIR_ENV] ?? '').trim();
  return (override === '') ? join(
    DATA_DIR,
    'hyper-v',
  ) : override;
}

/**
 Local folder holding one machine's key.

 @param name - machine name

 @returns directory path

 @example
 ```ts
 const keyDir = hyperVMachineKeyDir('web-1');
 ```
 */
export function hyperVMachineKeyDir(name: string,): string {
  return join(
    hyperVDataDir(),
    name,
  );
}
