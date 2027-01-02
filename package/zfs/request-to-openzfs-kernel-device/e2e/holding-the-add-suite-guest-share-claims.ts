// Holding the add-suite guest-share claims that run against stand-ins: suite option refusal, destruction and destroy failure.

import {
  GUEST_SHARE_ATTEMPTS,
} from './trying-one-add-suite-guest-share.ts';
import {
  runAOneGuestShareWithStandIn,
} from './running-a-guest-share-against-the-mvm-stand-in.ts';
import {
  runTheGuestRecipe,
} from './running-the-create-step.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';
import {
  failureTextWithStandingMachines,
} from './the-add-suite-standing-machines.ts';

//region Reading stand-in calls

/**
 Count the stand-in calls whose verb is `destroy`.

 @param calls - every call the stand-in logged

 @returns how many destroy calls the recipe made

 @example
 ```ts
 destroyCallsOf(['--backend beam destroy guest-a']); // 1
 ```
 */
function destroyCallsOf(calls: readonly string[],): number {
  /**
   Every stand-in call whose verb is destroy.
   */
  const destroyCalls = calls.filter(function isDestroy(call: string,): boolean {
    /**
     The words of one stand-in call.
     */
    const words = call.split(' ',);
    return words.includes('destroy',);
  },);
  return destroyCalls.length;
}

/**
 Count the stand-in calls whose verb is `create`.

 @param calls - every call the stand-in logged

 @returns how many create calls the recipe made

 @example
 ```ts
 createCallsOf(['--backend beam create guest-a']); // 1
 ```
 */
function createCallsOf(calls: readonly string[],): number {
  /**
   Every stand-in call whose verb is create.
   */
  const createCalls = calls.filter(function isCreate(call: string,): boolean {
    /**
     The words of one stand-in call.
     */
    const words = call.split(' ',);
    return words.includes('create',);
  },);
  return createCalls.length;
}

//endregion Reading stand-in calls

//region The guest-share claims

/**
 Hold the stand-in claims for invalid suite counts, guest destruction and a failed destroy.

 @param folder - the check's own home folder, under which the stand-in shares work

 @example
 ```ts
 await holdTheAddSuiteGuestShareClaims({ folder });
 ```
 */
export async function holdTheAddSuiteGuestShareClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The stand-in run of the removed `--suite-guests` option, which must be refused before any mvm call.
   */
  const oldGuestCount = await runTheGuestRecipe({
    scenario: {
      name: 'zfs-add-suite with the removed suite guest option',
      backend: 'libvirt',
      machineName: 'suite-guests-option',
      controls: {},
    },
    step: 'zfs-add-suite',
    extraArguments: [
      '--suite-guests',
      '5',
    ],
  },);
  /**
   The calls the old-option run made.
   */
  const oldGuestCountCalls = oldGuestCount.calls;
  /**
   What the old-option run said.
   */
  const oldGuestCountSaid = oldGuestCount.said;
  hold({
    claim: 'the removed --suite-guests option is refused while options are read, before any mvm call or create',
    holds: oldGuestCountSaid.includes('--suite-guests',)
      && (createCallsOf(oldGuestCountCalls,) === 0)
      && (oldGuestCountCalls.length === 0),
  },);
  /**
   The share that ends successfully through the stand-in `mvm`.
   */
  const endedShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-share-ends',
    ending: 'ends',
  },);
  /**
   The ending share's stand-in calls, remaining machines and result log.
   */
  const {
    calls: endedCalls,
    machines: endedMachines,
    result: endedResult,
  } = endedShare;
  /**
   The ending share's result log.
   */
  const endedLog = endedResult.log;
  hold({
    claim: 'a guest whose share ends is destroyed and leaves no machine in the store',
    holds: (destroyCallsOf(endedCalls,) >= 1)
      && (endedMachines.length === 0)
      && (endedLog.failureReason === undefined),
  },);
  hold({
    claim: 'a suite guest on a provider without a time to delete at is created without --delete-after',
    holds: (createCallsOf(endedCalls,) > 0)
      && (!endedCalls.some(function namesAnEnd(call: string,): boolean {
        return call.includes('--delete-after',);
      },)),
  },);
  /**
   The share whose guest Google Cloud makes, through the stand-in `mvm`.
   */
  const googleShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-share-at-google',
    ending: 'prepare-fails',
    backendKind: 'gcloud',
  },);
  /**
   The Google share's create calls.
   */
  const googleCreates = googleShare.calls
    .filter(function isCreate(call: string,): boolean {
      return call.split(' ',)
        .includes('create',);
    },);
  hold({
    claim: 'a suite guest at Google Cloud is created with a time after which the provider deletes it, so a killed run leaves none',
    holds: (googleCreates.length > 0)
      && googleCreates.every(function namesAnEnd(call: string,): boolean {
        /**
         The words after the option, of which the first is the time.
         */
        const [, afterTheOption = '',] = call.split(' --delete-after ',);
        /**
         The number before the unit of seconds.
         */
        const [seconds,] = afterTheOption.split('s ',);
        return Number(seconds,) > 0;
      },),
  },);
  /**
   The share that fails after its guest is created through the stand-in `mvm`.
   */
  const failedShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-share-fails',
    ending: 'prepare-fails',
  },);
  /**
   The failing share's stand-in calls, remaining machines and result log.
   */
  const {
    calls: failedCalls,
    machines: failedMachines,
    result: failedResult,
  } = failedShare;
  /**
   The failing share's result log.
   */
  const failedLog = failedResult.log;
  hold({
    claim: 'a guest whose share fails is destroyed on every attempt and leaves no machine in the store',
    holds: (createCallsOf(failedCalls,) > 0)
      && (destroyCallsOf(failedCalls,) >= createCallsOf(failedCalls,))
      && (failedMachines.length === 0)
      && (failedLog.failureReason !== undefined),
  },);
  /**
   The failed share whose destroy the stand-in answers with a refusal.
   */
  const refusedDestroyShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-destroy-refused',
    ending: 'prepare-fails',
    destroyRefusal: 'provider refused the delete',
  },);
  /**
   The refused-destroy share's result.
   */
  const { result: refusedResult, } = refusedDestroyShare;
  /**
   The refused-destroy share's result log.
   */
  const { log: refusedResultLog, } = refusedResult;
  /**
   The refused-destroy share's failure words and standing machines.
   */
  const refusedDestroyReason = refusedResultLog.failureReason ?? '';
  /**
   Every machine the refused-destroy share left standing.
   */
  const { standingMachines: refusedStanding, } = refusedResult;
  /**
   The refused-destroy share's standing machine list, empty when none stands.
   */
  const refusedDestroyStanding = refusedStanding ?? [];
  /**
   The refused-destroy share's first standing machine.
   */
  const [refusedFirst,] = refusedDestroyStanding;
  /**
   The refused-destroy share's remaining machines in the stand-in store.
   */
  const { machines: refusedMachines, } = refusedDestroyShare;
  /**
   The run error text built from the refused-destroy share's standing machines.
   */
  const refusedDestroyError = failureTextWithStandingMachines({
    message: 'the add suite failed 1 tests: zfs_add_guest::a_test',
    machines: refusedDestroyStanding,
  },);
  hold({
    claim: 'a destroy that fails after a failed attempt leaves the machine named with its ending command in the share and run errors',
    holds: (refusedMachines.length === 1)
      && (refusedDestroyStanding.length === 1)
      && (refusedFirst?.name === 'add-suite-destroy-refused')
      && (refusedFirst?.backendKind === 'beam')
      && refusedDestroyReason.includes('machine \'add-suite-destroy-refused\' still stands on backend \'beam\'',)
      && refusedDestroyReason.includes('mvm --backend beam destroy add-suite-destroy-refused',)
      && refusedDestroyError.includes('mvm --backend beam destroy add-suite-destroy-refused',),
  },);
  /**
   The share whose tests finished and whose log came back, but whose destroy the stand-in refused.
   */
  const refusedAfterTestsShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-destroy-refused-after-tests',
    ending: 'ends',
    destroyRefusal: 'provider refused the delete after tests',
  },);
  /**
   The refused-after-tests share's result.
   */
  const refusedAfterTestsResult = refusedAfterTestsShare.result;
  /**
   The refused-after-tests share's result log.
   */
  const refusedAfterTestsLog = refusedAfterTestsResult.log;
  /**
   The refused-after-tests share's log text.
   */
  const refusedAfterTestsText = refusedAfterTestsLog.text ?? '';
  /**
   The refused-after-tests share's standing machines.
   */
  const refusedAfterTestsStanding = refusedAfterTestsResult.standingMachines ?? [];
  /**
   The first machine the refused-after-tests share left standing.
   */
  const [refusedAfterTestsFirst,] = refusedAfterTestsStanding;
  hold({
    claim: 'a guest whose tests are done and log is here is not counted failed when its destroy was not confirmed',
    holds: (refusedAfterTestsLog.failureReason === undefined)
      && refusedAfterTestsText.includes('PASS [ 1.000s]',)
      && (refusedAfterTestsStanding.length === 1)
      && (refusedAfterTestsFirst?.name === 'add-suite-destroy-refused-after-tests'),
  },);
  /**
   The delegated account share whose account log came back, but whose destroy the stand-in refused.
   */
  const refusedAccountShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-account-destroy-refused',
    ending: 'ends',
    accountOnly: true,
    destroyRefusal: 'provider refused the delete of the account guest',
  },);
  /**
   The refused account share's result.
   */
  const refusedAccountResult = refusedAccountShare.result;
  /**
   The refused account share's result log.
   */
  const refusedAccountLog = refusedAccountResult.log;
  /**
   The refused account share's account log text.
   */
  const refusedAccountText = refusedAccountResult.accountText ?? '';
  /**
   The refused account share's standing machines.
   */
  const refusedAccountStanding = refusedAccountResult.standingMachines ?? [];
  /**
   The first machine the refused account share left standing.
   */
  const [refusedAccountFirst,] = refusedAccountStanding;
  hold({
    claim: 'a delegated account guest whose account log is here is not counted failed when its destroy was not confirmed',
    holds: (refusedAccountLog.failureReason === undefined)
      && refusedAccountText.includes('PASS [ 1.000s]',)
      && (refusedAccountStanding.length === 1)
      && (refusedAccountFirst?.name === 'add-suite-account-destroy-refused'),
  },);
  /**
   The share that fails in prepare, whose guest the provider took back before the first destroy.
   */
  const takenShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-guest-taken-back',
    ending: 'prepare-fails',
    destroyTakenAwayOnce: true,
  },);
  /**
   The taken-back share's calls, remaining machines and result.
   */
  const {
    calls: takenCalls,
    machines: takenMachines,
    result: takenResult,
  } = takenShare;
  /**
   The taken-back share's result log.
   */
  const takenLog = takenResult.log;
  /**
   The taken-back share's failure words.
   */
  const takenReason = takenLog.failureReason ?? '';
  /**
   Every machine the taken-back share left standing.
   */
  const takenStanding = takenResult.standingMachines ?? [];
  hold({
    claim: 'a guest the provider took back after a failed attempt is made again for each of its three tries and leaves no standing machine',
    holds: (createCallsOf(takenCalls,) === GUEST_SHARE_ATTEMPTS)
      && (takenMachines.length === 0)
      && (takenStanding.length === 0)
      && (takenLog.failureReason !== undefined)
      && (!takenReason.includes('destroying the guest also failed',))
      && (!takenReason.includes('still stands',)),
  },);
  /**
   The share whose tests finished, whose guest the provider took back before its destroy.
   */
  const takenAfterTestsShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-guest-taken-back-after-tests',
    ending: 'ends',
    destroyTakenAwayOnce: true,
  },);
  /**
   The taken-back-after-tests share's remaining machines and result.
   */
  const {
    machines: takenAfterTestsMachines,
    result: takenAfterTestsResult,
  } = takenAfterTestsShare;
  /**
   The taken-back-after-tests share's result log.
   */
  const takenAfterTestsLog = takenAfterTestsResult.log;
  /**
   The taken-back-after-tests share's log text.
   */
  const takenAfterTestsText = takenAfterTestsLog.text ?? '';
  /**
   Every machine the taken-back-after-tests share left standing.
   */
  const takenAfterTestsStanding = takenAfterTestsResult.standingMachines ?? [];
  hold({
    claim: 'a guest the provider took back after its tests are done leaves no standing machine and is not counted failed',
    holds: (takenAfterTestsMachines.length === 0)
      && (takenAfterTestsStanding.length === 0)
      && (takenAfterTestsLog.failureReason === undefined)
      && takenAfterTestsText.includes('PASS [ 1.000s]',),
  },);
  /**
   The share that fails in prepare, whose destroy is refused and whose backend listing cannot be read.
   */
  const unreadableShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'add-suite-guest-listing-unreadable',
    ending: 'prepare-fails',
    destroyRefusal: 'provider refused the delete',
    listFailsAfterDestroy: true,
  },);
  /**
   The unreadable-listing share's remaining machines and result.
   */
  const {
    machines: unreadableMachines,
    result: unreadableResult,
  } = unreadableShare;
  /**
   The unreadable-listing share's result log.
   */
  const unreadableLog = unreadableResult.log;
  /**
   The unreadable-listing share's failure words.
   */
  const unreadableReason = unreadableLog.failureReason ?? '';
  /**
   Every machine the unreadable-listing share left standing.
   */
  const unreadableStanding = unreadableResult.standingMachines ?? [];
  /**
   The first machine the unreadable-listing share left standing.
   */
  const [unreadableFirst,] = unreadableStanding;
  hold({
    claim: 'a guest whose destroy failed and whose backend listing cannot be read counts as standing and says so in its failure words',
    holds: (unreadableMachines.length === 1)
      && (unreadableStanding.length === 1)
      && (unreadableFirst?.name === 'add-suite-guest-listing-unreadable')
      && unreadableReason.includes('counts as standing',),
  },);
}

//endregion The guest-share claims
