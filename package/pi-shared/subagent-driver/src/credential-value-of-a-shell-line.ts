/**
 One credential line's value from a shell reader that either knows the exact value or stops the run.

 This is the shared ending of every shell's reader: an exact value armed under the file's name, an empty value skipped, and a
 value the reader cannot give taken from the driver's own environment by name, or a stop naming the file and the line.

 @module
 */

import { SecretEnvironmentUnreadableError, } from './secret-environment-unreadable-error.ts';
import type { EnvironmentOfThisMachine, } from './secret-values-in-the-files-of-this-machine.ts';
import type { WrittenValue, } from './shell-assignments-of-a-start-up-file.ts';

/**
 One assignment the shell reader armed, named as a marker names it.
 */
export type CredentialAssignment = {
  readonly name: string;
  readonly value: string;
};

/**
 Turns one credential line's reading into a list of values to arm, which is empty for an empty value, or stops the run when
 the value cannot be known.

 @param fileName - what a marker names the file as

 @param variable - the variable's own name

 @param read - what the shell reader made of the value

 @param lineNumber - the physical line the assignment began on

 @param environment - the driver's own environment, which supplies a name the reader cannot read

 @param shellName - the shell's name for the stop message

 @returns the assignments to arm, none for an empty value

 @throws SecretEnvironmentUnreadableError when the value cannot be given and the environment holds nothing under the name

 @example
 ```ts
 const armed = credentialAssignmentsOfReading({
   fileName: '.zshrc',
   variable: 'EXAMPLE_TOKEN',
   read: { value: 'a stand-in value', },
   lineNumber: 1,
   environment: {},
   shellName: 'zsh',
 },);
 ```
 */
export function credentialAssignmentsOfReading({
  fileName,
  variable,
  read,
  lineNumber,
  environment,
  shellName,
}: {
  readonly fileName: string;
  readonly variable: string;
  readonly read: WrittenValue;
  readonly lineNumber: number;
  readonly environment: EnvironmentOfThisMachine;
  readonly shellName: string;
},): readonly CredentialAssignment[] {
  if ('value' in read) {
    return (read.value === '')
      ? []
      : [{
        name: `${fileName} ${variable}`,
        value: read.value,
      },];
  }
  /**
   What the environment this driver was started with holds under that name.
   */
  const fromTheEnvironment = environment[variable];
  if (((typeof fromTheEnvironment) === 'string') && (fromTheEnvironment.trim() !== '')) {
    return [{
      name: `${fileName} ${variable}`,
      value: fromTheEnvironment,
    },];
  }
  /**
   Why the reader could not give the value.
   */
  const why = ('computed' in read)
    ? `${shellName} computes it when it loads`
    : read.notUnderstood;
  throw new SecretEnvironmentUnreadableError({
    source: `${fileName} line ${String(lineNumber,)}`,
    cause: `the value of ${variable} is one this reader cannot give (${why}), and the environment this driver was started with does not hold ${variable} either; write the credential out in the file, or export it before the run starts`,
  },);
}
