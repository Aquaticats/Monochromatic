// Destroying the guest this run created.
//
// What:  refuses a name that reads as an option, destroys the named guest on the run's backend, and keeps the list of
//        what is left.

import { refuseANameThatIsNoName, } from './create-the-machine-step.ts';
import { host, } from './host-commands.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region Destroying the guest

/**
 Destroy the guest and keep the list of what is left.

 @param options - the run's options, naming the guest to destroy

 @throws Error when the name is no name, or when the destroy or the listing fails

 @example
 ```ts
 await destroy({ options, });
 ```
 */
export async function destroy(options: Options,): Promise<void> {
  // A name that reads as an option would make this ask `mvm destroy --all`, which deletes every machine mvm owns on
  // that backend, so the step refuses one before it starts anything (see `create-the-machine-step.ts`).
  refuseANameThatIsNoName({ name: options.name, },);
  await host({
    options,
    command: 'mvm',
    args: [
      ...options.backend
        .mvmArgumentWords,
      'destroy',
      options.name,
    ],
    log: 'mvm-destroy.log',
  },);
  await host({
    options,
    command: 'mvm',
    args: [
      ...options.backend
        .mvmArgumentWords,
      'list',
    ],
    log: 'mvm-list-after-destroy.log',
  },);
}

//endregion Destroying the guest
