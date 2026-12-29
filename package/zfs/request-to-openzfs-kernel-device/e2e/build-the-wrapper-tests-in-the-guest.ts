/**
 The host command that compiles the selected wrapper tests in the guest, from the manifest-checked snapshot and with the
 guest's compiler.

 @example
 ```ts
 host(wrapperTestsBuild({ chosen, suite: 'add' }),);
 ```
 */

import { resolve, } from 'node:path';
import type { HostCommand, } from './host-commands.ts';

//region Compile the same target with the same features the tests use

/**
 The guest, its backend and the log folder the recipe selected.
 */
type BuildGuest = {
  readonly name: string;
  readonly logDir: string;
  readonly backend: { readonly mvmArgumentWords: readonly string[] };
};

/**
 Milliseconds the wrapper's build command may take before this recipe stops waiting for it.

 The command bounds the build in the guest itself: two hours for the compile and three minutes for its last answer
 (`CRATE_BUILD_TIMEOUT_MILLISECONDS` and `BUILD_FINISH_MARGIN_MILLISECONDS` in
 `package/git-policy/cli.e2e/src/check_guest_adoption_fixture.rs`). This bound only has to be longer than those, the
 upload and the command's own compile on this machine.
 */
const WRAPPER_BUILD_TIMEOUT_MS = 9_000_000;

/**
 The wrapper's guest command, which holds the snapshot, the locked compiler and the detached build.
 */
const WRAPPER_GUEST_COMMAND = '//package/git-policy/cli:e2e.mount-git-worktree-clone-datasets';

/**
 The root of this checkout. A command `pants run` starts finds its folder from here and from nowhere else.
 */
const REPOSITORY_ROOT = resolve(
  import.meta.dirname,
  '../../../..',
);

/**
 The call of the wrapper's own guest command that pushes this checkout and compiles one of its suites in the guest.

 @param chosen - guest, backend and log folder selected by the recipe

 @param suite - wrapper target and build location

 @returns the command, whose output goes to a log of its own beside the recipe's

 @example
 ```ts
 host(wrapperTestsBuild({ chosen: options, suite: 'batch' }),);
 ```
 */
export function wrapperTestsBuild({
  chosen,
  suite,
}: {
  readonly chosen: BuildGuest;
  readonly suite: 'add' | 'batch';
},): HostCommand {
  return {
    options: chosen,
    command: 'pants',
    args: [
      '--no-pantsd',
      'run',
      WRAPPER_GUEST_COMMAND,
      '--',
      `build-${suite}`,
      '--name',
      chosen.name,
      // The command runs in the wrapper's own folder, so a relative log folder would name another place there.
      '--log-dir',
      resolve(chosen.logDir,),
      ...chosen.backend
        .mvmArgumentWords,
    ],
    log: `wrapper-${suite}-build-command.log`,
    timeoutMs: WRAPPER_BUILD_TIMEOUT_MS,
    workingFolder: REPOSITORY_ROOT,
  };
}

//endregion Compile the same target with the same features the tests use

/**
 Refuse a run that names another repository for the wrapper's add, batch or sweep steps.

 Their build always pushes the checkout this recipe lives in, so another folder would be ignored and the guest would
 pass or fail the wrong source.

 @param step - step the run asked for

 @param wrapperRepository - repository the run named, or this checkout when it named none

 @throws Error naming the checkout that would be built and how to test another one

 @example
 ```ts
 refuseAnotherRepositoryForTheWrapperTests({ step: 'zfs-add-arm', wrapperRepository: '/another/checkout' }); // throws
 ```
 */
export function refuseAnotherRepositoryForTheWrapperTests({
  step,
  wrapperRepository,
}: {
  readonly step: string;
  readonly wrapperRepository: string;
},): void {
  if ((!step.startsWith('zfs-add',)) && (!step.startsWith('zfs-batch',))
    && (!step.startsWith('zfs-sweep',)))
    return;
  if (resolve(wrapperRepository,) === REPOSITORY_ROOT)
    return;
  throw new Error(
    `step '${step}' builds the wrapper from ${REPOSITORY_ROOT}, the checkout this recipe lives in, and cannot build ${wrapperRepository}. Start the recipe that lives in that checkout, without --wrapper-repository.`,
  );
}
