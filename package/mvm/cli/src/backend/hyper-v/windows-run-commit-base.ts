/**
 Refusing a Windows `run-commit` when the host has no fresh Windows base carrying
 this checkout's dev-tools recipe, naming the bake unit, the command that starts
 the bake by hand and whether a bake runs already.

 @module
 */

import {
  devToolsLockRoot,
} from '../../dev-tools-image.ts';
import {
  hostRootFolder,
  readHostText,
} from '../hosts/host-files.ts';
import type { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import { baseFolderOf, } from './base-image-facts.ts';
import { ignoreLine, } from './base-image-bake-on-host-helpers.ts';
import {
  windowsBaseBakeFailedLine,
  readWindowsBaseBakeFailure,
  NO_WINDOWS_BASE_BAKE_FAILURE,
} from './windows-base-bake-failure.ts';
import {
  baseFresh,
  listWindowsBaseCandidates,
  newestPlainOf,
  newestWholeFirst,
} from './windows-base-listing.ts';
import {
  windowsBaseDevToolsDigestOf,
} from './windows-base-dev-tools-recipe.ts';
import {
  HYPER_V_WINDOWS_BASE_BAKE_UNIT,
} from './windows-base-dev-tools-start.ts';
import { windowsToolsMakingPathOf, } from './windows-base-facts.ts';

//region Refusal

/**
 Sentinel saying no whole plain Windows base stands to carry the recipe.
 */
const NO_WINDOWS_PLAIN_BASE: unique symbol = Symbol('no whole plain Windows base stands',);

/**
 Refuses unless a fresh whole Windows base carrying this checkout's dev-tools
 recipe stands on the host.

 @param alias - SSH alias of the host

 @throws Error naming the bake unit, the manual bake command and any running bake when the base is missing

 @example
 ```ts
 await requireWindowsRunCommitBase({ alias: 'x13-win' });
 ```
 */
export async function requireWindowsRunCommitBase({
  alias,
}: {
  readonly alias: string;
},): Promise<void> {
  /**
   Root folder mvm keeps its files in on the host.
   */
  const root = hostRootFolder('windows',);
  /**
   Folder holding the Windows bases and their records.
   */
  const folder = baseFolderOf(root,);
  /**
   Whole Windows bases standing, newest first.
   */
  const whole = newestWholeFirst(await listWindowsBaseCandidates({
    alias,
    folder,
  },),);
  /**
   Folder holding this checkout's lock file, or its sentinel.
   */
  const lockRoot = await devToolsLockRoot();
  /**
   Recipe digest this checkout bakes, when a plain base and a lock stand.
   */
  const expected = await (async function expectedDigest(): Promise<string | typeof NO_LOCK_ROOT | typeof NO_WINDOWS_PLAIN_BASE> {
    if ((typeof lockRoot) === 'symbol')
      return lockRoot;
    /**
     Newest whole plain base.
     */
    const plain = newestPlainOf(whole,);
    if ((typeof plain) === 'symbol')
      return NO_WINDOWS_PLAIN_BASE;
    if (plain.record === undefined)
      return NO_WINDOWS_PLAIN_BASE;
    return await windowsBaseDevToolsDigestOf({
      plain: {
        fileName: plain.fileName,
        size: plain.record
          .size,
      },
      root: lockRoot,
    },);
  })();
  /**
   Moment this refusal judges a base's age at.
   */
  const now = Date.now();
  if ((typeof expected) === 'string') {
    /**
     Newest whole base carrying this checkout's dev-tools recipe.
     */
    const tool = whole.find(function sameRecipe(candidate,) {
      return candidate.record
        ?.digest
        === expected;
    },);
    if ((tool?.record !== undefined)
      && baseFresh({
        now,
        record: tool.record,
      },)) {
      return;
    }
  }
  /**
   Making record path a running or cut-off bake leaves on the host.
   */
  const makingPath = windowsToolsMakingPathOf(folder,);
  /**
   Text of the making record, empty when no bake runs.
   */
  const making = await readHostText({
    alias,
    os: 'windows',
    path: makingPath,
  },);
  /**
   Whether a bake or its cut-off attempt left its making record.
   */
  const bakeRuns = making.trim() !== '';
  /**
   Failure recorded by the last bake, when one stands.
   */
  const failure = await readWindowsBaseBakeFailure({
    alias,
    folder,
    onLine: ignoreLine,
  },);
  /**
   Last failure sentence, empty when none stands.
   */
  const failed = (failure === NO_WINDOWS_BASE_BAKE_FAILURE)
    ? ''
    : `; ${windowsBaseBakeFailedLine({
      alias,
      reason: failure.reason,
    },)}`;
  /**
   Bake state sentence.
   */
  const bakeState = bakeRuns
    ? `a Windows dev-tools base bake runs already on host ${alias}, or its cut-off attempt left ${makingPath}, so wait for that bake`
    : `no Windows dev-tools base bake runs on host ${alias} now`;
  /**
   Manual command starting the bake.
   */
  const manual = `env MVM_HYPER_V_WINDOWS_BASE_BAKE_HOST=${alias} mvm --backend hyper-v bake-dev-tools-template`;
  /**
   Why no base stands, in plain words.
   */
  const reason = (expected === NO_WINDOWS_PLAIN_BASE)
    ? 'no whole plain Windows base stands on the host to build the dev-tools base over'
    : (((typeof expected) === 'symbol')
      ? 'no chromapm.lock.json was found at or above the working folder, so this checkout names no Windows dev-tools recipe'
      : `no fresh whole Windows base carrying this checkout's dev-tools recipe digest ${expected} stands on the host`);
  throw new Error(`mvm run-commit --image windows needs the repository's dev tools in the Windows base, and ${reason}: ${bakeState}${failed}; start the bake by hand with '${manual}', which runs in the background unit ${HYPER_V_WINDOWS_BASE_BAKE_UNIT}.service`);
}

//endregion Refusal
