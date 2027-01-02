/**
 Shell dispatch helpers for guest agent command execution.
 Handles base64 decoding of guest agent output, the line a caller's words become
 before the guest's shell reads it, OS-specific shell argument construction for
 Linux and Windows guests, and the marker line that ties captured output to one launch.
 */

import { randomBytes, } from 'node:crypto';

import type { OsFamily, } from './registry.ts';

//region The line the guest's shell reads

/**
 One word quoted so a POSIX shell reads it back as that word alone.

 A single quote cannot stand inside a single-quoted word, so each of the word's
 own quotes is closed, escaped and reopened: `it's` becomes `'it'\''s'`.
 Everything else is literal inside the quotes, so no other character of a word
 reaches the shell's parser.

 @param word - one word as the caller typed it

 @returns the word as one POSIX shell word

 @example
 ```ts
 posixQuotedWord(`it's`); // => `'it'\''s'`
 ```
 */
function posixQuotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 Path in a POSIX guest of the file a `run-commit` setup writes there: it
 starts a typed `exec` as the account and in the checkout the run worked in.
 */
export const START_WHERE_THE_RUN_WORKED_PATH = '/usr/local/lib/mvm-start-where-the-run-works';

/**
 The line the guest's shell reads, built from the words the caller gave after `--`.

 One word is the whole line and is handed over unchanged, so a shell line keeps
 the pipes, lists, redirections and quoting that its own shell understands:
 `mvm exec <name> -- 'grep MemTotal /proc/meminfo; nproc'` runs both commands.

 Several words are the caller's words, each quoted so the guest's shell reads it
 back as that one word: `mvm exec <name> -- sh -c 'grep MemTotal /proc/meminfo; nproc'`
 runs both inside `sh -c`, where joining the words would have run `sh -c grep`
 and then `nproc` as commands of their own.

 A Windows guest joins every word with single spaces, as this package always did
 there: PowerShell parses the whole `-Command` text itself, and a quoting rule
 that fits PowerShell cannot be derived from a word alone. A ReactOS guest joins
 them the same way, because `cmd.exe` also parses the whole line itself.

 @param osFamily - guest OS family, which decides whether the quoting is a POSIX shell's

 @param startWhereRunWorked - typed `exec` asks to start where a `run-commit` ran, when the guest has the start file

 @param words - words the caller gave after `--`, in the order it gave them

 @returns the line to hand the guest's shell

 @throws Error when the caller gave no word, which would run nothing and answer status zero

 @example
 ```ts
 shellLineFromWords({ osFamily: 'linux', words: ['uname -a'] }); // => 'uname -a'
 shellLineFromWords({ osFamily: 'linux', words: ['sh', '-c', 'a; b'] }); // => `'sh' '-c' 'a; b'`
 shellLineFromWords({ osFamily: 'linux', startWhereRunWorked: true, words: ['uname -a'] }); // => `f=/usr/local/lib/mvm-start-where-the-run-works; [ -x "$f" ] && exec "$f" 'uname -a'; uname -a`
 ```
 */
export function shellLineFromWords({
  osFamily,
  startWhereRunWorked,
  words,
}: {
  readonly osFamily: OsFamily;
  readonly startWhereRunWorked?: boolean;
  readonly words: readonly string[];
},): string {
  /**
   First word, which is the whole line when the caller gave only one.
   */
  const [only, ...rest] = words;
  if (only === undefined) {
    throw new Error(
      `mvm exec needs a command: give one word, the whole shell line, as in \`mvm exec <name> -- 'uname -a'\``,
    );
  }
  if ((osFamily === 'windows') || (osFamily === 'reactos'))
    return words.join(' ',);
  /**
   The caller's line, before any start prefix.
   */
  const line = (rest.length === 0)
    ? only
    : words
      .map(function quoteWord(word: string,): string {
        return posixQuotedWord(word,);
      },)
      .join(' ',);
  if (startWhereRunWorked !== true)
    return line;
  return `f=${START_WHERE_THE_RUN_WORKED_PATH}; [ -x "$f" ] && exec "$f" ${posixQuotedWord(line,)}; ${line}`;
}

//endregion The line the guest's shell reads

/**
 The families whose command reaches the guest as the shell's own arguments:
 Linux with `-c`, Windows with PowerShell's `-Command`. A ReactOS command is
 written into a command file first, because the guest agent hands `cmd.exe` a
 double quote as `\"`, which `cmd.exe` does not read as a quote
 (`reactos-command-file.ts`).

 @example
 ```ts
 const family: ArgumentShellFamily = 'linux';
 ```
 */
export type ArgumentShellFamily = Exclude<OsFamily, 'reactos'>;

/**
 Decodes a base64-encoded string to UTF-8 text.

 @param encoded - base64 string from guest agent response

 @returns Decoded UTF-8 string

 @example
 ```ts
 decodeBase64('aGVsbG8='); // => "hello"
 ```
 */
export function decodeBase64(encoded: string,): string {
  return Buffer
    .from(
    encoded,
    'base64',
    )
    .toString('utf8',);
}

/**
 Builds the guest-exec path and arguments for the given OS family and command.
 Linux uses the configured shell (bash/ash) with `-c`; Windows uses
 `powershell.exe` with `-NoProfile -NonInteractive -Command`.

 @param command - Shell command string to execute

 @param osFamily - Guest OS family (`linux` or `windows`); a ReactOS command runs from a command file instead (`reactos-command-file.ts`)

 @param shell - Shell executable path or name

 @returns Object with `path` and `arg` array for the guest-exec payload

 @example
 ```ts
 execArgs({ osFamily: 'linux', shell: '/bin/bash', command: 'uname -a' });
 // => { path: '/bin/bash', arg: ['-c', 'uname -a'] }

 execArgs({ osFamily: 'windows', shell: 'powershell.exe', command: 'hostname' });
 // => { path: 'powershell.exe', arg: ['-NoProfile', '-NonInteractive', '-Command', 'hostname'] }
 ```
 */
export function execArgs({
  command,
  osFamily,
  shell,
}: {
  readonly command: string;
  readonly osFamily: ArgumentShellFamily;
  readonly shell: string;
},): {
  arg: readonly string[];
  path: string;
} {
  if (osFamily === 'windows') {
    return {
      arg: [
        '-NoProfile',
        '-NonInteractive',
        '-Command',
        command,
      ],
      path: shell,
    };
  }
  return {
    arg: [
      '-c',
      command,
    ],
    path: shell,
  };
}

//region Launch marker

/**
 Text a guest command prints first so its captured output can be told apart
 from any other command's. Made only by {@link createExecMarker}: lowercase
 letters, digits and hyphens, which need no quoting in a POSIX shell or in PowerShell.

 @example
 ```ts
 const marker: ExecMarker = createExecMarker();
 ```
 */
export type ExecMarker = string & { readonly execMarker: unique symbol; };

/**
 Number of random bytes in a marker; 16 bytes make a collision between two launches implausible.
 */
const MARKER_RANDOM_BYTES = 16;

/**
 Fixed start of every marker, so a marker line is recognizable in captured output.
 */
const MARKER_PREFIX = 'mvm-exec-marker-';

/**
 Characters a marker's random part may hold.
 */
const MARKER_DIGITS = '0123456789abcdef';

/**
 Checks that `text` is a marker: the fixed prefix followed by lowercase hexadecimal digits.
 Both shells take such text inside single quotes without any escaping.

 @param text - Candidate marker

 @returns Whether `text` may be interpolated into a shell command as a marker

 @example
 ```ts
 isExecMarker('mvm-exec-marker-0f3a'); // true
 isExecMarker("mvm-exec-marker-'; rm"); // false
 ```
 */
function isExecMarker(text: string,): text is ExecMarker {
  if ((!text.startsWith(MARKER_PREFIX,)) || (text.length === MARKER_PREFIX.length)) {
    return false;
  }
  for (const character of text.slice(MARKER_PREFIX.length,)) {
    if (!MARKER_DIGITS.includes(character,)) {
      return false;
    }
  }
  return true;
}

/**
 Creates a marker no earlier launch can have printed.

 @returns Fresh marker text

 @throws Error when the generated text is not a marker, which the generator cannot produce

 @example
 ```ts
 createExecMarker(); // => 'mvm-exec-marker-3f9c...'
 ```
 */
export function createExecMarker(): ExecMarker {
  /**
   Candidate marker; hexadecimal digits after the fixed prefix.
   */
  const text = `${MARKER_PREFIX}${
    randomBytes(MARKER_RANDOM_BYTES,)
      .toString('hex',)
  }`;
  if (!isExecMarker(text,)) {
    throw new Error(`generated launch marker has unexpected characters: ${text}`,);
  }
  return text;
}

/**
 Builds the guest-exec path and arguments for a command that first prints `marker`
 on a line of its own, then runs `command` unchanged.

 A POSIX shell gets the marker statement on its own first line, so it runs
 before the shell reads the command, even a command with a syntax error.
 PowerShell gets `'marker'; command`; it parses the whole text before running
 any of it, so a command that does not parse prints no marker.

 @param command - Shell command string to execute after the marker

 @param marker - Marker to print first

 @param osFamily - Guest OS family (`linux` or `windows`)

 @param shell - Shell executable path or name

 @returns Object with `path` and `arg` array for the guest-exec payload

 @example
 ```ts
 markedExecArgs({ command: 'uname -a', marker, osFamily: 'linux', shell: '/bin/bash' });
 // => { path: '/bin/bash', arg: ['-c', "printf '%s\\n' 'mvm-exec-marker-...'\nuname -a"] }
 ```
 */
export function markedExecArgs({
  command,
  marker,
  osFamily,
  shell,
}: {
  readonly command: string;
  readonly marker: ExecMarker;
  readonly osFamily: ArgumentShellFamily;
  readonly shell: string;
},): {
  arg: readonly string[];
  path: string;
} {
  return execArgs({
    command: osFamily === 'windows'
      ? `'${marker}'; ${command}`
      : `printf '%s\\n' '${marker}'\n${command}`,
    osFamily,
    shell,
  },);
}

/**
 Sentinel returned by {@link outputAfterMarker} when the output does not begin with the marker.
 A unique symbol models "not this launch's output" without a nullish union.
 */
export const NOT_MARKED: unique symbol = Symbol(
  'returned when captured output does not begin with the expected launch marker',
);

/**
 Removes the marker line from the start of a command's captured standard output.

 @param marker - Marker the launch was told to print first

 @param stdout - Decoded standard output reported by the guest agent

 @returns Output after the marker line, or {@link NOT_MARKED} when `stdout` does not begin with `marker`

 @example
 ```ts
 outputAfterMarker({ marker, stdout: `${marker}\nhello\n` }); // => 'hello\n'
 outputAfterMarker({ marker, stdout: 'hello\n' });            // => NOT_MARKED
 ```
 */
export function outputAfterMarker({
  marker,
  stdout,
}: {
  readonly marker: ExecMarker;
  readonly stdout: string;
},): string | typeof NOT_MARKED {
  if (!stdout.startsWith(marker,)) {
    return NOT_MARKED;
  }
  /**
   Output after the marker text; still begins with the line ending the shell wrote.
   */
  const rest = stdout.slice(marker.length,);
  if (rest.startsWith('\r\n',)) {
    return rest.slice('\r\n'.length,);
  }
  if (rest.startsWith('\n',)) {
    return rest.slice('\n'.length,);
  }
  return rest;
}

//endregion Launch marker
