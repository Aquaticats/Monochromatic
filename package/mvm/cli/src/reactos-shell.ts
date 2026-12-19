/**
 `mvm shell` for a ReactOS guest, which has no console on its serial port to
 attach to.

 The owner asked on 2026-12-18 for a shell anyway, built roughly
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`). It reads
 one line at a time from this process's input and runs each as a command of its
 own through the guest agent, the way `mvm exec` does, printing what the command
 printed. It remembers the working folder: every line starts in the folder the
 last `cd`, `chdir`, `pushd`, `popd` or drive letter left, and such a line is
 run with a `cd` after it, whose output is the new folder. Nothing else carries
 from one line to the next: a `set` is gone at the next line, and a program that
 waits for input reads an input that is already at its end, because the guest
 agent passes a command no input.

 @module
 */

import { createInterface, } from 'node:readline';

import { VM_PREFIX, } from './config.ts';
import { runGuestCommand, } from './guest-exec.ts';

/**
 First words of the lines that change the working folder.
 */
const FOLDER_CHANGING_WORDS: ReadonlySet<string> = new Set([
  'cd',
  'chdir',
  'popd',
  'pushd',
],);

/**
 Characters that end a line's first word.
 */
const WORD_ENDS: ReadonlySet<string> = new Set([
  ' ',
  '\t',
  '.',
  '/',
  '\\',
],);

/**
 Where the first of some characters stands in a text, read in one pass.

 @param characters - the characters looked for

 @param text - the text

 @returns the index, or -1 when none of them stands in it

 @example
 ```ts
 firstIndexOf({ characters: new Set(['.']), text: 'cd..' }); // => 2
 ```
 */
function firstIndexOf({
  characters,
  text,
}: {
  readonly characters: ReadonlySet<string>;
  readonly text: string;
},): number {
  for (let index = 0; index < text.length; index += 1) {
    if (characters.has(text.charAt(index,),))
      return index;
  }
  return -1;
}

/**
 Length of a drive letter and its colon, as in `D:`.
 */
const DRIVE_SWITCH_LENGTH = 2;

/**
 Whether a line may change the working folder.

 @param line - the line as typed

 @returns whether it is a `cd`, `chdir`, `pushd` or `popd`, or a drive letter alone

 @example
 ```ts
 changesFolder('cd ..'); // => true
 changesFolder('D:'); // => true
 changesFolder('dir'); // => false
 ```
 */
export function changesFolder(line: string,): boolean {
  /**
   The line without its surrounding blanks, in lower case.
   */
  const trimmed = line.trim()
    .toLowerCase();
  if ((trimmed.length === DRIVE_SWITCH_LENGTH) && (trimmed.charAt(1,) === ':'))
    return true;
  /**
   Where the first word ends: at a blank, a dot, a slash or a backslash, as `cd..`
   and `cd\\` are typed.
   */
  const end = firstIndexOf({
    characters: WORD_ENDS,
    text: trimmed,
  },);
  /**
   The first word.
   */
  const firstWord = (end === (-1)) ? trimmed : trimmed.slice(
    0,
    end,
  );
  return FOLDER_CHANGING_WORDS.has(firstWord,);
}

/**
 The command a typed line runs as: back into the working folder, the line, and
 for a line that changes the folder, a `cd` that prints the new one.

 A path holds no quote here, and `cd /d` takes the rest of its line as the path,
 so a folder with blanks needs none.

 @param folder - the working folder

 @param line - the line as typed

 @returns the command lines

 @example
 ```ts
 shellLineCommand({ folder: 'C:\\ReactOS', line: 'dir' }); // => 'cd /d C:\\ReactOS\ndir'
 ```
 */
export function shellLineCommand({
  folder,
  line,
}: {
  readonly folder: string;
  readonly line: string;
},): string {
  return [
    `cd /d ${folder}`,
    line,
    ...(changesFolder(line,) ? ['cd',] : []),
  ].join('\n',);
}

/**
 Returned when a command printed nothing.
 */
export const NOTHING_PRINTED: unique symbol = Symbol('returned when a command printed nothing',);

/**
 The last line of a command's output that holds anything, which is the folder a
 trailing `cd` printed.

 @param stdout - what the command printed

 @returns the folder, or {@link NOTHING_PRINTED}

 @example
 ```ts
 lastPrintedLine('C:\\ReactOS\r\n'); // => 'C:\\ReactOS'
 ```
 */
export function lastPrintedLine(stdout: string,): string | typeof NOTHING_PRINTED {
  return stdout
    .split('\n',)
    .map(function withoutEnding(line,) {
      return line.trim();
    },)
    .filter(function holdsSomething(line,) {
      return line.length > 0;
    },)
    .at(-1,)
    ?? NOTHING_PRINTED;
}

/**
 The folder a line printed when it printed one, or the folder it started in.

 @param fallback - the folder the line started in

 @param stdout - what the line printed

 @returns the folder

 @example
 ```ts
 folderPrinted({ fallback: 'C:\\', stdout: '' }); // => 'C:\\'
 ```
 */
function folderPrinted({
  fallback,
  stdout,
}: {
  readonly fallback: string;
  readonly stdout: string;
},): string {
  /**
   The last line printed.
   */
  const printed = lastPrintedLine(stdout,);
  return (printed === NOTHING_PRINTED) ? fallback : printed;
}

/**
 Runs the line-at-a-time shell until the input ends or `exit` is typed.

 @param name - VM name without the mvm- prefix

 @example
 ```ts
 await reactosShell({ name: 'ros-01' });
 ```
 */
export async function reactosShell({ name, }: { readonly name: string; },): Promise<void> {
  /**
   The guest's libvirt domain.
   */
  const domain = `${VM_PREFIX}${name}`;
  /**
   Runs one command in the guest.

   @param command - the command lines

   @returns the command's result
   */
  async function inGuest(command: string,): ReturnType<typeof runGuestCommand> {
    return await runGuestCommand({
      command,
      domain,
      osFamily: 'reactos',
      shell: 'cmd.exe',
    },);
  }
  /**
   The working folder, starting where the agent starts commands.
   */
  const state = { folder: folderPrinted({
    fallback: 'C:\\',
    stdout: (await inGuest('cd',)).stdout,
  },), };
  process.stderr
    .write(
    `ReactOS guest ${name}: each line runs as a command of its own through the guest agent, in the folder the last cd left; nothing else carries over, and a program reads no input. Type exit or press Ctrl+D to leave.\n`,
    );
  /**
   Reads the typed lines.
   */
  const lines = createInterface({
    input: process.stdin,
    output: process.stdout,
    prompt: `${state.folder}>`,
  },);
  /**
   Whether the input has ended; a prompt after that throws, and piped input ends
   while its lines are still being run.
   */
  const input = { ended: false, };
  lines.on(
    'close',
    function inputEnded() {
      input.ended = true;
    },
  );
  lines.prompt();
  for await (const line of lines) {
    if (line.trim()
      .toLowerCase()
      === 'exit')
      break;
    if (line.trim()
      .length
      > 0) {
      /**
       What the line printed and its status.
       */
      const result = await inGuest(shellLineCommand({
        folder: state.folder,
        line,
      },),);
      /**
       Output shown to the person; a folder-changing line's last line is the new folder, not shown.
       */
      const shown = changesFolder(line,)
        ? result.stdout
          .slice(
          0,
          Math.max(
            0,
            result.stdout
              .trimEnd()
              .lastIndexOf('\n',),
          ),
          )
        : result.stdout;
      process.stdout
        .write(shown,);
      process.stderr
        .write(result.stderr,);
      if (changesFolder(line,))
        state.folder = folderPrinted({
          fallback: state.folder,
          stdout: result.stdout,
        },);
      if (result.exitCode !== 0)
        process.stderr
          .write(`(status ${String(result.exitCode,)})\n`,);
    }
    if (!input.ended) {
      lines.setPrompt(`${state.folder}>`,);
      lines.prompt();
    }
  }
  lines.close();
}
