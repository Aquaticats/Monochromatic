/**
 When the manager next reads its unit files, which is what decides when a file these steps wrote counts: a manager reads a unit file
 when it first loads that unit, so a file written under a copy the manager holds is read at the manager's own next read of its files
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).

 Where that read is depends on whether the account lingers, so this module asks the one question that answers it, and the sentences that
 say when a file counts are built from its answer. `loginctl(1)`, `enable-linger`, on this workstation's installed page (`systemd 262
 (262.2-1-arch)`): "If enabled for a specific user, a user manager is spawned for the user at boot and kept around after logouts." A
 lingering account's manager survives a logout, so a login after one reads no unit file again, and only a boot or a reload a person runs
 makes it read them. An account that does not linger gets a manager at its first login and loses it when its last session ends, so the
 next login after every session has ended reads the files.

 The account asked about is the one this command runs as, which is the account whose manager every `systemctl --user` command of these
 steps asks. Nothing here changes anything: `loginctl show-user` reads a property of the login manager.

 @module
 */

import { userInfo, } from 'node:os';
import type { RunCommand, } from './run-command.ts';

//region The answer the login manager gives

/**
 What the login manager said about whether the account lingers.
 */
export type LingeringAnswer = 'yes' | 'no' | 'unreadable';

/**
 The account whose manager these steps ask, which is the one this command runs as.

 Every `systemctl --user` command of an install, a removal and a check asks that account's manager, so the copies that manager holds,
 and the moment it next reads its files, are about this account.

 @returns the account's name, as `loginctl show-user` takes it

 @example
 ```ts
 accountOfTheManager(); // 'user'
 ```
 */
function accountOfTheManager(): string {
  /**
   What the operating system says about the account this process runs as.
   */
  const account = userInfo();
  return account.username;
}

/**
 Reads whether the account lingers, which decides when its manager next reads the unit files.

 The answer is one read-only question of the login manager, and every answer other than `yes` or `no` is read as unreadable: a manager
 that refuses the question, and one that answers about no user, say nothing about this account, and a sentence that guessed either way
 would be wrong for the other.

 The question takes no bound of its own, so the bound `run-command.ts` ships for a question of the machine is what holds it: this
 workstation's own `loginctl show-user <account> --property=Linger` answered `Linger=yes` at once.

 @param run - how a command is run

 @returns `yes` for a lingering account, `no` for one that is not, and `unreadable` when the login manager did not say

 @example
 ```ts
 const lingering = await theLingeringAnswerOf({ run, },);
 ```
 */
export async function theLingeringAnswerOf({ run, }: { readonly run: RunCommand },): Promise<LingeringAnswer> {
  /**
   What the login manager answered about the account's lingering.
   */
  const answered = await run({
    command: 'loginctl',
    words: [
      'show-user',
      accountOfTheManager(),
      '--no-ask-password',
      '--property=Linger',
    ],
  },);
  if (answered.status !== 0) {
    return 'unreadable';
  }
  /**
   The one property the question asked for, as the login manager wrote it; this workstation's own answer is `Linger=yes`.
   */
  const one = answered.stdout
    .trim();
  if (one === 'Linger=yes') {
    return 'yes';
  }
  if (one === 'Linger=no') {
    return 'no';
  }
  return 'unreadable';
}

/**
 The words that say when the manager next reads its unit files, for each answer of the lingering question.

 Each sentence that says when a written file counts puts these words after `which is`, so the three answers read differently and none of
 them promises a read a login does not make.

 @param lingering - what the login manager answered about the account

 @returns the words for that answer, beginning `the next boot`, `the next login` or both

 @example
 ```ts
 whenTheManagerNextReadsItsUnitFiles({ lingering: 'yes', },); // 'the next boot'
 ```
 */
export function whenTheManagerNextReadsItsUnitFiles({ lingering, }: {
  readonly lingering: LingeringAnswer;
},): string {
  if (lingering === 'yes') {
    return 'the next boot';
  }
  if (lingering === 'no') {
    return 'the next login after every session of this account has ended, or the next boot';
  }
  return 'the next boot, or the next login after every session of this account has ended if this account does not linger'
    + ' (this machine would not say whether it does)';
}

//endregion
