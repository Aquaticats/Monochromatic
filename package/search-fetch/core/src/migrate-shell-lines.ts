/**
 Rewrites one shell start file in that shell's own syntax: drops the old provider-key lines and pins the store path.

 A line is removed only when it assigns `EXA_API_KEY` or `LINKUP_API_KEY` in that shell's export syntax; every
 unrelated line stays byte for byte.

 @module
 */

import {
  shellQuoteForShell,
  type ShellName,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

import {
  assignedNameOfLine,
  isOldCredentialName,
  STORE_PATH_NAME,
} from './migrate-shell-assignment-names.ts';
import type { ShellKind, } from './migrate-shell-files.ts';

//region Writing the pin line

/**
 Pin line that sets `ENV_LOCAL_JSON_PATH` to the store path in one shell's syntax.

 @param kind - shell syntax of the file

 @param storePath - absolute encrypted store path

 @returns the complete pin line

 @throws ShellArgumentError when the store path holds a NUL character, which no process argument can hold

 @example
 ```ts
 pinLineFor({ kind: 'fish', storePath: '/repo/.env.local.json', });
 ```
 */
export function pinLineFor({
  kind,
  storePath,
}: {
  readonly kind: ShellKind;
  readonly storePath: string;
}): string {
  /**
   Shell name the shared quoting knows for this start-file syntax.
   */
  const shell: ShellName = kind === 'posix' ? 'bash' : kind;
  /**
   Store path as one word the shell reads back as itself.
   */
  const quoted = shellQuoteForShell({
    value: storePath,
    shell,
  },);
  if (kind === 'posix')
    return `export ${STORE_PATH_NAME}=${quoted}`;
  if (kind === 'fish')
    return `set -gx ${STORE_PATH_NAME} ${quoted}`;
  return `$env:${STORE_PATH_NAME} = ${quoted}`;
}

//endregion Writing the pin line

/**
 Text one start file becomes after the migration cleans and pins it.

 @param text - current file text

 @param kind - shell syntax of the file

 @param storePath - absolute encrypted store path

 @returns rewritten text and whether it differs from the current text

 @throws ShellArgumentError when the store path holds a NUL character, which no process argument can hold

 @example
 ```ts
 cleanStartFileText({ text: '', kind: 'posix', storePath: '/repo/.env.local.json', });
 ```
 */
export function cleanStartFileText({
  text,
  kind,
  storePath,
}: {
  readonly text: string;
  readonly kind: ShellKind;
  readonly storePath: string;
}): {
  readonly text: string;
  readonly changed: boolean;
} {
  /**
   Line break the file already uses.
   */
  const lineBreak = text.includes('\r\n',) ? '\r\n' : '\n';
  /**
   Lines of the file.
   */
  const lines = text.split(lineBreak,);
  /**
   Pin line written in this shell's syntax.
   */
  const pinLine = pinLineFor({
    kind,
    storePath,
  },);
  /**
   Rewrite state gathered across the file's lines.
   */
  const state = {
    changed: false,
    hasPin: false,
    kept: [] as string[],
  };
  for (const line of lines) {
    /**
     Variable name this line assigns, empty when it assigns none.
     */
    const name = assignedNameOfLine({
      kind,
      line,
    },);
    if ((name !== '') && isOldCredentialName({ name, })) {
      state.changed = true;
      continue;
    }
    if (name === STORE_PATH_NAME) {
      state.hasPin = true;
      if (line !== pinLine)
        state.changed = true;
      state.kept
        .push(pinLine,);
      continue;
    }
    state.kept
      .push(line,);
  }
  if (!state.hasPin) {
    state.changed = true;
    // Insert before the empty tail a trailing line break leaves, so the file keeps its ending.
    if (state.kept
      .at(-1,)
      === '')
      state.kept
        .splice(
        -1,
        0,
        pinLine,
        );
    else
      state.kept
        .push(pinLine,);
  }
  return {
    text: state.kept
      .join(lineBreak,),
    changed: state.changed,
  };
}
