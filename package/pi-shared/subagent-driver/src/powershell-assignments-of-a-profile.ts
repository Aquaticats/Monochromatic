/**
 What a PowerShell 7 profile exports, read by a reader that gives the value PowerShell assigns or refuses the line.

 The value is read by `powershell-value-of-a-profile.ts`; this file finds each `$env:NAME = value` line in a profile, joins a
 line continued with a backtick, and keeps the credential-named variables.

 @module
 */

import { carriesCredentialName, } from './environment-without-credentials.ts';
import type { EnvironmentOfThisMachine, } from './secret-values-in-the-files-of-this-machine.ts';
import {
  type CredentialAssignment,
  credentialAssignmentsOfReading,
} from './credential-value-of-a-shell-line.ts';
import { writtenPwshValue, } from './powershell-value-of-a-profile.ts';

/**
 The character PowerShell takes as a line continuation at the end of a line.
 */
const BACKTICK = '\u0060';

/**
 One logical line of a PowerShell profile and the physical line it began on.
 */
type PwshLogicalLine = {
  /**
   The line's text without its line break.
   */
  readonly text: string;

  /**
   The physical line it began on.
   */
  readonly lineNumber: number;
};

/**
 Splits a profile into logical lines, joining a line that ends with a backtick outside single quotes to the next.

 @param text - the file's text

 @returns each logical line with the physical line it began on
 */
function logicalPwshLinesOf({ text, }: { readonly text: string },): readonly PwshLogicalLine[] {
  /**
   The lines read and the state of the physical file being read.
   */
  const state = {
    lines: [] as PwshLogicalLine[],
    current: '',
    beganOn: 1,
    lineNumber: 1,
    inSingleQuotes: false,
    inDoubleQuotes: false,
  };
  for (let index = 0; index < text.length; index += 1) {
    /**
     The character being read.
     */
    const character = text[index] ?? '';
    /**
     The character after it.
     */
    const next = text[index + 1] ?? '';
    if ((!state.inSingleQuotes) && (!state.inDoubleQuotes)) {
      if (character === '\'') {
        state.inSingleQuotes = true;
        state.current += character;
        continue;
      }
      if (character === '"') {
        state.inDoubleQuotes = true;
        state.current += character;
        continue;
      }
      if ((character === BACKTICK) && ((next === '\n') || ((next === '\r') && (text[index + 2] === '\n')))) {
        state.lineNumber += 1;
        index += ((next === '\r') ? 2 : 1);
        continue;
      }
    }
    else if (state.inSingleQuotes) {
      if ((character === '\'') && (next === '\'')) {
        state.current += character + next;
        index += 1;
        continue;
      }
      if (character === '\'') {
        state.inSingleQuotes = false;
      }
    }
    else {
      if ((character === BACKTICK) && ((next === '\n') || ((next === '\r') && (text[index + 2] === '\n')))) {
        state.lineNumber += 1;
        index += ((next === '\r') ? 2 : 1);
        continue;
      }
      if (character === BACKTICK) {
        state.current += character + next;
        index += (next === '') ? 0 : 1;
        continue;
      }
      if (character === '"') {
        if (next === '"') {
          state.current += character + next;
          index += 1;
          continue;
        }
        state.inDoubleQuotes = false;
      }
    }
    if (character === '\n') {
      state.lines
        .push({
          text: state.current
            .endsWith('\r',) ? state.current
              .slice(
              0,
              -1,
              ) : state.current,
          lineNumber: state.beganOn,
        },);
      state.current = '';
      state.lineNumber += 1;
      state.beganOn = state.lineNumber;
      continue;
    }
    state.current += character;
  }
  if (state.current !== '') {
    state.lines
      .push({
        text: state.current,
        lineNumber: state.beganOn,
      },);
  }
  return state.lines;
}

/**
 An assignment of a PowerShell profile: the environment variable's name, then its value as written.

 The pattern is anchored at the line's start, has no nested quantifier, and each line is one line of a file this machine
 owns, so matching it is linear in the line.
 */
const PWSH_ASSIGNMENT_PATTERN =
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- reading `$env:NAME = value` from one line needs a pattern; see the comment above.
  /^\s*\$[eE][nN][vV]:(?<name>[A-Za-z_][A-Za-z0-9_]*)\s*=\s*(?<written>.*)$/u;

/**
 Reads every credential-named environment variable a PowerShell profile sets.

 @param text - the file's text

 @param fileName - what a marker names the file as

 @param environment - the environment the driver itself runs with

 @returns the assignments a marker names

 @throws SecretEnvironmentUnreadableError when a credential line is one this reader cannot give and the environment does not hold it

 @example
 ```ts
 const armed = exportedPwshCredentialValues({ text, fileName: 'profile.ps1', environment: {}, },);
 ```
 */
export function exportedPwshCredentialValues({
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
  } of logicalPwshLinesOf({ text, },)) {
    /**
     The assignment this line is, if it is one.
     */
    const assignment = PWSH_ASSIGNMENT_PATTERN.exec(line,);
    if (assignment === null) {
      continue;
    }
    /**
     The variable's name and the rest of the line.
     */
    const {
      name,
      written,
    } = assignment.groups ?? {};
    if ((name === undefined) || (written === undefined)
      || (!carriesCredentialName({ name, },))) {
      continue;
    }
    assignments.push(...credentialAssignmentsOfReading({
      fileName,
      variable: name,
      read: writtenPwshValue({ written, },),
      lineNumber,
      environment: givenEnvironment,
      shellName: 'pwsh',
    },),);
  }
  return assignments;
}
