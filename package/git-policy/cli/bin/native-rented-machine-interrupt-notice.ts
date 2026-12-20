/**
 What a rented machine's call says when it is interrupted: which machine stands, and the line that deletes it.

 A call of `bin/native-rented-machine.ts` may be interrupted while a machine it made or reused still stands and is
 billed. This file holds the line a person runs to take that machine away, and the watch that prints it when a signal
 ends the call. Both stood in `bin/native-rented-machine.ts` until that file passed the linter's bound on a file's
 lines; that file's call and its tests use them from here.

 Unapproved and non-final: the owner declares completion.
 */

/**
 The command that deletes one machine, spelled as a person types it.

 @param name - the machine's name

 @param removeWords - the words that select this machine's backend on an `mvm` command

 @returns the line a person runs to take the machine away

 @example
 ```ts
 deleteRequestOf({ name: 'zh-r1', removeWords: ['--backend', 'ovh'] }); // 'mvm --backend ovh destroy zh-r1'
 ```
 */
export function deleteRequestOf({
  name,
  removeWords,
}: {
  readonly name: string;
  readonly removeWords: readonly string[];
},): string {
  return `mvm ${removeWords.join(' ',)} destroy ${name}`;
}

/**
 The signals whose arrival ends a call before its action has answered.

 The same three the guest drivers' step watch keeps (`bin/mvm-guest-live-steps.ts`): a terminal's interrupt, a request
 to stop, and a terminal that went away.
 */
const INTERRUPT_SIGNALS: readonly NodeJS.Signals[] = [
  'SIGHUP',
  'SIGINT',
  'SIGTERM',
];

/**
 The watch a call keeps so an interrupt names the machine that stands, and the way it is taken away again.
 */
export type InterruptWatch = {
  /**
   Take the watch away, which a call does as it ends so a later signal has its default action.
   */
  readonly [Symbol.dispose]: () => void;
};

/**
 Say which machine stands when this call is interrupted, and end the process the way the signal ends a program.

 A call may be interrupted while it waits for a create or a preparation, where the only thing still running is `mvm`, so
 this watch is installed for the whole call and not only around a step. The watch is installed before the guest step
 watch (`bin/mvm-guest-live-steps.ts`), so this line is printed before the step that a signal stops is named.

 @param name - the machine this call names

 @param removeWords - the words that select the machine's backend on an `mvm` command

 @param providerOf - reads the provider holding the machine when the interrupt arrives, the backend the words name by
 default

 @returns the watch, which a caller keeps with `using`

 @example
 ```ts
 using _watch = announceTheMachineOnInterrupt({ name: 'zh-r1', removeWords: ['--backend', 'ovh'] });
 ```
 */
export function announceTheMachineOnInterrupt({
  name,
  removeWords,
  providerOf = function providerOfTheWords(): string {
    return removeWords.at(1,) ?? '';
  },
}: {
  readonly name: string;
  readonly removeWords: readonly string[];
  readonly providerOf?: () => string;
},): InterruptWatch {
  /**
   Take the watch away, so the signal this handler sends itself has the action a shell expects.
   */
  function forget(): void {
    for (const signal of INTERRUPT_SIGNALS)
      process.off(
        signal,
        announced,
      );
  }

  /**
   Say which machine stands and end this process by the signal that arrived.

   @param signal - the signal that arrived
   */
  function announced(signal: NodeJS.Signals,): void {
    forget();
    console.error(`git-policy rented machine: ${signal} ended this call, so '${name}' stands on the ${providerOf()} provider; delete it with: ${deleteRequestOf({
      name,
      removeWords,
    },)}`,);
    process.kill(
      process.pid,
      signal,
    );
  }

  for (const signal of INTERRUPT_SIGNALS)
    process.on(
      signal,
      announced,
    );
  return { [Symbol.dispose]: forget, };
}
