// Holding the claims that the rented add suite takes every share from the workflow's share plan.
//
// What:  compares the rented plan's words with the workflow's job selection and checks that every plan share gets a
//        guest name of its own and its own plan-index log folder.

import {
  ADD_TEST,
  JOINED_TEST,
  LIBRARY_TEST,
  rentedPlanOf,
  SAMPLE_LIST_JSON,
} from './fixture.the-rented-add-suite-world.ts';
import {
  includeJoinedModulesOf,
  type AddSuiteShare,
} from './the-add-suite-share-plan.ts';
import {
  rentedSharesOfPlan,
  shareLogFolderOf,
} from './the-add-suite-rented-shares.ts';
import type {
  GuestShare,
} from './one-add-suite-guest-share.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Checking one duplicate plan

/**
 Whether a plan whose two shares name one guest is refused.

 @returns whether the plan was refused

 @example
 ```ts
 duplicateGuestRefused(); // true
 ```
 */
function duplicateGuestRefused(): boolean {
  try {
    rentedSharesOfPlan({
      options: { name: 'suite-duplicate', },
      plan: {
        shares: [
          {
            index: 0,
            module: 'add-family',
            names: [JOINED_TEST,],
          },
          {
            index: 0,
            module: 'add-family',
            names: [JOINED_TEST,],
          },
        ],
      },
    },);
    return false;
  }
  catch (error: unknown) {
    return String(error,)
      .includes('would use the guest name',);
  }
}

//endregion Checking one duplicate plan

//region Checking a long module name

/**
 The guest names a plan with one joined module asks for, in one text.

 @param module - module that share runs

 @returns names joined by commas

 @example
 ```ts
 guestNamesOfOneModule('zfs_adoption_guest');
 ```
 */
function guestNamesOfOneModule(module: string,): string {
  return rentedSharesOfPlan({
    options: { name: 'suite-long-name', },
    plan: {
      shares: [
        {
          index: 0,
          module,
          names: [JOINED_TEST,],
        },
      ],
    },
  },)
    .map(function nameOf(share: GuestShare,): string {
      return share.name;
    },)
    .join(',',);
}

//endregion Checking a long module name

//region The plan claims

/**
 Hold the claims that the rented plan and the workflow plan choose the same shares for the same words.

 @example
 ```ts
 await holdTheAddSuiteRentedPlanClaims();
 ```
 */
export function holdTheAddSuiteRentedPlanClaims(): void {
  /**
   The empty-word plan with the joined modules left out, as the workflow's manual run makes it.
   */
  const manualPlan = rentedPlanOf({
    listJson: SAMPLE_LIST_JSON,
    suiteOnly: '',
  },);
  /**
   The manual plan's rented shares.
   */
  const manualShares = rentedSharesOfPlan({
    options: { name: 'suite-manual', },
    plan: manualPlan,
  },);
  hold({
    claim: 'the rented empty-word plan has the add family, the account share and the library share, each on a guest of its own',
    holds: (manualPlan.shares
      .map(function moduleOf(share: AddSuiteShare,): string {
        return share.module;
      },)
      .join(',',)
      === 'add-family,add-account,removal_lineage_arms')
      && (manualShares.length
        === manualPlan.shares
          .length)
      && (new Set(manualShares.map(function nameOf(share: GuestShare,): string {
        return share.name;
      },),).size === manualShares.length)
      && manualShares.every(function matchesPlan(
        share: GuestShare,
        index: number,
      ): boolean {
        return (share.index
          === manualPlan.shares[index]
            ?.index)
          && (shareLogFolderOf({ index: share.index, }) === `suite-share-${String(share.index,)}`);
      },)
      && (manualShares.at(-1,)
        ?.libraryShare
        === true),
  },);
  /**
   The module whose name grows in the next claim.
   */
  const joinedModule = 'zfs_adoption_guest';
  hold({
    claim: 'a longer module name makes no longer guest name, so no provider refuses a machine for it',
    holds: guestNamesOfOneModule(joinedModule,)
      === guestNamesOfOneModule(`${joinedModule}_${joinedModule}`,),
  },);
  /**
   The plan the joined-modules word makes with the workflow's job selection.
   */
  const joinedWordPlan = rentedPlanOf({
    listJson: SAMPLE_LIST_JSON,
    suiteOnly: 'joined-modules',
  },);
  /**
   The joined-modules word's rented shares.
   */
  const joinedWordShares = rentedSharesOfPlan({
    options: { name: 'suite-joined', },
    plan: joinedWordPlan,
  },);
  hold({
    claim: 'the joined-modules word runs only the joined modules, each on a guest of its own, and not the library or add-family shares',
    holds: includeJoinedModulesOf({
      suiteOnly: 'joined-modules',
      env: {},
    },)
      && (joinedWordPlan.shares
        .length
        === 1)
      && (joinedWordPlan.shares[0]
        ?.module
        === 'zfs_adoption_guest')
      && (joinedWordShares.length === 1)
      && (joinedWordShares[0]
        ?.joinedShare
        === true)
      && (!(joinedWordShares[0]
        ?.libraryShare
        ?? true))
      && (joinedWordPlan.names
        .join(',',)
        === JOINED_TEST),
  },);
  /**
   The plan the removal-lineage arm word makes with the workflow's job selection.
   */
  const libraryWordPlan = rentedPlanOf({
    listJson: SAMPLE_LIST_JSON,
    suiteOnly: LIBRARY_TEST.slice(LIBRARY_TEST.lastIndexOf('::',) + 2,),
  },);
  hold({
    claim: 'a suite-only word naming a removal arm runs only that library arm on its own guest',
    holds: (libraryWordPlan.shares
      .length
      === 1)
      && (libraryWordPlan.shares[0]
        ?.module
        === 'removal_lineage_arms')
      && (libraryWordPlan.names
        .join(',',)
        === LIBRARY_TEST)
      && (libraryWordPlan.wholeNames
        .length
        === 1),
  },);
  /**
   The plan where the joined modules are included by the command line flag.
   */
  const withJoinedPlan = rentedPlanOf({
    listJson: SAMPLE_LIST_JSON,
    suiteOnly: '',
    includeJoinedFlag: true,
  },);
  hold({
    claim: 'the include-joined flag, the INCLUDE_JOINED variable and a suite-only word each turn on the joined modules',
    holds: includeJoinedModulesOf({
      explicit: true,
      suiteOnly: '',
      env: {},
    },)
      && includeJoinedModulesOf({
        suiteOnly: '',
        env: { INCLUDE_JOINED: '1', },
      },)
      && includeJoinedModulesOf({
        suiteOnly: 'joined-modules',
        env: {},
      },)
      && (!includeJoinedModulesOf({
        suiteOnly: '',
        env: {},
      },))
      && withJoinedPlan.shares
        .some(function joined(share: AddSuiteShare,): boolean {
          return share.module === 'zfs_adoption_guest';
        },)
      && (withJoinedPlan.shares
        .length
        === (manualPlan.shares
          .length
          + 1)),
  },);
  /**
   The add-family test the sample archive lists and the plan selects.
   */
  const addFamilyNames = manualPlan.names
    .filter(function isAdd(name: string,): boolean {
      return name === ADD_TEST;
    },);
  hold({
    claim: 'the empty-word plan selects the add-family, account and library tests and leaves the joined module off',
    holds: (addFamilyNames.length === 1)
      && (!manualPlan.names
        .includes(JOINED_TEST,))
      && manualPlan.names
        .includes(LIBRARY_TEST,),
  },);
  hold({
    claim: 'a plan whose two shares would land on one guest name is refused instead of sharing a guest',
    holds: duplicateGuestRefused(),
  },);
}

//endregion The plan claims
