// Turning the add-suite share plan into one rented guest per share of the plan.
//
// What:  names each plan share's guest, marks the joined modules and the library share, and refuses a plan whose
//        shares would land on the same guest name.
// Why one guest per plan share: the tests use fixed places that exist once on a system, so no two shares may share
//        a guest, and the plan's measured share count bounds how many guests run side by side.

import {
  ACCOUNT_TEST_NAME,
  type AddSuitePlan,
} from './the-add-suite-share-plan.ts';
import {
  REMOVAL_LINEAGE_ARM_MODULE_NAME,
} from './the-add-suite-selected-modules.ts';
import type {
  GuestShare,
} from './one-add-suite-guest-share.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

//region Constants

/**
 The module label of the add-family shares.
 */
export const ADD_FAMILY_SHARE_MODULE: string = 'add-family';

/**
 The module label of the delegated account share.
 */
export const ADD_ACCOUNT_SHARE_MODULE: string = 'add-account';

//endregion Constants

//region Naming one share's log folder

/**
 The log folder one share leaves its own log in, named by the index the plan gives it.

 @param index - the share index the plan gives it

 @returns the folder under the log directory

 @example
 ```ts
 shareLogFolderOf({ index: 0 }); // 'suite-share-0'
 ```
 */
export function shareLogFolderOf({
  index,
}: {
  readonly index: number;
},): string {
  return `suite-share-${String(index,)}`;
}

//endregion Naming one share's log folder

//region Naming one share's guest

/**
 The guest name one plan share gets, so every share has a guest of its own.

 A joined module or the library share is named by its number among these, counted from one in plan order.
 Its number in the whole plan would not do,
 because the plan that makes guests ahead of the archive's list can hold another number of add-family shares.
 A name made from the module's own name once passed the length Google takes for a machine (2027-01-02),
 and then no machine was made and the module's tests never ran.

 @param runName - the run's guest name prefix

 @param share - one share of the plan

 @param moduleNumber - place of this share among the joined modules and the library share, counted from one

 @returns the guest name for this share

 @example
 ```ts
 guestNameOfShare({ runName: 'zfs-suite', share: { index: 2, module: 'zfs_adoption_guest' }, moduleNumber: 1 }); // 'zfs-suite-module-1'
 ```
 */
export function guestNameOfShare({
  runName,
  share,
  moduleNumber,
}: {
  readonly runName: string;
  readonly share: {
    readonly index: number;
    readonly module: string;
  };
  readonly moduleNumber: number;
},): string {
  if (share.module === ADD_FAMILY_SHARE_MODULE)
    return `${runName}-part-${String(share.index + 1,)}`;
  if (share.module === ADD_ACCOUNT_SHARE_MODULE)
    return `${runName}-account`;
  return `${runName}-module-${String(moduleNumber,)}`;
}

/**
 Turn every share of the plan into one rented guest share.

 @param options - the run's options, whose name prefixes every guest

 @param plan - the plan the archive list and the suite-only word make

 @returns one guest share per plan share, in plan order

 @throws Error when two plan shares would name the same guest

 @example
 ```ts
 rentedSharesOfPlan({ options, plan });
 ```
 */
export function rentedSharesOfPlan({
  options,
  plan,
}: {
  readonly options: Pick<Options, 'name'>;
  readonly plan: Pick<AddSuitePlan, 'shares'>;
},): readonly GuestShare[] {
  /**
   The guest shares built so far, in plan order.
   */
  const shares: GuestShare[] = [];
  /**
   Every guest name used so far, so no two shares can share one guest.
   */
  const usedNames = new Set<string>();
  /**
   The shares that run one joined module or the library's tests, in plan order.
   */
  const moduleShares = plan.shares
    .filter(function runsOneModule(share: { readonly module: string },): boolean {
      return (share.module !== ADD_FAMILY_SHARE_MODULE) && (share.module !== ADD_ACCOUNT_SHARE_MODULE);
    },);
  for (const share of plan.shares) {
    /**
     The guest name this share asks for.
     */
    const name = guestNameOfShare({
      runName: options.name,
      share,
      moduleNumber: moduleShares.indexOf(share,) + 1,
    },);
    if (usedNames.has(name,))
      throw new Error(`two shares of the add suite would use the guest name '${name}'`,);
    usedNames.add(name,);
    /**
     Whether this share is the delegated account arm.
     */
    const accountOnly = share.module === ADD_ACCOUNT_SHARE_MODULE;
    /**
     Whether this share is one joined module or the library share.
     */
    const joinedShare = (share.module !== ADD_FAMILY_SHARE_MODULE) && (!accountOnly);
    shares.push({
      name,
      index: share.index,
      module: share.module,
      names: accountOnly ? [ACCOUNT_TEST_NAME,] : share.names,
      runsAccount: accountOnly,
      accountOnly,
      joinedShare,
      libraryShare: share.module === REMOVAL_LINEAGE_ARM_MODULE_NAME,
    },);
  }
  return shares;
}

//endregion Naming one share's guest
