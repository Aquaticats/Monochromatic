/**
 What fish's universal variables file exports, read by a reader that gives the value fish exports or refuses the line.

 A line of `~/.config/fish/fish_variables` starts with `SETUVAR`, carries `--export` when fish hands the variable to child
 programs, maybe `--path` for a colon-joined path variable, then the variable's name, a colon and the value in fish's own escape
 spelling. Fish writes a list as elements separated by the record separator `\x1e` and exports that list as space-joined text,
 or colon-joined for a path variable.

 @module
 */

import { carriesCredentialName, } from './environment-without-credentials.ts';
import type { EnvironmentOfThisMachine, } from './secret-values-in-the-files-of-this-machine.ts';
import {
  type CredentialAssignment,
  credentialAssignmentsOfReading,
} from './credential-value-of-a-shell-line.ts';
import { fishEscapeAt, } from './fish-syntax-of-a-start-up-file.ts';
import type { WrittenValue, } from './shell-assignments-of-a-start-up-file.ts';

/**
 The character fish writes between the elements of one universal variable list.
 */
const FISH_LIST_SEPARATOR = '\u001E';

/**
 Decodes one fish universal variable's encoded value.

 @param encoded - the text after the colon

 @returns the decoded value, or why this reader refuses it
 */
function decodeFishUniversalValue({ encoded, }: { readonly encoded: string },): WrittenValue {
  /**
   The characters of the value.
   */
  const characters: string[] = [];
  for (let index = 0; index < encoded.length; index += 1) {
    /**
     The character being read.
     */
    const character = encoded[index] ?? '';
    if (character !== '\\') {
      characters.push(character,);
      continue;
    }
    /**
     The escape sequence beginning at this backslash.
     */
    const escape = fishEscapeAt({
      written: encoded,
      at: index,
    },);
    if ('refused' in escape) {
      return { notUnderstood: escape.refused, };
    }
    characters.push(escape.characters,);
    index = escape.next - 1;
  }
  return { value: characters.join('',), };
}

/**
 One exported variable a line of fish's universal variables file declares.
 */
export type FishUniversalReading = {
  /**
   The variable's own name.
   */
  readonly variable: string;

  /**
   What reading the encoded value gave.
   */
  readonly read: WrittenValue;
};

/**
 Reads one line of fish's universal variables file.

 @param line - one physical line

 @returns each exported variable the line declares with its reading, or an empty list when it declares none

 @example
 ```ts
 const readings = fishUniversalLineReadings({ line: 'SETUVAR --export EXAMPLE_TOKEN:a-value', },);
 ```
 */
export function fishUniversalLineReadings({ line, }: { readonly line: string },): readonly FishUniversalReading[] {
  if (!line.startsWith('SETUVAR ',)) {
    return [];
  }
  /**
   The space-separated parts of the line, whose value part holds no raw spaces because fish escapes them.
   */
  const parts = line.split(' ',);
  /**
   The flags read so far and the place the declaration begins at.
   */
  const state = {
    index: 1,
    exported: false,
    pathVariable: false,
  };
  while ((state.index < parts.length) && (parts[state.index] ?? '').startsWith('--',)) {
    /**
     The flag at that place.
     */
    const flag = parts[state.index] ?? '';
    if (flag === '--export') {
      state.exported = true;
    }
    if (flag === '--path') {
      state.pathVariable = true;
    }
    state.index += 1;
  }
  if (!state.exported) {
    return [];
  }
  /**
   The name, colon and encoded value.
   */
  const declaration = parts.slice(state.index,)
    .join(' ',);
  /**
   Where the name ends.
   */
  const colon = declaration.indexOf(':',);
  if (colon < 1) {
    return [];
  }
  /**
   The variable's name.
   */
  const variable = declaration.slice(
    0,
    colon,
  );
  if (!carriesCredentialName({ name: variable, },)) {
    return [];
  }
  /**
   The encoded value after the colon.
   */
  const encoded = declaration.slice(colon + 1,);
  /**
   What reading the encoded value gives.
   */
  const read = decodeFishUniversalValue({ encoded, },);
  if (!('value' in read)) {
    return [{
      variable,
      read,
    },];
  }
  /**
   The separator fish exports a list with.
   */
  const joiner = state.pathVariable ? ':' : ' ';
  return [{
    variable,
    read: {
      value: read.value
        .split(FISH_LIST_SEPARATOR,)
        .join(joiner,),
    },
  },];
}

/**
 Reads every credential-named variable fish's universal variables file exports.

 @param text - the file's text

 @param fileName - what a marker names the file as

 @param environment - the environment the driver itself runs with

 @returns the assignments a marker names

 @throws SecretEnvironmentUnreadableError when a credential line is one this reader cannot give and the environment does not hold it

 @example
 ```ts
 const armed = exportedFishUniversalCredentialValues({ text, fileName: '.config/fish/fish_variables', environment: {}, },);
 ```
 */
export function exportedFishUniversalCredentialValues({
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
  /**
   The physical lines of the file.
   */
  const lines = text.split('\n',);
  for (let index = 0; index < lines.length; index += 1) {
    /**
     The line without its carriage return.
     */
    const line = (lines[index] ?? '').endsWith('\r',)
      ? (lines[index] ?? '').slice(
        0,
        -1,
      )
      : (lines[index] ?? '');
    for (const reading of fishUniversalLineReadings({ line, },)) {
      assignments.push(...credentialAssignmentsOfReading({
        fileName,
        variable: reading.variable,
        read: reading.read,
        lineNumber: index + 1,
        environment: givenEnvironment,
        shellName: 'fish',
      },),);
    }
  }
  return assignments;
}
