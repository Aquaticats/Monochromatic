/**
 The one executable file a `run-commit` setup writes in its guest, naming
 the account and checkout its command runs in, so a typed `exec` starts
 there. The setup runs as root, writes beside the file and renames over it,
 so a later run with another account wins.

 @module
 */

import { START_WHERE_THE_RUN_WORKED_PATH, } from '../../exec-shell.ts';

//region Helpers

/**
 One word quoted so a POSIX shell reads it back as that word alone.

 @param word - one shell word

 @returns the quoted word

 @example
 ```ts
 quotedWord(`it's`); // `'it'\''s'`
 ```
 */
function quotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

//endregion Helpers

//region Script

/**
 The start file's text for one account and checkout.

 Root is reached with `sudo` from any other account. Another account is
 reached with `runuser` from root, and with `sudo --user` from any other
 account that is not already that account. The person's line arrives as
 the file's first argument and runs unchanged, so its words, streams,
 standard input and exit status are as typed.

 @param account - account the run's command runs as

 @param directory - checkout folder the run's command runs in

 @returns the file's text, without a trailing newline

 @example
 ```ts
 startFileScriptOf({ account: 'root', directory: '/root/mvm-run-commit/repository' });
 ```
 */
export function startFileScriptOf({
  account,
  directory,
}: {
  readonly account: string;
  readonly directory: string;
}): string {
  /**
   The file's lines: its shebang, the account switch, the folder, the line.
   */
  const lines = [
    '#!/bin/sh',
    ...((account === 'root')
      ? ['[ "$(id -u)" = 0 ] || exec sudo --non-interactive -- "$0" "$1"',]
      : [
        `[ "$(id -u)" = 0 ] && exec runuser --user ${quotedWord(account,)} -- "$0" "$1"`,
        `[ "$(id -un)" = ${quotedWord(account,)} ] || exec sudo --non-interactive --user ${quotedWord(account,)} -- "$0" "$1"`,
      ]),
    `cd -- ${quotedWord(directory,)} || exit 1`,
    'exec sh -c "$1"',
  ];
  return lines.join('\n',);
}

/**
 Shell lines a `run-commit` setup runs, as root, to write the start file
 beside its path and rename it over any file an earlier run left, so a
 typed `exec` never reads half of it and a changed account wins. A setup
 that does not run as root writes nothing, and a typed `exec` then runs
 the line as it is today.

 @param account - account the run's command runs as

 @param directory - checkout folder the run's command runs in

 @param path - file to write, the guest's start file path when omitted

 @returns the shell lines, in order

 @example
 ```ts
 startFileLinesOf({ account: 'root', directory: '/root/mvm-run-commit/repository' });
 ```
 */
export function startFileLinesOf({
  account,
  directory,
  path = START_WHERE_THE_RUN_WORKED_PATH,
}: {
  readonly account: string;
  readonly directory: string;
  readonly path?: string;
}): readonly string[] {
  /**
   The file beside its path, which the rename puts over any earlier file.
   */
  const beside = quotedWord(`${path}.new`,);
  return [
    'if [ "$(id -u)" = 0 ]; then',
    `cat > ${beside} <<'MVM_START_FILE_EOF'`,
    ...startFileScriptOf({
      account,
      directory,
    },)
      .split('\n',),
    'MVM_START_FILE_EOF',
    `chmod 0755 ${beside}`,
    `mv -- ${beside} ${quotedWord(path,)}`,
    'fi',
  ];
}

//endregion Script
