/**
 What a fish start-up file exports, read by a reader that gives the value fish exports or refuses the line.

 The lines are read by `fish-command-line-of-a-start-up-file.ts`; this file turns each credential-named reading into a value to
 arm or a stop naming the file and the line.

 @module
 */

import type { EnvironmentOfThisMachine, } from './secret-values-in-the-files-of-this-machine.ts';
import {
  type CredentialAssignment,
  credentialAssignmentsOfReading,
} from './credential-value-of-a-shell-line.ts';
import { fishLineReadings, } from './fish-command-line-of-a-start-up-file.ts';
import { logicalFishLinesOf, } from './fish-lines-and-tokens-of-a-start-up-file.ts';

/**
 Reads every credential-named variable a fish start-up file exports, as fish exports it.

 @param text - the file's text

 @param fileName - what a marker names the file as

 @param environment - the environment the driver itself runs with

 @returns the assignments a marker names

 @throws SecretEnvironmentUnreadableError when a credential line is one this reader cannot give and the environment does not hold it

 @example
 ```ts
 const armed = exportedFishCredentialValues({ text, fileName: '.config/fish/config.fish', environment: {}, },);
 ```
 */
export function exportedFishCredentialValues({
  text,
  fileName,
  environment,
}: {
  readonly text: string;
  readonly fileName: string;
  readonly environment?: EnvironmentOfThisMachine;
},): readonly CredentialAssignment[] {
  /**
   The environment the reader looks a name up in when it cannot give the value.
   */
  const givenEnvironment: EnvironmentOfThisMachine = environment ?? {};
  /**
   The assignments read.
   */
  const assignments: CredentialAssignment[] = [];
  for (const {
    text: line,
    lineNumber,
  } of logicalFishLinesOf({ text, },)) {
    for (const reading of fishLineReadings({ line, },)) {
      assignments.push(...credentialAssignmentsOfReading({
        fileName,
        variable: reading.variable,
        read: reading.read,
        lineNumber,
        environment: givenEnvironment,
        shellName: 'fish',
      },),);
    }
  }
  return assignments;
}
