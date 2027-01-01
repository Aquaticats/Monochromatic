/**
 Runs the steps a plugin package declares before it bundles, through Pants, before the refresh calls the bundler itself (issue 6792).

 Which targets those are is the package's to declare and this refresh's to read, never a list of package names kept here: the
 committed Pants targets hold the answer, and `./the-pants-targets-of-a-package.ts` reads them. Each step is handed to Pants whole,
 so Pants owns the target's own dependencies, its shell and its environment.

 @module
 */

import {
  delimiter,
  join,
} from 'node:path';
import { env, } from 'node:process';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type { PiPluginBuiltFile, } from './built-files-of-the-pi-plugins.ts';
import {
  NO_SUCH_PROGRAM,
  programOnAPath,
} from './program-on-a-path.ts';
import type { RunCommand, } from './run-command.ts';
import {
  BUNDLING_TARGET_NAME,
  type DeclaredSteps,
  stepsDeclaredBeforeTheBundle,
} from './the-pants-targets-of-a-package.ts';
import { complaintAndStatusOf, } from './the-complaint-of-a-failed-command.ts';

export {
  BUNDLING_TARGET_NAME,
  type DeclaredSteps,
  stepsDeclaredBeforeTheBundle,
} from './the-pants-targets-of-a-package.ts';

//region Constants

/**
 The program that owns this repository's tasks, which runs each declared step.
 */
export const PANTS_PROGRAM = 'pants';

/**
 The folders below a checkout that hold the tools its chromapm install made, Pants among them.
 */
const CHECKOUT_TOOLCHAIN_FOLDER_PARTS: readonly string[] = [
  '.cache',
  'chromapm-bin',
];

/**
 Seconds one declared step may take. The slowest of the steps this repository's three packages declare reads a provider's live
 listing, so a step still running after two minutes is one that will not end.
 */
const STEP_SECONDS = 120;

//endregion Constants

//region Running what a package declares

/**
 Where Pants is run from, and the checkout toolchain folder its steps get first on their `PATH`.
 */
type PantsInCheckout = {
  /**
   The Pants program, the checkout's own when it has one and the name on `PATH` when it has none.
   */
  readonly command: string;

  /**
   The folder of the checkout's installed tools, which Pants-started steps search first.
   */
  readonly toolchainFolder: string;
};

/**
 Finds Pants in the checkout's own `.cache/chromapm-bin`, falling back to the name on `PATH` when the checkout has none.

 @param mainCheckout - the checkout the refresh was given

 @returns the Pants program and the checkout toolchain folder

 @example
 ```ts
 const pants = await pantsInCheckoutOf({ mainCheckout: '/repo', },);
 ```
 */
async function pantsInCheckoutOf({ mainCheckout, }: { readonly mainCheckout: string },): Promise<PantsInCheckout> {
  /**
   The folder of the checkout's installed tools.
   */
  const toolchainFolder = join(
    mainCheckout,
    ...CHECKOUT_TOOLCHAIN_FOLDER_PARTS,
  );
  /**
   The Pants the checkout holds, or no such program when it holds none.
   */
  const found = await programOnAPath({
    name: PANTS_PROGRAM,
    path: toolchainFolder,
    folder: mainCheckout,
  },);
  return {
    command: found === NO_SUCH_PROGRAM ? PANTS_PROGRAM : found,
    toolchainFolder,
  };
}

/**
 The search path a Pants-started step is given: the checkout's own toolchain folder first, then the inherited path.

 @param toolchainFolder - the folder of the checkout's installed tools

 @returns the search path

 @example
 ```ts
 const path = searchPathWithCheckoutToolchain({ toolchainFolder: '/repo/.cache/chromapm-bin', });
 ```
 */
function searchPathWithCheckoutToolchain({ toolchainFolder }: { readonly toolchainFolder: string },): string {
  /**
   The search path this process inherited.
   */
  const inherited = env.PATH;
  return ((inherited === undefined) || (inherited.length === 0))
    ? toolchainFolder
    : `${toolchainFolder}${delimiter}${inherited}`;
}

/**
 Runs one step a package declares, answering what a person is told when it did not end at 0.

 @param run - how a command is run

 @param plugin - the package whose step this is

 @param step - the Pants target address the package declared

 @param pants - the checkout's Pants program and toolchain folder

 @returns why the step did not end at 0, or nothing when it did

 @example
 ```ts
 const reason = await runOneDeclaredStep({ run, plugin, step: '//package/x:generate', pants });
 ```
 */
async function runOneDeclaredStep({
  run,
  plugin,
  step,
  pants,
}: {
  readonly run: RunCommand;
  readonly plugin: PiPluginBuiltFile;
  readonly step: string;
  readonly pants: PantsInCheckout;
},): Promise<string> {
  /**
   What Pants answered when asked to run the step, in the package's own folder.
   */
  const answered = await run({
    command: pants.command,
    words: [
      '--no-pantsd',
      'export-codegen',
      step,
    ],
    folder: plugin.folder,
    environment: {
      PATH: searchPathWithCheckoutToolchain({ toolchainFolder: pants.toolchainFolder, },),
    },
    timeoutMilliseconds: STEP_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  if (answered.killedByItsOwnBound === true) {
    return `the step "${step}" of ${plugin.name} did not end within ${String(STEP_SECONDS,)} s, so it was stopped`;
  }
  if (answered.problem !== undefined) {
    return `the step "${step}" of ${plugin.name} could not be run: ${answered.problem}`;
  }
  if (answered.status !== 0) {
    return `the step "${step}" of ${plugin.name} failed: ${complaintAndStatusOf({ answered, },)}`;
  }
  return '';
}

/**
 Runs every step a package declares before it bundles, in the order its bundling target names them, and stops at the first that does
 not end at 0.

 @param mainCheckout - the checkout the refresh was given, where Pants is found

 @param run - how a command is run

 @param plugin - the package whose steps are run

 @returns why a step did not end at 0, or nothing when every step the package declares ran

 @example
 ```ts
 const reason = await runTheStepsDeclaredBeforeTheBundle({ mainCheckout: '/repo', run, plugin, });
 ```
 */
export async function runTheStepsDeclaredBeforeTheBundle({
  mainCheckout,
  run,
  plugin,
}: {
  readonly mainCheckout: string;
  readonly run: RunCommand;
  readonly plugin: PiPluginBuiltFile;
},): Promise<string> {
  /**
   What the package declares, or why it could not be read.
   */
  const declared: DeclaredSteps = await stepsDeclaredBeforeTheBundle({
    plugin,
  },);
  if ('problem' in declared) {
    return declared.problem;
  }
  /**
   The Pants target addresses the package declares, in the order the bundling target names them.
   */
  const { steps, } = declared;
  if (steps.length === 0) {
    return '';
  }
  /**
   The checkout's Pants program and toolchain folder, read once for every step of the package.
   */
  const pants = await pantsInCheckoutOf({ mainCheckout, },);
  for (const step of steps) {
    /* oxlint-disable eslint/no-await-in-loop -- one step, then the next, in the order the package declared them: a later step reads what an earlier one wrote, so a promise per step would run them at once; see doc/lint/sequential-awaits.md */
    /**
     Why that step did not end at 0, which is empty when it did.
     */
    const reason = await runOneDeclaredStep({
      run,
      plugin,
      step,
      pants,
    },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (reason.length > 0) {
      return reason;
    }
  }
  return '';
}

//endregion Running what a package declares
