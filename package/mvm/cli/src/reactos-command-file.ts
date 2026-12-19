/**
 How a command reaches a ReactOS guest: written into a command file of its own
 through the guest agent, then run by `cmd.exe`.

 The command is not handed to `cmd.exe /c` as an argument, because the guest
 agent passes a double quote on as `\"`, which `cmd.exe` does not read as a
 quote. The file calls the command as a label and ends with
 `exit %errorlevel%`: run directly, ReactOS's `cmd.exe` answered `exit /b 7`
 with status 0, and through the label it answered 7, a last command's status, and
 `exit 5` as 5. Both readings were taken on build 0.4.17-dev-1443-ga9f9b6b on
 2026-12-18 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).

 A command in a command file follows the rules of a command file: `%%` stands for
 one `%`, and `%1` and its kind are the file's own arguments, which it has none of.

 @module
 */

import type { ExecMarker, } from './exec-shell.ts';
import { openGuestFile, } from './guest-file.ts';

//region The file

/**
 Folder in the guest that holds the command files; the template's first logon
 makes it (`reactos-first-logon-cd.ts`).
 */
export const REACTOS_COMMAND_FOLDER: string = String.raw`C:\mvm\exec`;

/**
 Line ending `cmd.exe` reads a command file with.
 */
const CRLF = '\r\n';

/**
 Text of the command file that prints the marker, runs the command and ends with
 the command's own status.

 @param command - the command line the caller gave, one or more lines

 @param marker - marker the output must begin with to belong to this launch

 @returns the file's text, every line ending with CRLF

 @example
 ```ts
 reactosCommandFileText({ command: 'ver', marker });
 // => '@echo off\r\necho mvm-exec-marker-...\r\ncall :mvm_command\r\nexit %errorlevel%\r\n:mvm_command\r\nver\r\n'
 ```
 */
export function reactosCommandFileText({
  command,
  marker,
}: {
  readonly command: string;
  readonly marker: ExecMarker;
},): string {
  /**
   The command's own lines, whatever line ending the caller wrote them with.
   */
  const commandLines = command
    .replaceAll(
    '\r\n',
    '\n',
    )
    .split('\n',);
  return [
    '@echo off',
    `echo ${marker}`,
    'call :mvm_command',
    'exit %errorlevel%',
    ':mvm_command',
    ...commandLines,
    '',
  ].join(CRLF,);
}

/**
 Path in the guest of the command file a launch writes; the marker makes it
 unique, so two commands on one guest never share a file.

 @param marker - the launch's marker

 @returns the file's path in the guest

 @example
 ```ts
 reactosCommandFilePath(marker); // => 'C:\\mvm\\exec\\mvm-exec-marker-....cmd'
 ```
 */
export function reactosCommandFilePath(marker: ExecMarker,): string {
  return `${REACTOS_COMMAND_FOLDER}\\${marker}.cmd`;
}

/**
 Writes the command file into the guest through the guest agent.

 @param command - the command line the caller gave

 @param domain - prefixed libvirt domain name

 @param marker - the launch's marker

 @returns the file's path in the guest

 @throws Error when the guest wrote fewer bytes than the file holds

 @example
 ```ts
 const file = await writeReactosCommandFile({ command: 'ver', domain: 'mvm-ros', marker });
 ```
 */
export async function writeReactosCommandFile({
  command,
  domain,
  marker,
}: {
  readonly command: string;
  readonly domain: string;
  readonly marker: ExecMarker;
},): Promise<string> {
  /**
   Where the file goes in the guest.
   */
  const path = reactosCommandFilePath(marker,);
  /**
   The file's bytes.
   */
  const data = Buffer.from(
    reactosCommandFileText({
      command,
      marker,
    },),
    'utf8',
  );
  /**
   The command file, open for writing in the guest; closed however the write ends.
   */
  await using file = await openGuestFile({
    domain,
    mode: 'wb',
    path,
  },);
  /**
   Bytes the guest reported writing.
   */
  const written = await file.write(data,);
  if (written !== data.length) {
    throw new Error(
      `the guest agent in ${domain} wrote ${String(written,)} of the ${String(data.length,)} bytes of the command file ${path}; the guest's disk may be full, and the command was not run`,
    );
  }
  await file.close();
  return path;
}

//endregion The file

//region The launches

/**
 The program and arguments that run a command file.

 @param file - the command file's path in the guest

 @returns the guest-exec `path` and `arg`

 @example
 ```ts
 reactosCommandFileArgs('C:\\mvm\\exec\\x.cmd'); // => { path: 'cmd.exe', arg: ['/d', '/c', 'C:\\mvm\\exec\\x.cmd'] }
 ```
 */
export function reactosCommandFileArgs(file: string,): {
  readonly arg: readonly string[];
  readonly path: string;
} {
  return {
    arg: [
      '/d',
      '/c',
      file,
    ],
    path: 'cmd.exe',
  };
}

/**
 The program and arguments that remove a command file once its result is read,
 printing a marker of their own first so their result can be told apart too. The
 path holds no space or quote, so it reaches `cmd.exe` whole.

 @param file - the command file's path in the guest

 @param marker - the removal's own marker

 @returns the guest-exec `path` and `arg`

 @example
 ```ts
 reactosRemovalArgs({ file: 'C:\\mvm\\exec\\x.cmd', marker });
 ```
 */
export function reactosRemovalArgs({
  file,
  marker,
}: {
  readonly file: string;
  readonly marker: ExecMarker;
},): {
  readonly arg: readonly string[];
  readonly path: string;
} {
  return {
    arg: [
      '/d',
      '/c',
      `echo ${marker}& del /q ${file}`,
    ],
    path: 'cmd.exe',
  };
}

//endregion The launches
