/**
 The process-wide state one verification changes, and what it puts back.

 The fakes counted on 2026-12-01 answered this point two ways: `guardrail` set
 `HOME` for the duration of the verification and restored it, while `search-fetch`
 set `HOME`, changed the working folder to the throwaway folder, and restored
 neither. This package installs the throwaway folder for a verification that asks
 for one and puts back what it found, so no verification reads a user's Pi
 configuration by walking up from `HOME` and none leaves one changed.

 @module
 */

import { mkdtemp, } from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region What a verification changed

/**
 The throwaway `HOME` a verification set, and the disposable that puts back the
 one it found.

 @example
 ```ts
 await using state = await installProcessState({ prefix: 'extension-verification-of-Advisor-extension-' });
 ```
 */
export type VerificationProcessState = {
  /**
   Folder the verification called `HOME`.
   */
  readonly home: string;
  /**
   Puts back `HOME` as the verification found it.
   */
  [Symbol.dispose]: () => void;
};

//endregion What a verification changed

//region Installing it

/**
 Makes a throwaway folder under the repository's scratch root and installs it as
 `HOME`, keeping the working folder where it was.

 A folder under the scratch root keeps a built extension from finding a user's Pi
 configuration by walking up from `HOME`, and it is not the machine's temporary
 folder, whose device is unknowable.

 @param prefix - name prefix of the folder, saying which verification made it

 @returns the folder and the disposable that puts back the `HOME` it found

 @example
 ```ts
 await using state = await installProcessState({ prefix: 'extension-verification-of-Advisor-extension-' });
 ```
 */
export async function installProcessState(
  {
    prefix,
  }: {
    readonly prefix: string;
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
  process.env
    .HOME = home;

  return {
    home,
    [Symbol.dispose]: function restoreProcessState(): void {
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
