// Naming every add-suite guest machine that still stands and the command that ends it.

//region Types

/**
 One machine the add suite could not destroy, named with its backend.
 */
export type StandingMachine = {
  readonly name: string;
  readonly backendKind: string;
};

//endregion Types

//region Words

/**
 Words naming every standing machine and the command that destroys it.

 @param machines - machines the run's failed destroys left standing

 @returns one line per standing machine, empty when none stands

 @example
 ```ts
 standingMachineWordsOf([{ name: 'guest-a', backendKind: 'beam' }]);
 ```
 */
export function standingMachineWordsOf(machines: readonly StandingMachine[],): string {
  return machines.map(function wordsOf(machine: StandingMachine,): string {
    return `machine '${machine.name}' still stands on backend '${machine.backendKind}'; end it with: mvm --backend ${machine.backendKind} destroy ${machine.name}`;
  },)
    .join('\n',);
}

/**
 A failure message with every standing machine and its ending command appended when any stands.

 @param message - the failure's own words

 @param machines - machines the run's failed destroys left standing

 @returns the message, with the standing machines appended when there are any

 @example
 ```ts
 failureTextWithStandingMachines({ message: 'the suite failed', machines: [] });
 ```
 */
export function failureTextWithStandingMachines({
  message,
  machines,
}: {
  readonly message: string;
  readonly machines: readonly StandingMachine[];
}): string {
  if (machines.length === 0)
    return message;
  /**
   The words naming every standing machine and its command.
   */
  const standingWords = standingMachineWordsOf(machines,);
  return `${message}\n${standingWords}`;
}

//endregion Words
