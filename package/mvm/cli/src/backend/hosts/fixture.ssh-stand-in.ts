/* oxlint-disable stylistic/argument-per-line, stylistic/chain-per-line, unicorn/prefer-string-raw, unicorn/no-process-exit, eslint/no-unused-expressions, eslint/no-empty-function, eslint/no-inner-declarations, no-restricted-syntax/no-module-root-let, eslint/prefer-named-capture-group, unicorn/consistent-function-scoping -- stand-in program exits at once and defines tiny helpers in one branch */
/* oxlint-disable no-restricted-syntax/no-sync, no-restricted-syntax/no-regex, no-restricted-syntax/no-function-root-let, tsdoc/require-param, typescript/no-unsafe-type-assertion -- the stand-in is a short-lived fixture program and keeps its OpenSSH model small */
/**
 Stand-in for `ssh` used by the host tests: models the small part of OpenSSH
 mvm relies on (a kept connection named by `ControlPath`, `-O check` and
 `-O exit`, messages written to `-E`'s file) and runs a Mac host's `sh`
 scripts against a throwaway home. A Windows host's PowerShell commands are
 emulated in JavaScript. Nothing here is a capture of OpenSSH; no claim about
 real behaviour rests on it.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  appendFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  unlinkSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

/**
 State directory the stand-in reads its world from.
 */
const state = process.env
  .MVM_FAKE_SSH_DIR
  ?? '';

/**
 Every option that takes the following word as its value.
 */
const OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '-E',
  '-F',
  '-i',
  '-l',
  '-o',
  '-O',
  '-p',
  '-W',
],);

/**
 Arguments without script name.
 */
const argv = process.argv
  .slice(2,);

/**
 Messages file named by `-E`.
 */
let messagesFile = '';

/**
 Options given with `-o`.
 */
const options: string[] = [];

/**
 Operation of `-O`, when present.
 */
let operation = '';

/**
 Positional words left after options.
 */
const positional: string[] = [];

for (let index = 0; index < argv.length; index += 1) {
  /**
   Current word.
   */
  const word = argv[index] ?? '';
  if (word === '--') {
    positional.push(...argv.slice(index + 1,),);
    break;
  }
  if (word === '-E') {
    index += 1;
    messagesFile = argv[index] ?? '';
    continue;
  }
  if (word === '-O') {
    index += 1;
    operation = argv[index] ?? '';
    continue;
  }
  if (OPTIONS_WITH_VALUE.has(word,)) {
    index += 1;
    if (word === '-o')
      options.push(argv[index] ?? '',);
    continue;
  }
  if (word.startsWith('-',)) {
    continue;
  }
  positional.push(...argv.slice(index,),);
  break;
}

/**
 Writes a client message to `-E`'s file and exits with a status.
 */
function clientFailure({
  message,
  status,
}: {
  readonly message: string;
  readonly status: number;
},): never {
  if (messagesFile !== '')
    appendFileSync(
      messagesFile,
      `${message}\n`,
    );
  process.exitCode = status;
  process.exit();
}

/**
 Value of an `-o` option, or empty text.

 @param name - option name

 @returns the option value, or empty text
 */
function optionValue(name: string,): string {
  /**
   Prefix of the option.
   */
  const prefix = `${name}=`;
  for (const option of options) {
    if (option.startsWith(prefix,))
      return option.slice(prefix.length,);
  }
  return '';
}

/**
 The destination alias is the first positional word, and remote words follow.
 */
const alias = positional[0] ?? '';

/**
 Words sent to the far side's shell.
 */
const remoteWords = positional.slice(1,);
if (remoteWords[0] === '--') remoteWords.shift();

/**
 Kept connection's socket path, when named.
 */
const controlPath = optionValue('ControlPath',);
/**
 Whether this call may open the connection.
 */
const controlMaster = optionValue('ControlMaster',);

/**
 Alias's world.
 */
const worldPath = join(
  state,
  `${alias}.json`,
);
/**
 The alias world: planted delay and mode.
 */
const world: {
  readonly delayMs?: number;
  readonly mode?: string
} = existsSync(worldPath,)
  ? JSON.parse(readFileSync(
    worldPath,
    'utf8',
  ),) as {
    readonly delayMs?: number;
    readonly mode?: string
  }
  : {};

if (operation !== '') {
  if (operation === 'check') {
    if ((controlPath !== '') && existsSync(controlPath,))
      process.exit(0);
    clientFailure({
      message: `Control socket connect(${controlPath}): No such file or directory`,
      status: 255,
    },);
  }
  if ((operation === 'exit') || (operation === 'stop')) {
    if ((controlPath !== '') && existsSync(controlPath,)) {
      try {
        unlinkSync(controlPath,);
      }
      catch (error: unknown) {
        error;
      }
    }
    process.exit(0);
  }
  clientFailure({
    message: `unknown -O operation ${operation}`,
    status: 255,
  },);
}

/**
 Whether this call travels a kept connection that must already stand.
 */
const keptOnly = (controlPath !== '') && (controlPath !== 'none')
  && (controlMaster === 'no');

if (keptOnly && (!existsSync(controlPath,))) {
  clientFailure({
    message: `Control socket connect(${controlPath}): No such file or directory`,
    status: 255,
  },);
}

if ((controlPath !== '') && (controlPath !== 'none')
  && (controlMaster === 'auto')
  && (!existsSync(controlPath,))) {
  writeFileSync(
    controlPath,
    alias,
  );
}

/**
 Appends one call record.
 */
function recordCall(kind: string,): void {
  appendFileSync(
    join(
      state,
      'calls.jsonl',
    ),
    `${JSON.stringify({
      alias,
      kind,
    },)}\n`,
  );
}

recordCall(keptOnly ? 'kept' : 'direct',);

/**
 Mode this alias world asks for.
 */
const mode = world.mode ?? 'ok';
if (mode === 'silent') {
  // Never answers; the caller's deadline ends it.
  setInterval(
    function staySilent() {},
    1_000,
  );
}
else {
  /**
   Planted delay in milliseconds.
   */
  const delay = world.delayMs ?? 0;
  if (delay > 0) {
    /**
     When the planted delay began.
     */
    const started = Date.now();
    while ((Date.now() - started) < delay) {
      // busy wait keeps the process alive until the planted delay passes
    }
  }
  if (mode === 'broke') {
    clientFailure({
      message: 'client_loop: send disconnect: Broken pipe',
      status: 255,
    },);
  }
  /**
   Alias's throwaway home.
   */
  const home = join(
    state,
    alias,
    'home',
  );
  mkdirSync(
    home,
    { recursive: true, },
  );
  /**
   Third remote word as ssh passed it.
   */
  const rawThird = remoteWords[2] ?? '';
  /**
   Third remote word with one outer quote pair removed.
   */
  const third = (rawThird.startsWith("'") && rawThird.endsWith("'"))
    ? rawThird.slice(1, -1,)
    : rawThird;
  if ((remoteWords[0] === 'sh') && (third === 'vm_stat')) {
    process.stdout
      .write('Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages free: 65536.\nPages inactive: 65536.\nPages speculative: 0.\n',);
  }
  else if (remoteWords[0] === 'sh') {
    /**
     Script between the `-c` word.
     */
    let script = remoteWords.slice(2,)
      .join(' ');
    if (script.startsWith("'") && script.endsWith("'"))
      script = script.slice(1, -1).replaceAll("'\\''", "'");
    /**
     Mac host running the script against its throwaway home.
     */
    const result = spawnSync(
      '/bin/sh',
      [
        '-c',
        script,
      ],
      {
        encoding: 'utf8',
        env: {
          HOME: home,
          PATH: `/usr/bin:/bin:${process.env
            .PATH
            ?? ''}`,
        },
      },
    );
    process.stdout
      .write(result.stdout ?? '',);
    process.stderr
      .write(result.stderr ?? '',);
    process.exitCode = result.status ?? 1;
  }
  else if ((remoteWords[0] === 'powershell') && remoteWords.includes('-EncodedCommand',)) {
    /**
     Encoded PowerShell script.
     */
    const encoded = remoteWords[remoteWords.indexOf('-EncodedCommand',) + 1] ?? '';
    /**
     Decoded script text.
     */
    const script = Buffer.from(
      encoded,
      'base64',
    )
      .toString('utf16le',);
    /**
     Finds a PowerShell single-quoted variable in the script.

     @param name - variable name

     @returns the variable value
     */
    function variable(name: string,): string {
      /**
       Pattern matching the assignment.
       */
      const match = new RegExp(
        `\\$${name} = '((?:[^']|'')*)'`,
        'u',
      ).exec(script,);
      return (match?.[1] ?? '').replaceAll(
        "''",
        "'",
      );
    }
    /**
     Decodes a base64 argument.

     @param value - base64 text

     @returns the decoded text
     */
    function decoded(value: string,): string {
      return Buffer.from(
        value,
        'base64',
      )
        .toString('utf8',);
    }
    /**
     Unquotes one PowerShell single-quoted literal.

     @param text - quoted text

     @returns the text with doubled quotes read
     */
    function unquote(text: string,): string {
      return text.replaceAll(
        "''",
        "'",
      );
    }
    /**
     Finds a quoted path after a named command.

     @param marker - command text before the path

     @returns the unquoted path, or empty text
     */
    function pathAfter(marker: string,): string {
      /**
       Position just after the marker.
       */
      const at = script.indexOf(marker,);
      if (at === (-1))
        return '';
      /**
       Position of the opening quote.
       */
      const open = script.indexOf(
        "'",
        at + marker.length,
      );
      if (open === (-1))
        return '';
      /**
       Quoted literal, doubled quotes read as one.
       */
      let text = '';
      for (let index = open + 1; index < script.length; index += 1) {
        /**
         Current character.
         */
        const character = script.charAt(index,);
        if (character === "'") {
          if (script.charAt(index + 1,) === "'") {
            text += "'";
            index += 1;
            continue;
          }
          break;
        }
        text += character;
      }
      return unquote(text,);
    }
    /**
     Operation the script names, when it names one.
     */
    const op = variable('MVM_OP',);
    if (op === '') {
      // One of the plain host-folder helpers.
      if (script.includes('Get-CimInstance Win32_OperatingSystem',)) {
        process.stdout
          .write('4194304 8388608\n',);
      }
      else if (script.includes('WriteAllBytes',)) {
        /**
         Path written.
         */
        const path = pathAfter('[System.IO.File]::WriteAllBytes(',);
        /**
         Under Microsoft's command the file's folder is made first.
         */
        const folder = pathAfter('New-Item -ItemType Directory -Force -Path ',);
        if (folder !== '')
          mkdirSync(
            folder,
            { recursive: true, },
          );
        /**
         Encoded bytes.
         */
        const match = /FromBase64String\('([^']*)'\)/u.exec(script,);
        writeFileSync(
          path,
          Buffer.from(
            match?.[1] ?? '',
            'base64',
          ),
        );
      }
      else if (script.includes('Remove-Item',)) {
        /**
         Path removed.
         */
        const path = pathAfter('Remove-Item -LiteralPath ',);
        if (existsSync(path,))
          unlinkSync(path,);
      }
      else if (script.includes('Get-ChildItem',)) {
        /**
         Folder listed.
         */
        const path = pathAfter('Test-Path -LiteralPath ',);
        if (existsSync(path,)) {
          for (const name of readdirSync(path,))
            process.stdout
              .write(`${name}\n`,);
        }
      }
      else if (script.includes('Get-Content',)) {
        /**
         Path read.
         */
        const path = pathAfter('Test-Path -LiteralPath ',);
        if (existsSync(path,))
          process.stdout
            .write(readFileSync(
              path,
              'utf8',
            ),);
      }
      else {
        process.stderr
          .write('stand-in does not know this PowerShell command\n',);
        process.exitCode = 1;
      }
    }
    else if (op === 'read') {
      /**
       Notes file path.
       */
      const notesPath = join(
        home,
        'notes.json',
      );
      if (existsSync(notesPath,))
        process.stdout
          .write(readFileSync(
            notesPath,
            'utf8',
          ),);
    }
    else if (op === 'list-folder') {
      /**
       Folder listed.
       */
      const path = decoded(variable('MVM_ARG',),);
      if (existsSync(path,)) {
        for (const name of readdirSync(path,))
          process.stdout
            .write(`${name}\n`,);
      }
    }
    else {
      process.stderr
        .write(`stand-in does not know operation ${op}\n`,);
      process.exitCode = 1;
    }
  }
}
