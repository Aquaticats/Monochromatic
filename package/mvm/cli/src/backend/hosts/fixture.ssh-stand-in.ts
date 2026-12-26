/**
 Stand-in for `ssh` used by the host tests: models the small part of OpenSSH
 mvm relies on (a kept connection named by `ControlPath`, `-O check` and
 `-O exit`, messages written to `-E`'s file) and runs a Mac host's `sh`
 scripts against a throwaway home. A Windows host's PowerShell commands are
 emulated in JavaScript. Nothing here is a capture of OpenSSH; no claim about
 real behaviour rests on it.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  appendFile,
  mkdir,
  readFile,
  readdir,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

/**
 State directory the stand-in reads its world from.
 */
const state = process.env
  .MVM_FAKE_SSH_DIR
  ?? '';

/**
 Milliseconds a silent host never answers.
 */
const SILENT_HOLD_MS = 86_400_000;

/**
 Longest a paused call waits for its release file, in milliseconds.
 */
const PAUSE_RELEASE_TIMEOUT_MS = 30_000;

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
]);

//region Argument parsing

/**
 What one ssh invocation asked for.
 */
type ParsedArgs = {
  readonly alias: string;
  readonly controlMaster: string;
  readonly controlPath: string;
  readonly messagesFile: string;
  readonly operation: string;
  readonly options: readonly string[];
  readonly remoteWords: readonly string[];
};

/**
 Parses ssh's arguments once, without mutable module state.

 @returns the parsed invocation

 @example
 ```ts
 const parsed = parseArguments();
 ```
 */
function parseArguments(): ParsedArgs {
  /**
   Arguments without the program name.
   */
  const argv = process.argv
    .slice(2,);
  /**
   Words collected while scanning.
   */
  const collected = {
    messagesFile: '',
    operation: '',
    options: [] as string[],
    positional: [] as string[],
  };
  for (let index = 0; index < argv.length; index += 1) {
    /**
     Current word.
     */
    const word = argv[index] ?? '';
    if (word === '--') {
      collected.positional
        .push(...argv.slice(index + 1,),);
      break;
    }
    if (word === '-E') {
      index += 1;
      collected.messagesFile = argv[index] ?? '';
      continue;
    }
    if (word === '-O') {
      index += 1;
      collected.operation = argv[index] ?? '';
      continue;
    }
    if (OPTIONS_WITH_VALUE.has(word,)) {
      index += 1;
      if (word === '-o')
        collected.options
          .push(argv[index] ?? '',);
      continue;
    }
    if (word.startsWith('-',))
      continue;
    collected.positional
      .push(...argv.slice(index,),);
    break;
  }
  /**
   Destination alias is the first positional word.
   */
  const alias = collected.positional[0] ?? '';
  /**
   Remote words after the alias, leading `--` dropped.
   */
  const rest = collected.positional
    .slice(1,);
  if (rest[0] === '--')
    rest.shift();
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
    for (const option of collected.options) {
      if (option.startsWith(prefix,))
        return option.slice(prefix.length,);
    }
    return '';
  }
  return {
    alias,
    controlMaster: optionValue('ControlMaster',),
    controlPath: optionValue('ControlPath',),
    messagesFile: collected.messagesFile,
    operation: collected.operation,
    options: collected.options,
    remoteWords: rest,
  };
}

/**
 Writes one client message when a file was named.

 @param messagesFile - file `-E` named

 @param message - message text

 @example
 ```ts
 await writeMessage({ message: 'x', messagesFile: '/tmp/log' });
 ```
 */
async function writeMessage({
  message,
  messagesFile,
}: {
  readonly message: string;
  readonly messagesFile: string;
},): Promise<void> {
  if (messagesFile !== '')
    await appendFile(
      messagesFile,
      `${message}\n`,
    );
}

//endregion Argument parsing

//region PowerShell emulation

/**
 A parsed alias world.
 */
type AliasWorld = {
  readonly delayMs?: number;
  readonly mode?: string;
  readonly pauseContains?: string;
  readonly pauseReached?: string;
  readonly pauseRelease?: string;
};

/**
 Whether a parsed value holds the json word.

 @param value - parsed value

 @returns whether it is a plain object

 @example
 ```ts
 isJsonValue({}); // true
 ```
 */
function isJsonValue(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads one alias's world file.

 @param root - state folder

 @param alias - SSH alias

 @returns its world

 @example
 ```ts
 const world = await readWorld({ alias: 'a-host', root: state });
 ```
 */
async function readWorld({
  alias,
  root,
}: {
  readonly alias: string;
  readonly root: string;
},): Promise<AliasWorld> {
  try {
    /**
     Parsed file value.
     */
    const parsed: unknown = JSON.parse(await readFile(
      join(
        root,
        `${alias}.json`,
      ),
      'utf8',
    ),);
    if (!isJsonValue(parsed,))
      return {};
    /**
     Delay in milliseconds when the file names a number.
     */
    const delayMs = ((typeof parsed.delayMs) === 'number') ? parsed.delayMs : undefined;
    /**
     Mode when the file names a string.
     */
    const mode = ((typeof parsed.mode) === 'string') ? parsed.mode : undefined;
    /**
     Command text to pause on when the file names it.
     */
    const pauseContains = ((typeof parsed.pauseContains) === 'string')
      ? parsed.pauseContains
      : undefined;
    /**
     File created when the pause is reached.
     */
    const pauseReached = ((typeof parsed.pauseReached) === 'string')
      ? parsed.pauseReached
      : undefined;
    /**
     File whose standing releases the pause.
     */
    const pauseRelease = ((typeof parsed.pauseRelease) === 'string')
      ? parsed.pauseRelease
      : undefined;
    return {
      ...(delayMs === undefined ? {} : { delayMs, }),
      ...(mode === undefined ? {} : { mode, }),
      ...(pauseContains === undefined ? {} : { pauseContains, }),
      ...(pauseReached === undefined ? {} : { pauseReached, }),
      ...(pauseRelease === undefined ? {} : { pauseRelease, }),
    };
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return {};
  }
}

/**
 Reads one PowerShell single-quoted literal beginning at an index.

 @param text - script text

 @param open - index of its opening quote

 @returns the literal and the index after its closing quote

 @example
 ```ts
 readQuoted({ open: 0, text: "'a''b' rest" }); // { text: "a'b", next: 6 }
 ```
 */
function readQuoted({
  open,
  text,
}: {
  readonly open: number;
  readonly text: string;
},): {
  readonly next: number;
  readonly text: string;
} {
  /**
   Characters collected so far.
   */
  const collectedChars = { value: '', };
  for (let index = open + 1; index < text.length; index += 1) {
    /**
     Current character.
     */
    const character = text.charAt(index,);
    if (character === "'") {
      if (text.charAt(index + 1,) === "'") {
        collectedChars.value += "'";
        index += 1;
        continue;
      }
      return {
        next: index + 1,
        text: collectedChars.value,
      };
    }
    collectedChars.value += character;
  }
  return {
    next: text.length,
    text: collectedChars.value,
  };
}

/**
 Finds the first quoted literal after a marker.

 @param script - script text

 @param marker - marker before the literal

 @returns the literal, or empty text

 @example
 ```ts
 quotedAfter({ marker: 'Open(', script: "Open('p', 'CreateNew')" }); // 'p'
 ```
 */
function quotedAfter({
  marker,
  script,
}: {
  readonly marker: string;
  readonly script: string;
},): string {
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
  return readQuoted({
    open,
    text: script,
  },)
    .text;
}

/**
 Finds every single-quoted literal after a marker.

 @param marker - text before each literal

 @param script - script text

 @returns the literals in order
 */
function quotedAfterAll({
  marker,
  script,
}: {
  readonly marker: string;
  readonly script: string;
},): string[] {
  /**
   Literals read so far.
   */
  const literals: string[] = [];
  /**
   Position in the script the next look starts at.
   */
  const cursor = { from: 0, };
  while (true) {
    /**
     Position of the next marker.
     */
    const at = script.indexOf(
      marker,
      cursor.from,
    );
    if (at === (-1))
      return literals;
    /**
     Position of the opening quote after the marker.
     */
    const open = script.indexOf(
      "'",
      at + marker.length,
    );
    if (open === (-1))
      return literals;
    /**
     Literal read at this position.
     */
    const read = readQuoted({
      open,
      text: script,
    },);
    literals.push(read.text,);
    cursor.from = read.next;
  }
}

/**
 Emulates the PowerShell commands the host files use.

 @param home - throwaway alias home

 @param script - PowerShell script text

 @returns exit status and both streams

 @example
 ```ts
 await runPowerShellScript({ home: '/tmp/h', script: "Write-Output 'ok'" });
 ```
 */
async function runPowerShellScript({
  home,
  script,
}: {
  readonly home: string;
  readonly script: string;
},): Promise<{
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
}> {
  if (script.includes('Get-CimInstance Win32_OperatingSystem',)) {
    return {
      status: 0,
      stderr: '',
      stdout: '4194304 8388608\n',
    };
  }
  if (script.includes(`[Console]::Out.WriteLine('F' + [char]9`,)) {
    /**
     Paths the script names after `Test-Path -LiteralPath`.
     */
    const paths = quotedAfterAll({
      marker: 'Test-Path -LiteralPath ',
      script,
    },);
    /**
     Notes folder path.
     */
    const folder = paths[0] ?? '';
    /**
     Legacy notes file path.
     */
    const legacy = paths[1] ?? '';
    /**
     Lines this read answers.
     */
    const lines: string[] = [];
    try {
      /**
       Entry names of the notes folder.
       */
      const entries = await readdir(folder,);
      for (const name of entries) {
        if (!name.endsWith('.json',))
          continue;
        try {
          /* oxlint-disable no-await-in-loop -- one note file read at a time */
          /**
           Bytes of this note file.
           */
          const bytes = await readFile(
            join(
              folder,
              name,
            ),
          );
          /* oxlint-enable no-await-in-loop */
          lines.push(`F\t${name}\t${bytes.toString('base64',)}`,);
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
        }
      }
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    try {
      /**
       Content of the legacy file.
       */
      const bytes = await readFile(legacy,);
      lines.push(`L\t${bytes.toString('base64',)}`,);
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    return {
      status: 0,
      stderr: '',
      stdout: lines.length === 0 ? '' : `${lines.join('\n',)}\n`,
    };
  }
  if (script.includes('[IO.File]::Open(',)) {
    /**
     Hold file path.
     */
    const path = quotedAfter({
      marker: '[IO.File]::Open(',
      script,
    },);
    /**
     Content bytes.
     */
    const bytes = Buffer.from(
      quotedAfter({
        marker: 'FromBase64String(',
        script,
      },),
      'base64',
    );
    await mkdir(
      join(
        home,
        'unused',
      ),
      { recursive: true, },
    );
    /**
     Parent folder of the path.
     */
    const parent = path.slice(
      0,
      Math.max(
        path.lastIndexOf('/',),
        path.lastIndexOf('\\',),
      ),
    );
    await mkdir(
      parent,
      { recursive: true, },
    );
    try {
      await writeFile(
        path,
        bytes,
        { flag: 'wx', },
      );
      return {
        status: 0,
        stderr: '',
        stdout: 'CREATED\n',
      };
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return {
        status: 0,
        stderr: '',
        stdout: 'EXISTS\n',
      };
    }
  }
  if (script.includes('[IO.File]::Move(',)) {
    /**
     Temporary path written first.
     */
    const temp = quotedAfter({
      marker: '[System.IO.File]::WriteAllBytes(',
      script,
    },);
    /**
     Final path moved into place without replacing.
     */
    /**
     Start of the move call.
     */
    const moveAt = script.indexOf('[IO.File]::Move(',);
    /**
     Offset of the first quoted argument.
     */
    const firstOpen = script.indexOf(
      "'",
      moveAt,
    );
    /**
     First quoted argument, the temporary path.
     */
    const first = readQuoted({
      open: firstOpen,
      text: script,
    },);
    /**
     Offset of the second quoted argument.
     */
    const secondOpen = script.indexOf(
      "'",
      first.next,
    );
    /**
     Second quoted argument, the final path.
     */
    const path = readQuoted({
      open: secondOpen,
      text: script,
    },)
      .text;
    /**
     Folder made first.
     */
    const folder = quotedAfter({
      marker: 'New-Item -ItemType Directory -Force -Path ',
      script,
    },);
    await mkdir(
      folder,
      { recursive: true, },
    );
    await writeFile(
      temp,
      Buffer.from(
        quotedAfter({
          marker: 'FromBase64String(',
          script,
        },),
        'base64',
      ),
    );
    /**
     Whether the move overwrites a standing file.
     */
    const overwrite = script.includes(', $true)',);
    try {
      await writeFile(
        path,
        await readFile(temp,),
        overwrite ? {} : { flag: 'wx', },
      );
      await unlink(temp,);
      return {
        status: 0,
        stderr: '',
        stdout: 'CREATED\n',
      };
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      try {
        await unlink(temp,);
      }
      catch (cleanupError: unknown) {
        if (!Error.isError(cleanupError,))
          throw cleanupError;
      }
      return {
        status: 0,
        stderr: '',
        stdout: 'EXISTS\n',
      };
    }
  }
  if (script.includes('WriteAllBytes',)) {
    /**
     Written path.
     */
    const path = quotedAfter({
      marker: '[System.IO.File]::WriteAllBytes(',
      script,
    },);
    /**
     Folder made first.
     */
    const folder = quotedAfter({
      marker: 'New-Item -ItemType Directory -Force -Path ',
      script,
    },);
    if (folder !== '') {
      await mkdir(
        folder,
        { recursive: true, },
      );
    }
    await writeFile(
      path,
      Buffer.from(
        quotedAfter({
          marker: 'FromBase64String(',
          script,
        },),
        'base64',
      ),
    );
    return {
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  if (script.includes('ReadAllText',)) {
    /**
     Checked path.
     */
    const path = quotedAfter({
      marker: 'Test-Path -LiteralPath ',
      script,
    },);
    /**
     Expected text.
     */
    const expected = Buffer.from(
      quotedAfter({
        marker: 'FromBase64String(',
        script,
      },),
      'base64',
    )
      .toString('utf8',);
    try {
      /**
       Text standing in the file.
       */
      const current = await readFile(
        path,
        'utf8',
      );
      if (current === expected) {
        await unlink(path,);
        return {
          status: 0,
          stderr: '',
          stdout: 'REMOVED\n',
        };
      }
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    return {
      status: 0,
      stderr: '',
      stdout: 'KEPT\n',
    };
  }
  if (script.includes('Remove-Item',)) {
    /**
     Removed path.
     */
    const path = quotedAfter({
      marker: 'Remove-Item -LiteralPath ',
      script,
    },);
    try {
      await unlink(path,);
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    return {
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  if (script.includes('Get-ChildItem',)) {
    /**
     Listed folder.
     */
    const path = quotedAfter({
      marker: 'Test-Path -LiteralPath ',
      script,
    },);
    try {
      /**
       Entry names of the folder.
       */
      const entries = await readdir(path,);
      return {
        status: 0,
        stderr: '',
        stdout: `${entries.join('\n',)}\n`,
      };
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return {
        status: 0,
        stderr: '',
        stdout: '',
      };
    }
  }
  if (script.includes('Get-Content',)) {
    /**
     Read path.
     */
    const path = quotedAfter({
      marker: 'Test-Path -LiteralPath ',
      script,
    },);
    try {
      return {
        status: 0,
        stderr: '',
        stdout: await readFile(
          path,
          'utf8',
        ),
      };
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return {
        status: 0,
        stderr: '',
        stdout: '',
      };
    }
  }
  return {
    status: 1,
    stderr: 'stand-in does not know this PowerShell command\n',
    stdout: '',
  };
}

//endregion PowerShell emulation

//region Running one invocation

/**
 Runs one `sh -c` script against the alias home.

 @param home - throwaway home

 @param script - script text

 @returns exit status and both streams

 @example
 ```ts
 await runShellScript({ home: '/tmp/h', script: 'true' });
 ```
 */
async function runShellScript({
  home,
  script,
}: {
  readonly home: string;
  readonly script: string;
},): Promise<{
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
}> {
  /**
   Child running the script.
   */
  const child = spawn(
    '/bin/sh',
    [
      '-c',
      script,
    ],
    {
      env: {
        HOME: home,
        PATH: `/usr/bin:/bin:${process.env
          .PATH
          ?? ''}`,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard output pieces.
   */
  const stdout: Buffer[] = [];
  /**
   Standard error pieces.
   */
  const stderr: Buffer[] = [];
  child.stdout
    .on(
    'data',
    function got(piece: Buffer,) {
      stdout.push(piece,);
    },
    );
  child.stderr
    .on(
    'data',
    function got(piece: Buffer,) {
      stderr.push(piece,);
    },
    );
  /**
   Exit code and signal.
   */
  const ended = Promise.withResolvers<number>();
  child.once(
    'close',
    function closed(code: unknown,) {
      ended.resolve((typeof code) === 'number' ? code : 1,);
    },
  );
  return {
    status: await ended.promise,
    stderr: Buffer.concat(stderr,)
      .toString('utf8',),
    stdout: Buffer.concat(stdout,)
      .toString('utf8',),
  };
}

/**
 Runs one ssh invocation.

 @returns the exit status

 @example
 ```ts
 process.exitCode = await main();
 ```
 */
async function main(): Promise<number> {
  /**
   Parsed arguments.
   */
  const parsed = parseArguments();
  if (parsed.operation !== '') {
    if (parsed.operation === 'check') {
      if ((parsed.controlPath !== '') && (await pathStands(parsed.controlPath,)))
        return 0;
      await writeMessage({
        message: parsed.messagesFile,
        messagesFile: `Control socket connect(${parsed.controlPath}): No such file or directory`,
      });
      return 255;
    }
    if ((parsed.operation === 'exit') || (parsed.operation === 'stop')) {
      if ((parsed.controlPath !== '') && (await pathStands(parsed.controlPath,))) {
        try {
          await unlink(parsed.controlPath,);
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
        }
      }
      return 0;
    }
    await writeMessage({
      message: parsed.messagesFile,
      messagesFile: `unknown -O operation ${parsed.operation}`,
    });
    return 255;
  }
  /**
   Whether this call travels a kept connection that must already stand.
   */
  const keptOnly = (parsed.controlPath !== '') && (parsed.controlPath !== 'none')
    && (parsed.controlMaster === 'no');
  if (keptOnly && (!await pathStands(parsed.controlPath,))) {
    await writeMessage({
      message: parsed.messagesFile,
      messagesFile: `Control socket connect(${parsed.controlPath}): No such file or directory`,
    });
    return 255;
  }
  /**
   Whether the call may open a kept connection.
   */
  const mayOpenKept = (parsed.controlPath !== '') && (parsed.controlPath !== 'none')
    && (parsed.controlMaster === 'auto');
  if (mayOpenKept && (!await pathStands(parsed.controlPath,))) {
    await writeFile(
      parsed.controlPath,
      parsed.alias,
    );
  }
  await appendFile(
    join(
      state,
      'calls.jsonl',
    ),
    `${JSON.stringify({
      alias: parsed.alias,
      at: Date.now(),
      kind: keptOnly ? 'kept' : 'direct',
    },)}\n`,
  );
  /**
   Alias world.
   */
  const world = await readWorld({
    alias: parsed.alias,
    root: state,
  },);
  /**
   Mode this alias world asks for.
   */
  const mode = world.mode ?? 'ok';
  if (mode === 'silent') {
    await delay(SILENT_HOLD_MS,);
    return 0;
  }
  if ((world.delayMs ?? 0) > 0)
    await delay(world.delayMs ?? 0,);
  /**
   Pause marker when the world names one, empty text otherwise.
   */
  const pauseContains = (world.pauseContains === undefined) ? '' : world.pauseContains;
  /**
   Remote words joined for the pause check.
   */
  const remoteText = parsed.remoteWords.join(' ',);
  if ((pauseContains !== '') && remoteText.includes(pauseContains,)) {
    /**
     Whether this gate was already reached by another call.
     */
    let gateReached = false;
    if ((world.pauseReached ?? '') !== '') {
      try {
        await readFile(
          world.pauseReached ?? '',
        );
        gateReached = true;
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
      }
    }
    if (!gateReached) {
      if ((world.pauseReached !== undefined) && (world.pauseReached !== '')) {
        await writeFile(
          world.pauseReached,
          'reached',
        );
      }
      /**
       Longest this paused call waits for its release file.
       */
      const pauseStartedAt = Date.now();
      while ((Date.now() - pauseStartedAt) < PAUSE_RELEASE_TIMEOUT_MS) {
        if ((world.pauseRelease ?? '') !== '') {
          try {
            // oxlint-disable-next-line no-await-in-loop -- one look for the release file per wait step
            await readFile(
              world.pauseRelease ?? '',
            );
            break;
          }
          catch (error: unknown) {
            if (!Error.isError(error,))
              throw error;
          }
        }
        // oxlint-disable-next-line no-await-in-loop -- waiting for the release file the test writes
        await delay(10,);
      }
    }
  }
  if (mode === 'broke') {
    await writeMessage({
      message: parsed.messagesFile,
      messagesFile: 'client_loop: send disconnect: Broken pipe',
    });
    return 255;
  }
  /**
   Alias's throwaway home.
   */
  const home = join(
    state,
    parsed.alias,
    'home',
  );
  await mkdir(
    home,
    { recursive: true, },
  );
  /**
   Third remote word, quotes read off.
   */
  const rawThird = parsed.remoteWords[2] ?? '';
  /**
   Third word without one outer quote pair.
   */
  const third = (rawThird.startsWith("'") && rawThird.endsWith("'"))
    ? rawThird.slice(
      1,
      -1,
    )
    : rawThird;
  if ((parsed.remoteWords[0] === 'sh') && (third === 'vm_stat')) {
    process.stdout
      .write('Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages free: 65536.\nPages inactive: 65536.\nPages speculative: 0.\n',);
    return 0;
  }
  if ((parsed.remoteWords[0] === 'sh') && (parsed.remoteWords[1] === '-c')) {
    /**
     Script text after `sh -c`, outer quotes removed.
     */
    const joined = parsed.remoteWords
      .slice(2,)
      .join(' ',);
    /**
     Unquoted script.
     */
    const script = (joined.startsWith("'") && joined.endsWith("'"))
      ? joined.slice(
        1,
        -1,
      )
        .replaceAll(
        String.raw`'\''`,
        "'",
        )
      : joined;
    /**
     What the script answered.
     */
    const result = await runShellScript({
      home,
      script,
    },);
    process.stdout
      .write(result.stdout,);
    process.stderr
      .write(result.stderr,);
    return result.status;
  }
  if ((parsed.remoteWords[0] === 'powershell')
    && parsed.remoteWords
      .includes('-EncodedCommand',)) {
    /**
     Encoded script.
     */
    const encoded = parsed.remoteWords[parsed.remoteWords
      .indexOf('-EncodedCommand',)
      + 1] ?? '';
    /**
     Decoded script text.
     */
    const script = Buffer.from(
      encoded,
      'base64',
    )
      .toString('utf16le',);
    /**
     What the script answered.
     */
    const result = await runPowerShellScript({
      home,
      script,
    },);
    process.stdout
      .write(result.stdout,);
    process.stderr
      .write(result.stderr,);
    return result.status;
  }
  return 0;
}

/**
 Whether a path stands there.

 @param path - path to look at

 @returns whether it exists

 @example
 ```ts
 await pathStands('/tmp');
 ```
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    try {
      await readdir(path,);
      return true;
    }
    catch (innerError: unknown) {
      if (!Error.isError(innerError,))
        throw innerError;
      return false;
    }
  }
}

process.exitCode = await main();

//endregion Running one invocation
