/**
 The process-wide state one verification changes, and what it leaves of it.

 The fakes counted on 2026-12-01 answered this point two ways: `guardrail` set
 `HOME` for the duration of the verification and restored it, while `search-fetch`
 set `HOME`, changed the working folder to the throwaway folder, and restored
 neither. This package installs the throwaway folder either way, so no
 verification reads a user's Pi configuration by walking up from `HOME`, and takes
 what to leave as a value the plugin states.

 @module
 */

import { mkdtemp, } from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type { ProcessStateHandling, } from './policy.ts';

//region What a verification changed

/**
 The throwaway `HOME` a verification set, and what it leaves of it.

 @example
 ```ts
 await using state = await installProcessState({ prefix: 'pi-advisor-verify-', processState: 'home-restored' });
 ```
 */
export type VerificationProcessState = {
  /**
   Folder the verification called `HOME`.
   */
  readonly home: string;
  /**
   Puts back what the stated handling leaves of `HOME` and the working folder.
   */
  [Symbol.dispose]: () => void;
};

//endregion What a verification changed

//region Installing it

/**
 Makes a throwaway folder under the repository's scratch root and installs it as
 `HOME`, keeping the working folder where it was, or moving it there too.

 A folder under the scratch root keeps a built extension from finding a user's Pi
 configuration by walking up from `HOME`, and it is not the machine's temporary
 folder, whose device is unknowable.

 @param prefix - name prefix of the folder, saying which plugin made it

 @param processState - what the verification leaves of the state it changed, which
 is never `unchanged`, because a plugin that states that changes no state and this
 function installs one

 @returns the folder and the disposable that applies the stated handling

 @example
 ```ts
 await using state = await installProcessState({ prefix: 'pi-search-fetch-verify-', processState: 'home-and-directory-left-changed' });
 ```
 */
export async function installProcessState(
  {
    prefix,
    processState,
  }: {
    readonly prefix: string;
    readonly processState: Exclude<ProcessStateHandling, 'unchanged'>;
  },
): Promise<VerificationProcessState> {
  /**
   Folder the verification calls `HOME`.
   */
  const home = await mkdtemp(join(
    scratchRoot(),
    prefix,
  ),);
  /**
   `HOME` as the verification found it, absent when the variable was unset.
   */
  const previousHome = process.env
    .HOME;
  /**
   Working folder as the verification found it.
   */
  const previousWorkingDirectory = process.cwd();
  process.env
    .HOME = home;
  if (processState === 'home-and-directory-left-changed')
    process.chdir(home,);

  return {
    home,
    [Symbol.dispose]: function restoreProcessState(): void {
      if (processState === 'home-and-directory-left-changed')
        return;
      process.chdir(previousWorkingDirectory,);
      if (previousHome === undefined)
        Reflect.deleteProperty(
          process.env,
          'HOME',
        );
      else
        process.env
          .HOME = previousHome;
    },
  };
}

//endregion Installing it
