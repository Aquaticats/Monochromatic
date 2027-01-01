// Holding the claims that the rented add suite shares one stored OpenZFS module between its guests.
//
// What:  runs the rented suite against the stand-in `mvm` with the archive machine's module successful, failed, built
//        for another kernel, and with a caller-named `ZFS_MODULE_CACHE_DIR` matching or not matching the guest, then
//        reads every guest's `mvm push`, `mvm exec` script and the cache folder after the run.
// Why a stand-in: a real guest costs a rented machine and minutes; the recipe's choices, pushes and generated shell
//        lines are what these claims hold, and no claim about a real `mvm` or kernel rests on them.

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  ADD_ONLY_LIST_JSON,
  runSuiteInStandIn,
} from './fixture.the-rented-add-suite-world.ts';
import {
  FAILED_BUILD_REASON,
  OTHER_KERNEL,
  OTHER_OPENZFS_RELEASE,
  PINNED_OPENZFS_RELEASE,
  STAND_IN_KERNEL,
  STORED_MODULE_ARCHIVE_FILE_NAME,
  STORED_MODULE_INFO_NAME,
  cacheWithModule,
  everyGuestBuildsWithReason,
  everyGuestScriptHolds,
  modulePushCalls,
  noGuestScriptHolds,
} from './fixture.the-stored-module-suite-world.ts';
import {
  rentedAddTestsBuildScript,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';


/**
 Whether the rented archive script builds one OpenZFS module in the background beside the tests archive.

 @returns whether the script pulls the module and its info file

 @example
 ```ts
 archiveScriptHasItsShape(); // true
 ```
 */
function archiveScriptHasItsShape(): boolean {
  /**
   The archive machine's script text.
   */
  const script = rentedAddTestsBuildScript();
  return script.includes('archive_module_job=$!',)
    && script.includes(`tar --create --file /root/${STORED_MODULE_ARCHIVE_FILE_NAME}`,)
    && script.includes('cargo nextest archive --locked --features test-only-switches --lib --test native_binary --archive-file /root/add-tests.tar.zst',)
    && script.includes('wait "$archive_module_job"',)
    && script.includes(`/root/${STORED_MODULE_INFO_NAME}`,);
}

/**
 Hold the claims that the rented add suite gives every guest a matching stored module and lets others compile their own.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteStoredModuleClaims({ folder });
 ```
 */
export async function holdTheAddSuiteStoredModuleClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  hold({
    claim: 'the rented archive script builds one OpenZFS module in the background beside the add tests archive and pulls it with its info file',
    holds: archiveScriptHasItsShape(),
  },);
  /**
   The suite run whose archive machine built the module for the kernel its guests boot.
   */
  const matchedRun = await runSuiteInStandIn({
    folder,
    name: 'stored-module-matched-world',
    listJson: ADD_ONLY_LIST_JSON,
    controls: {
      'run-commit-module-ok': 'yes',
      'run-commit-module-kernel-release': STAND_IN_KERNEL,
      'run-commit-module-openzfs-release': PINNED_OPENZFS_RELEASE,
      'run-commit-module-btf-mode': 'real',
    },
  },);
  /**
   The module tar pushes of the matched run.
   */
  const matchedPushes = modulePushCalls(matchedRun.calls,);
  hold({
    claim: 'a guest given the stored module gets it pushed, tries it, loads it by the recipe load step and checks /sys/module/zfs/version against the pinned release',
    holds: (matchedRun.status === '0')
      && (matchedPushes.length
        === matchedRun.shares
          .length)
      && matchedPushes.every(function pushesIntoGuest(call: string,): boolean {
        return call.includes(' push ',)
          && call.includes('zfs-add-module.tar',);
      },)
      && everyGuestScriptHolds({
        answer: matchedRun,
        text: 'stored_module_used=yes',
      },)
      && everyGuestScriptHolds({
        answer: matchedRun,
        text: `used the stored OpenZFS ${PINNED_OPENZFS_RELEASE} module for kernel $KERNEL_RELEASE`,
      },)
      && everyGuestScriptHolds({
        answer: matchedRun,
        text: 'rm --recursive --force /opt/openzfs-2.4.4',
      },)
      && everyGuestScriptHolds({
        answer: matchedRun,
        text: 'module_step_built_zfs_version',
      },)
      && everyGuestScriptHolds({
        answer: matchedRun,
        text: `test "$(cat /sys/module/zfs/version)" = "${PINNED_OPENZFS_RELEASE}"`,
      },)
      && everyGuestScriptHolds({
        answer: matchedRun,
        text: 'modinfo --field version',
      },),
  },);
  /**
   The suite run whose guests boot another kernel than the archive machine built for.
   */
  const otherKernelRun = await runSuiteInStandIn({
    folder,
    name: 'stored-module-other-kernel-world',
    listJson: ADD_ONLY_LIST_JSON,
    controls: {
      'run-commit-module-ok': 'yes',
      'run-commit-module-kernel-release': STAND_IN_KERNEL,
      'run-commit-module-openzfs-release': PINNED_OPENZFS_RELEASE,
      'run-commit-module-btf-mode': 'real',
      'exec-stdout': OTHER_KERNEL,
    },
  },);
  hold({
    claim: 'a guest that boots another kernel gets no stored module, compiles its own and logs the kernel it was built for and the kernel it boots',
    holds: (otherKernelRun.status === '0')
      && (modulePushCalls(otherKernelRun.calls,)
        .length
        === 0)
      && noGuestScriptHolds({
        answer: otherKernelRun,
        text: 'stored_module_used',
      },)
      && everyGuestBuildsWithReason({
        answer: otherKernelRun,
        reason: `was built for kernel ${STAND_IN_KERNEL}, not ${OTHER_KERNEL}`,
      },)
      && everyGuestScriptHolds({
        answer: otherKernelRun,
        text: `building OpenZFS ${PINNED_OPENZFS_RELEASE} in the guest for kernel ${OTHER_KERNEL}`,
      },),
  },);
  /**
   The suite run whose archive machine could not build the stored module.
   */
  const failedBuildRun = await runSuiteInStandIn({
    folder,
    name: 'stored-module-failed-build-world',
    listJson: ADD_ONLY_LIST_JSON,
    controls: {
      'run-commit-module-ok': 'no',
      'run-commit-module-reason': FAILED_BUILD_REASON,
    },
  },);
  hold({
    claim: 'a failed one build never turns the suite red, pushes no stored module, and every guest compiles its own naming the failed build',
    holds: (failedBuildRun.status === '0')
      && (modulePushCalls(failedBuildRun.calls,)
        .length
        === 0)
      && noGuestScriptHolds({
        answer: failedBuildRun,
        text: 'stored_module_used',
      },)
      && everyGuestBuildsWithReason({
        answer: failedBuildRun,
        reason: FAILED_BUILD_REASON,
      },)
      && everyGuestScriptHolds({
        answer: failedBuildRun,
        text: `building OpenZFS ${PINNED_OPENZFS_RELEASE} in the guest for kernel ${STAND_IN_KERNEL}`,
      },),
  },);
  /**
   A caller-named cache folder holding a module built for the guest's kernel and the pinned OpenZFS release.
   */
  const rightCache = await cacheWithModule({
    folder: join(
      folder,
      'cache-right',
    ),
    info: {
      ok: true,
      kernelRelease: STAND_IN_KERNEL,
      openZfsRelease: PINNED_OPENZFS_RELEASE,
      btfMode: 'real',
      reason: '',
    },
  },);
  /**
   The suite run that restores that cache folder, with the archive machine's module failed.
   */
  const cacheRightRun = await runSuiteInStandIn({
    folder,
    name: 'stored-module-cache-right-world',
    listJson: ADD_ONLY_LIST_JSON,
    controls: {
      'run-commit-module-ok': 'no',
      'run-commit-module-reason': FAILED_BUILD_REASON,
    },
    extraEnvironment: { ZFS_MODULE_CACHE_DIR: rightCache, },
  },);
  /**
   The module tar pushes of the cache run.
   */
  const cacheRightPushes = modulePushCalls(cacheRightRun.calls,);
  hold({
    claim: 'a module folder the caller names in ZFS_MODULE_CACHE_DIR is used when it holds the right kernel and OpenZFS release',
    holds: (cacheRightRun.status === '0')
      && (cacheRightPushes.length
        === cacheRightRun.shares
          .length)
      && cacheRightPushes.every(function pushesCachedTar(call: string,): boolean {
        return call.includes(join(
          rightCache,
          STORED_MODULE_ARCHIVE_FILE_NAME,
        ),);
      },)
      && everyGuestScriptHolds({
        answer: cacheRightRun,
        text: 'stored_module_used=yes',
      },)
      && everyGuestScriptHolds({
        answer: cacheRightRun,
        text: `used the stored OpenZFS ${PINNED_OPENZFS_RELEASE} module for kernel $KERNEL_RELEASE`,
      },),
  },);
  /**
   A caller-named cache folder whose module states another OpenZFS release.
   */
  const wrongOpenZfsCache = await cacheWithModule({
    folder: join(
      folder,
      'cache-wrong-openzfs',
    ),
    info: {
      ok: true,
      kernelRelease: STAND_IN_KERNEL,
      openZfsRelease: OTHER_OPENZFS_RELEASE,
      btfMode: 'real',
      reason: '',
    },
  },);
  /**
   The suite run that restores the cache whose OpenZFS release is not the pinned one.
   */
  const cacheWrongRun = await runSuiteInStandIn({
    folder,
    name: 'stored-module-cache-wrong-openzfs-world',
    listJson: ADD_ONLY_LIST_JSON,
    controls: {
      'run-commit-module-ok': 'no',
      'run-commit-module-reason': FAILED_BUILD_REASON,
    },
    extraEnvironment: { ZFS_MODULE_CACHE_DIR: wrongOpenZfsCache, },
  },);
  hold({
    claim: 'a stored module built for another OpenZFS release is refused and the guest compiles its own naming both releases',
    holds: (cacheWrongRun.status === '0')
      && (modulePushCalls(cacheWrongRun.calls,)
        .length
        === 0)
      && noGuestScriptHolds({
        answer: cacheWrongRun,
        text: 'stored_module_used',
      },)
      && everyGuestBuildsWithReason({
        answer: cacheWrongRun,
        reason: `was built for OpenZFS ${OTHER_OPENZFS_RELEASE}, not ${PINNED_OPENZFS_RELEASE}`,
      },),
  },);
  /**
   An empty caller-named cache folder the suite itself fills from the archive machine's module.
   */
  const stagedCache = join(
    folder,
    'cache-staged',
  );
  await mkdir(
    stagedCache,
    { recursive: true, },
  );
  /**
   The suite run whose guests use the module staged in the caller's cache.
   */
  const stagedRun = await runSuiteInStandIn({
    folder,
    name: 'stored-module-staged-world',
    listJson: ADD_ONLY_LIST_JSON,
    controls: {
      'run-commit-module-ok': 'yes',
      'run-commit-module-kernel-release': STAND_IN_KERNEL,
      'run-commit-module-openzfs-release': PINNED_OPENZFS_RELEASE,
      'run-commit-module-btf-mode': 'real',
    },
    extraEnvironment: { ZFS_MODULE_CACHE_DIR: stagedCache, },
  },);
  /**
   The staged info text read back from the caller's cache folder.
   */
  const stagedInfo = await readFile(
    join(
      stagedCache,
      STORED_MODULE_INFO_NAME,
    ),
    'utf8',
  );
  /**
   The module tar pushes of the staged run.
   */
  const stagedPushes = modulePushCalls(stagedRun.calls,);
  hold({
    claim: 'the module built once on the archive machine is staged with its info into the caller cache folder so a GitHub job keeps it between runs',
    holds: (stagedRun.status === '0')
      && stagedInfo.includes(`openzfs_release=${PINNED_OPENZFS_RELEASE}`,)
      && stagedInfo.includes(`kernel_release=${STAND_IN_KERNEL}`,)
      && stagedInfo.includes('ok=yes',)
      && (stagedPushes.length
        === stagedRun.shares
          .length)
      && stagedPushes.every(function pushesStagedTar(call: string,): boolean {
        return call.includes(join(
          stagedCache,
          STORED_MODULE_ARCHIVE_FILE_NAME,
        ),);
      },),
  },);
}
