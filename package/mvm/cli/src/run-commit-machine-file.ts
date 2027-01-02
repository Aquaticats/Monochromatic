/**
 The small root-owned file a `run-commit` setup writes in its guest: the account
 and folder its command runs in, which a typed `exec` reads before it runs the
 person's command. The same text lives in the Rust program's
 `run_commit_machine_file.rs`, and the two programs send the line byte for byte.

 @module
 */

import { shellLineFromWords, } from './exec-shell.ts';

//region Constants

/**
 Folder and name inside the guest holding the account and checkout of a
 `run-commit` command.
 */
export const RUN_COMMIT_MACHINE_FILE = '/var/lib/mvm-run-commit-machine';

/**
 Last line of the machine file, so a cut-off file is not read as a whole one.
 */
export const RUN_COMMIT_MACHINE_MARKER = 'mvm-run-commit-machine';

/**
 Environment variable moving the machine file, for tests and throwaway homes.
 */
export const RUN_COMMIT_MACHINE_FILE_ENV = 'MVM_RUN_COMMIT_MACHINE_FILE';

/**
 Account a `run-commit` command runs as without `--as-normal-user`.
 */
export const RUN_COMMIT_ROOT_ACCOUNT = 'root';

/**
 Shell script the guest's `sh` reads for a typed `exec`: it becomes the account
 and enters the folder the machine file names, or runs the command as it is
 today when no whole root-owned file stands. Its text is shared byte for byte
 with the Rust program's copy.

 @example
 ```ts
 const script: string = RUN_COMMIT_MACHINE_SCRIPT;
 ```
 */
export const RUN_COMMIT_MACHINE_SCRIPT: string = [
  'mvm_file=${MVM_RUN_COMMIT_MACHINE_FILE:-/var/lib/mvm-run-commit-machine}',
  'if [ -f "$mvm_file" ] && [ "$(stat -c %u "$mvm_file" 2>/dev/null || stat -f %u "$mvm_file" 2>/dev/null)" = 0 ]; then',
  '  mvm_user=$(sed -n 1p "$mvm_file")',
  '  mvm_dir=$(sed -n 2p "$mvm_file")',
  '  if [ "$(sed -n 3p "$mvm_file")" = mvm-run-commit-machine ] && [ -n "$mvm_user" ] && [ -n "$mvm_dir" ] && id -u "$mvm_user" >/dev/null 2>&1 && [ -d "$mvm_dir" ]; then',
  '    mvm_inside=\'cd -- "$1" && exec sh -c "$2"\'',
  '    if [ "$(id -un)" != "$mvm_user" ]; then',
  '      if [ "$mvm_user" = root ] && command -v sudo >/dev/null 2>&1 && sudo --non-interactive -- true >/dev/null 2>&1; then',
  '        exec sudo --non-interactive -- sh -c "$mvm_inside" sh "$mvm_dir" "$1"',
  '      fi',
  '      if [ "$(id -u)" = 0 ] && command -v runuser >/dev/null 2>&1; then',
  '        exec runuser --user "$mvm_user" -- sh -c "$mvm_inside" sh "$mvm_dir" "$1"',
  '      fi',
  '      if [ "$(id -u)" = 0 ] && command -v sudo >/dev/null 2>&1; then',
  '        exec sudo --non-interactive --user "$mvm_user" -- sh -c "$mvm_inside" sh "$mvm_dir" "$1"',
  '      fi',
  '      printf \'%s\\n\' "mvm cannot run the command as $mvm_user in $mvm_dir: this account cannot become $mvm_user" >&2',
  '      exit 1',
  '    fi',
  '    exec sh -c "$mvm_inside" sh "$mvm_dir" "$1"',
  '  fi',
  'fi',
  'exec sh -c "$1"',
].join('\n',);

//endregion Constants

//region Lines

/**
 Quotes one shell word.

 @param word - word to quote

 @returns the word single-quoted

 @example
 ```ts
 machineFileQuotedWord(`it's`); // `'it'\\''s'`
 ```
 */
function machineFileQuotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 Shell lines the setup phase runs to record the account and folder its command
 uses, readable by everybody and owned by root, and replaced whole so a person's
 later typed `exec` never reads half of it.

 @param account - account the command runs as

 @param directory - checkout folder the command runs in

 @returns the shell lines, in order

 @example
 ```ts
 runCommitMachineFileLinesOf({ account: 'root', directory: '/root/mvm-run-commit/repository' });
 ```
 */
export function runCommitMachineFileLinesOf({
  account,
  directory,
}: {
  readonly account: string;
  readonly directory: string;
},): readonly string[] {
  /**
   Path of the file, moved by the environment only in tests.
   */
  const file = `\${${RUN_COMMIT_MACHINE_FILE_ENV}:-${RUN_COMMIT_MACHINE_FILE}}`;
  return [
    `if [ "$(id --user)" = 0 ] || [ -n "\${${RUN_COMMIT_MACHINE_FILE_ENV}:-}" ]; then`,
    `  mvm_machine_file=${file}`,
    `  printf '%s\\n' ${machineFileQuotedWord(account,)} ${machineFileQuotedWord(directory,)} ${RUN_COMMIT_MACHINE_MARKER} > "$mvm_machine_file.new"`,
    '  chown 0:0 "$mvm_machine_file.new" 2>/dev/null || true',
    '  chmod 0644 "$mvm_machine_file.new"',
    '  mv -- "$mvm_machine_file.new" "$mvm_machine_file"',
    'fi',
  ];
}

/**
 The line a typed `exec` sends a POSIX guest: the machine file's account and
 folder when one stands, then the person's command line unchanged.

 @param command - line the guest's shell reads from the caller's words

 @returns the line the guest's shell reads

 @example
 ```ts
 lineOnRunCommitMachine('uname -a');
 ```
 */
export function lineOnRunCommitMachine(command: string,): string {
  return shellLineFromWords({
    osFamily: 'linux',
    words: [
      'sh',
      '-c',
      RUN_COMMIT_MACHINE_SCRIPT,
      'sh',
      command,
    ],
  },);
}

//endregion Lines
