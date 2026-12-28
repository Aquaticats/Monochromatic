// The claims about the old in-guest route and an incomplete named build folder.
//
// What:
//  runs `zfs-add-arm` without `--add-tests-build-dir`, which must keep asking pants to build in the guest,
//  then runs `zfs-add-arm` with an empty build folder, which must be refused before any guest call.

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { runTheGuestRecipe, } from './running-the-create-step.ts';
import {
  loggedCalls,
  PANTS_CALLS,
  STAND_IN_PROGRAMS,
  WORK,
} from './the-zfs-add-tests-build-check-stands.ts';
import { hold, } from './the-claims-a-check-holds.ts';

//region The claims

/**
 Hold the claims about the old in-guest route and an incomplete named build folder.

 @throws Error when the old route or the incomplete-folder refusal no longer holds what the check claims

 @example
 ```ts
 await holdTheOldRouteAndIncompleteClaims();
 ```
 */
export async function holdTheOldRouteAndIncompleteClaims(): Promise<void> {
  await writeFile(
    PANTS_CALLS,
    '',
  );
  /**
   The arm run without `--add-tests-build-dir`, which must keep the in-guest route.
   */
  const oldRouteRun = await runTheGuestRecipe({
    scenario: {
      name: 'zfs-add-arm without a prebuilt build',
      backend: 'libvirt',
      machineName: 'guest-old',
      controls: {},
    },
    step: 'zfs-add-arm',
    standInPrograms: STAND_IN_PROGRAMS,
  },);
  /**
   Every pants call the old route logged, as one text.
   */
  const oldPantsCalls = (await loggedCalls(PANTS_CALLS,))
    .join(' ',);
  /**
   Every mvm call the old route logged, as one text.
   */
  const oldMvmCalls = oldRouteRun.calls
    .join('\n',);
  hold({
    claim: `zfs-add-arm without a build folder keeps asking pants to build in the guest (said: ${oldRouteRun.said})`,
    holds: (oldRouteRun.said === '')
      && oldPantsCalls.includes('build-add',)
      && oldPantsCalls.includes('--name guest-old',),
  },);
  hold({
    claim: 'the old route runs the in-guest cargo nextest build command and pushes no prebuilt archive',
    holds: oldMvmCalls.includes('cd /opt/zfs-step-10-repo/package/git-policy/cli',)
      && oldMvmCalls.includes('cargo nextest run --release --locked --features test-only-switches --test native_binary --test-threads 1 --no-capture --run-ignored all --color never',)
      && (!oldMvmCalls.includes('--archive-file'))
      && (!oldRouteRun.calls
        .some(function pushes(call: string,): boolean {
          return call.includes(' push ',);
        },)),
  },);
  /**
   An empty folder where no `zfs-add-build` has written anything yet.
   */
  const emptyBuildDirectory = join(
    WORK,
    'empty-add-tests-build',
  );
  await mkdir(
    emptyBuildDirectory,
    { recursive: true, },
  );
  /**
   The arm run with the empty build folder named.
   */
  const incompleteRun = await runTheGuestRecipe({
    scenario: {
      name: 'zfs-add-arm with an empty build folder',
      backend: 'libvirt',
      machineName: 'guest-empty',
      controls: {},
    },
    step: 'zfs-add-arm',
    extraArguments: [
      '--add-tests-build-dir',
      emptyBuildDirectory,
    ],
    standInPrograms: STAND_IN_PROGRAMS,
  },);
  hold({
    claim: 'an incomplete build folder is refused naming zfs-add-build before any mvm call is made',
    holds: (incompleteRun.said
      .includes('zfs-add-build',))
      && (incompleteRun.said
        .includes(emptyBuildDirectory,))
      && (incompleteRun.calls
        .length
        === 0),
  },);
}

//endregion The claims
