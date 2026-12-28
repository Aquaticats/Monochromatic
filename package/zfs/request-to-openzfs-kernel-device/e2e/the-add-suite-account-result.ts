// Checking that the delegated account arm's log proves it ran and passed.

import {
  asAccount,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  ADD_SUITE_MAIN_MODULE,
} from './the-add-suite-selected-modules.ts';
import {
  logHasPass,
  logHasSkipOrUnrun,
} from './the-add-suite-split-across-guests.ts';

//region Account result

/**
 Why the delegated account log does not prove the account arm ran, or empty text when it does.

 @param text - the pulled account log

 @param name - full nextest name of the delegated account test

 @returns a failure reason, or empty text
 */
function accountLogFailure({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
}): string {
  if (logHasSkipOrUnrun(text,))
    return 'the delegated account arm printed SKIP or UNRUN';
  if (text.includes('the zed AppArmor profile refused access during the suite',))
    return 'the zed AppArmor profile refused access during the suite';
  if (!logHasPass({
    text,
    name,
  },))
    return 'the delegated account arm wrote no PASS row';
  return '';
}

/**
 Why the delegated account result failed, or empty text when it passed.

 @param accountResult - the guest share that ran the account arm, when one did

 @returns a failure reason, or empty text

 @example
 ```ts
 accountFailureOf({});
 ```
 */
export function accountFailureOf({
  accountResult,
}: {
  readonly accountResult?: {
    readonly accountText?: string;
  };
},): string {
  /**
   The guest account log text, or empty text when the guest returned none.
   */
  const accountLog = accountResult?.accountText ?? '';
  if (accountLog === '')
    return 'the guest carrying the account arm returned no account log';
  return accountLogFailure({
    text: accountLog,
    name: `${ADD_SUITE_MAIN_MODULE}::${asAccount}`,
  },);
}

//endregion Account result
