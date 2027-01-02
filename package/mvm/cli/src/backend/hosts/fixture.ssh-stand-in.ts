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
  createHash,
  randomUUID,
} from 'node:crypto';
import {
  appendFile,
  chmod,
  copyFile,
  mkdir,
  readFile,
  readdir,
  rm,
  stat,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
  resolve,
  sep,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { changeJsonStateFile, } from '../../fixture.json-state-file.ts';
/* oxlint-disable test-import/require-eventual-artifact -- The stand-in runs as source and must read the four Windows guest paths without loading the built program every host command starts it for. */
import {
  WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,
  WINDOWS_DEV_TOOLS_MANIFEST_PATH,
  WINDOWS_RUN_COMMIT_COMMAND_PATH,
  WINDOWS_RUN_COMMIT_SETUP_PATH,
} from '../../windows-guest-paths.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
/* oxlint-enable test-import/require-eventual-artifact */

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
 Sandbox operations the host task runs with `winapp`.
 */
const WINAPP_OPERATIONS: ReadonlySet<string> = new Set([
  'make-work-area',
  'exec',
  'push',
  'pull',
],);

/**
 Exit status `winapp` gave on 2026-12-31 for a command whose start folder did not
 exist in the sandbox.
 */
const WINAPP_REFUSED_STATUS = 70;

/**
 Start time the stand-in gives a task process, so a reused process number is told apart.
 */
const STANDIN_TASK_START_TIME = '2026-12-25T00:00:00.0000000Z';

/**
 Longest command line Windows accepts, in characters: a longer PowerShell
 encoded command broke the kept connection in the real run of 2026-12-25, so
 the stand-in refuses one the same way.
 */
const WINDOWS_COMMAND_LINE_MAX_CHARACTERS = 8_191;

/**
 A child process the stand-in task started, with its parent and start time.
 */
type StandInTaskChild = {
  readonly parentPid: number;
  readonly pid: number;
  readonly startTime: string;
};

/**
 Signature a stand-in PNG begins with, the PNG format's own eight bytes.
 */
const STAND_IN_PNG_SIGNATURE = Buffer.from(
  '89504e470d0a1a0a',
  'hex',
);

/**
 Middle bytes of a stand-in whole PNG, made-up body that stands for the chunks
 between the signature and the end chunk.
 */
const STAND_IN_PNG_BODY = Buffer.from(
  'stand-in screen png body',
  'ascii',
);

/**
 End chunk a whole stand-in PNG ends with: zero-length IEND and its CRC.
 */
const STAND_IN_PNG_IEND = Buffer.from(
  '0000000049454e44ae426082',
  'hex',
);

/**
 Progress text a guest PowerShell writes to standard error when
 `$ProgressPreference` is not set before the first statement.
 */
const WINDOWS_GUEST_PROGRESS_TEXT = '#< CLIXML\n<Objs Version="1.1.0.1"><Obj S="progress"><AV>Preparing modules for first use.</AV></Obj></Objs>\n';

/**
 Longest a paused call waits for its release file, in milliseconds.
 */
const PAUSE_RELEASE_TIMEOUT_MS = 30_000;

/**
 Made-up address the stand-in host gives every Linux Hyper-V machine it makes,
 so a readiness wait has an address to answer with. Stands for no real guest.
 */
const STANDIN_HYPER_V_GUEST_ADDRESS = '172.25.208.61';

/**
 Environment variable a test sets to put its own program folder first on the
 stand-in host's shell path.
 */
const HOST_PATH_PREFIX_ENV = 'MVM_FAKE_HOST_PATH_PREFIX';

/**
 Environment variable naming the largest piece of output the stand-in writes
 to its standard output at once; unset writes the whole text once.
 */
const SSH_STDOUT_PIECE_CHARS_ENV = 'MVM_FAKE_SSH_STDOUT_PIECE_CHARS';

/**
 Environment variable a test sets to remove one note, or the legacy notes file,
 just before the Windows stand-in reads it.
 */
const WINDOWS_VANISH_NOTE_ENV = 'MVM_FAKE_HOST_VANISH_WINDOWS_NOTE';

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
 What OpenSSH says to an option whose value it cannot read as a number, taken
 from OpenSSH 10.6 with `ssh -G -o <option> <host>`. On 2027-01-01 the Rust
 program sent `ControlPersist=ControlPersist=60`, this stand-in took it, and no
 test saw that the real program refuses it.
 */
const NUMBER_OPTION_REFUSALS: ReadonlyMap<string, string> = new Map([
  [
    'ConnectTimeout',
    'command-line line 0: invalid time value.',
  ],
  [
    'ControlPersist',
    'command-line line 0: Bad ControlPersist argument.',
  ],
  [
    'ServerAliveCountMax',
    'command-line line 0: integer value invalid.',
  ],
  [
    'ServerAliveInterval',
    'command-line line 0: invalid time value.',
  ],
],);

/**
 Finds the option OpenSSH would refuse because its value is no number.

 @param options - the `name=value` words of the `-o` options

 @returns what OpenSSH says to it, or empty text when it takes every option

 @example
 ```ts
 refusedNumberIn(['ConnectTimeout=ten',]); // 'command-line line 0: invalid time value.'
 ```
 */
function refusedNumberIn(options: readonly string[],): string {
  for (const option of options) {
    /**
     Name before the first equals sign.
     */
    const [name = '',] = option.split('=',);
    /**
     What OpenSSH says when this option's value is no number.
     */
    const refusal = NUMBER_OPTION_REFUSALS.get(name,) ?? '';
    /**
     Value behind the first equals sign.
     */
    const value = option.slice(name.length + 1,);
    if ((refusal !== '') && ((value === '') || Number.isNaN(Number(value,),)))
      return refusal;
  }
  return '';
}

/**
 What one ssh invocation asked for.
 */
type ParsedArgs = {
  readonly alias: string;
  readonly controlMaster: string;
  readonly controlPath: string;
  readonly controlPersist: string;
  readonly hostKeyAlias: string;
  readonly hostName: string;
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
    controlPersist: optionValue('ControlPersist',),
    hostKeyAlias: optionValue('HostKeyAlias',),
    hostName: optionValue('HostName',),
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
  if (messagesFile === '')
    return;
  // A swapped call would name the file after the message, in the folder the tests run in.
  if (!isAbsolute(messagesFile,))
    throw new Error(`the messages file names no whole path: ${messagesFile}`,);
  await appendFile(
    messagesFile,
    `${message}\n`,
  );
}

//endregion Argument parsing

//region Host paths

/**
 Default root of a Mac host's own files, whose stand-in home is the folder the
 stand-in was given rather than this computer's `/Volumes`.
 */
const MAC_HOST_ROOT = '/Volumes/MacData/mvm';

/**
 Whether a local path lies in a folder, the folder itself included.

 @param base - resolved folder

 @param path - resolved path

 @returns whether the path lies below the folder
 */
function pathIsBelow({
  base,
  path,
}: {
  readonly base: string;
  readonly path: string;
},): boolean {
  if (path === base)
    return true;
  return path.startsWith(`${base}${sep}`,);
}

/**
 Drive letter a Windows host path begins with, upper case, or empty text when
 the path begins with no drive and separator.

 @param path - path to look at

 @returns drive letter, or empty text
 */
function driveLetterOf(path: string,): string {
  if (path.length < 3)
    return '';
  if (path.charAt(1,) !== ':')
    return '';
  /**
   Letter of the drive, upper case.
   */
  const letter = path.charAt(0,)
    .toUpperCase();
  if ((letter < 'A') || (letter > 'Z'))
    return '';
  /**
   Separator just after the colon.
   */
  const separator = path.charAt(2,);
  if ((separator !== '\\') && (separator !== '/'))
    return '';
  return letter;
}

/**
 Whether a host path names a Windows drive path or the Mac default root.

 @param path - host path as the program under test spelled it

 @returns whether it names one of those host roots
 */
function isHostRootedPath(path: string,): boolean {
  if (driveLetterOf(path,) !== '')
    return true;
  if (path === MAC_HOST_ROOT)
    return true;
  return path.startsWith(`${MAC_HOST_ROOT}/`,);
}

/**
 Maps one host path to a local path below a folder the test gave the stand-in,
 or refuses one that names no whole path or leaves those folders. A Windows path
 such as `C:\ProgramData\mvm\hold-<random>.tmp` names no folder on Linux, so
 writing it as given would leave a file in the folder the stand-in runs in.

 @param home - alias throwaway home below the stand-in state folder

 @param path - host path as the program under test spelled it

 @returns local path below a folder of the test's own

 @throws Error when the path is relative or lies outside the folders the test gave
 */
function localHostPath({
  home,
  path,
}: {
  readonly home: string;
  readonly path: string;
},): string {
  if (path === '')
    return path;
  /**
   Drive letter the path begins with, empty when it names no Windows drive.
   */
  const driveName = driveLetterOf(path,);
  if (driveName !== '') {
    if ((state === '') || (!isAbsolute(state,)))
      throw new Error(`the host path ${path} names no folder the test gave the stand-in`,);
    /**
     Root below the alias home that holds this drive's files.
     */
    const root = resolve(
      join(
        home,
        'host-files',
        driveName,
      ),
    );
    /**
     Subfolders below the drive root, split on either Windows separator.
     */
    const segments = path.slice(3,)
      .split('\\')
      .join('/')
      .split('/')
      .filter(function named(segment,) {
        return segment !== '';
      },);
    /**
     Local path the host path names.
     */
    const mapped = resolve(
      join(
        root,
        ...segments,
      ),
    );
    if (!pathIsBelow({
      base: root,
      path: mapped,
    },))
      throw new Error(`the host path ${path} leaves the folder the test gave the stand-in`,);
    return mapped;
  }
  if (!path.startsWith('/',))
    throw new Error(`the host path ${path} names no whole path below the folder the test gave the stand-in`,);
  /**
   Path with every separator spelled `/`.
   */
  const normalized = path
    .split('\\')
    .join('/');
  if ((normalized === MAC_HOST_ROOT)
    || normalized.startsWith(`${MAC_HOST_ROOT}/`,)) {
    if ((state === '') || (!isAbsolute(state,)))
      throw new Error(`the host path ${path} names no folder the test gave the stand-in`,);
    return resolve(
      join(
        home,
        'host-files',
        normalized.slice(1,),
      ),
    );
  }
  /**
   Local path the host path names.
   */
  const resolved = resolve(normalized,);
  /**
   Host root folder the test named, empty when it named none.
   */
  const rootFolder = process.env
    .MVM_HOST_ROOT_FOLDER
    ?? '';
  /**
   Folders the test gave the stand-in: its state folder, that folder's parent
   and the host root the test named.
   */
  const bases = [
    state === '' ? '' : resolve(state,),
    state === '' ? '' : dirname(resolve(state,),),
    rootFolder === '' ? '' : resolve(rootFolder,),
  ]
    .filter(function given(base,) {
      return base !== '';
    },);
  if (!bases.some(function holds(base,) {
    return pathIsBelow({
      base,
      path: resolved,
    },);
  },))
    throw new Error(`the host path ${path} lies outside the folders the test gave the stand-in`,);
  return resolved;
}

/**
 Rewrites the host paths a PowerShell script names so every one lies below the
 folder the test gave the stand-in.

 @param home - alias throwaway home below the stand-in state folder

 @param script - PowerShell script text

 @returns script text whose host paths are local paths
 */
function mapHostPathsInScript({
  home,
  script,
}: {
  readonly home: string;
  readonly script: string;
},): string {
  /**
   Script pieces with mapped host paths collected so far.
   */
  const pieces: string[] = [];
  for (let cursor = 0; cursor < script.length;) {
    /**
     Position of the next single-quoted literal.
     */
    const open = script.indexOf(
      "'",
      cursor,
    );
    if (open === (-1)) {
      pieces.push(script.slice(cursor,),);
      break;
    }
    /**
     Literal read at that position.
     */
    const literal = readQuoted({
      open,
      text: script,
    },);
    /**
     Whether the literal names a Windows drive path or the Mac default root.
     */
    const isHostRooted = isHostRootedPath(literal.text,);
    pieces.push(
      script.slice(
        cursor,
        open,
      ),
      isHostRooted
        ? `'${localHostPath({
          home,
          path: literal.text,
        },)}'`
        : script.slice(
          open,
          literal.next,
        ),
    );
    cursor = literal.next;
  }
  return pieces.join('',);
}

//endregion Host paths

//region PowerShell emulation

/**
 One machine entry in a parsed alias world.
 */
type AliasVm = {
  readonly gone?: boolean;
  readonly address?: string;
  readonly addresses?: readonly string[];
};

/**
 A parsed alias world.
 */
type AliasWorld = {
  readonly cutOffOnStart?: boolean;
  readonly deadAddressDelayMs?: number;
  readonly deadAddresses?: readonly string[];
  readonly hostKeyAlias?: string;
  readonly hostname?: string;
  readonly port?: number;
  readonly proxyCommand?: string;
  readonly proxyJump?: string;
  readonly holder?: boolean;
  readonly delayMs?: number;
  readonly execEchoArgs?: boolean;
  readonly execStatus?: number;
  readonly execStderr?: string;
  readonly execStderrBase64?: string;
  readonly execStdout?: string;
  readonly execStdoutBase64?: string;
  readonly mode?: string;
  readonly screenMode?: string;
  readonly pauseContains?: string;
  readonly pauseReached?: string;
  readonly pauseRelease?: string;
  readonly vms?: Readonly<Record<string, AliasVm>>;
  readonly neighbors?: readonly {
    readonly mac?: string;
    readonly address?: string;
    readonly state?: string
  }[];
  readonly startFails?: string;
  readonly makerEndFails?: boolean;
  readonly sandboxStaysAfterStop?: boolean;
  readonly stopTaskFails?: boolean;
  readonly tasksLeftOnCutOff?: boolean;
  readonly taskChildren?: readonly StandInTaskChild[];
  readonly taskHostCallBroke?: boolean;
  readonly taskHostCallBrokeKind?: string;
  readonly taskNeverWritesIdentity?: boolean;
  readonly taskNeverWritesStatus?: boolean;
  readonly taskPid?: number;
  readonly taskProcessDied?: boolean;
  readonly taskProcessDiedPid?: number;
  readonly taskRunsMs?: number;
  readonly taskStartTime?: string;
  readonly runningTaskStartTime?: string;
  readonly refuseTaskFileRemoval?: boolean;
  readonly windowsIsoSource?: string;
  readonly windowsNativeStderr?: string;
  readonly hashDelayMs?: number;
  readonly directMode?: string;
  readonly windowsExecChunks?: readonly {
    readonly stream: string;
    readonly text?: string;
    readonly textBase64?: string;
    readonly delayMs?: number
  }[];
  readonly windowsExecFailAfterChunks?: boolean;
  readonly windowsExecHang?: boolean;
  readonly windowsExecSessionFailures?: number;
  readonly windowsPullSessionFailures?: number;
  readonly windowsExecSilentMs?: number;
  readonly windowsNeverAnswers?: boolean;
  readonly windowsStartFails?: string;
  readonly windowsRejectsTrue?: boolean;
  readonly windowsCorruptTransfer?: boolean;
  readonly windowsRunCommitSetupFails?: boolean;
  readonly buildFailAt?: string;
  readonly bakeFailLines?: readonly string[];
  readonly toolsBakeFailAt?: string;
  readonly toolsInstallDelayMs?: number;
  readonly toolsInstallFail?: boolean;
};

/**
 Keeps only string items of an unknown array value.

 @param value - value to read

 @returns string items, empty when the value is not an array
 */
function stringArrayOf(value: unknown,): readonly string[] {
  if (!Array.isArray(value,))
    return [];
  /**
   Items typed as unknown rather than any.
   */
  const items: readonly unknown[] = value;
  /**
   String items kept.
   */
  const strings: string[] = [];
  for (const item of items) {
    if ((typeof item) === 'string')
      strings.push(item,);
  }
  return strings;
}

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
    /**
     Machines the alias world knows.
     */
    const vms = isJsonValue(parsed.vms)
      ? Object.fromEntries(Object.entries(parsed.vms,)
        .map(function vmEntry([id, value,],) {
          /**
           Entry as a JSON object, or an empty one when it is not.
           */
          const entry = isJsonValue(value,) ? value : {};
          /**
           Addresses the entry names.
           */
          const addresses = stringArrayOf(entry.addresses,);
          return [
            id,
            {
              ...((entry.gone === true) ? { gone: true, } : {}),
              ...((typeof entry.address) === 'string' ? { address: entry.address, } : {}),
              ...((addresses.length === 0) ? {} : { addresses, }),
            },
          ] as const;
        },),)
      : undefined;
    /**
     Dead addresses the alias world names, empty when none.
     */
    const deadAddresses = stringArrayOf(parsed.deadAddresses,);
    /**
     Neighbour entries the alias world holds.
     */
    const neighbors = Array.isArray(parsed.neighbors)
      ? parsed.neighbors
        .filter(isJsonValue,)
        .map(function neighbor(entry: Readonly<Record<string, unknown>>,) {
          return {
            ...((typeof entry.address) === 'string' ? { address: entry.address, } : {}),
            ...((typeof entry.mac) === 'string' ? { mac: entry.mac, } : {}),
            ...((typeof entry.state) === 'string' ? { state: entry.state, } : {}),
          };
        },)
      : undefined;
    /**
     Child processes the task world starts.
     */
    const taskChildren = Array.isArray(parsed.taskChildren)
      ? parsed.taskChildren
        .filter(isJsonValue,)
        .map(function taskChild(entry: Readonly<Record<string, unknown>>,): StandInTaskChild {
          return {
            parentPid: ((typeof entry.parentPid) === 'number') ? entry.parentPid : 0,
            pid: ((typeof entry.pid) === 'number') ? entry.pid : 0,
            startTime: textOf(entry.startTime,),
          };
        },)
        .filter(function taskChildWhole(child,) {
          return (child.parentPid > 0)
            && (child.pid > 0)
            && (child.startTime !== '');
        },)
      : undefined;
    return {
      ...(parsed.cutOffOnStart === true ? { cutOffOnStart: true, } : {}),
      ...((typeof parsed.deadAddressDelayMs) === 'number'
        ? { deadAddressDelayMs: parsed.deadAddressDelayMs, }
        : {}),
      ...(deadAddresses.length > 0 ? { deadAddresses, } : {}),
      ...((typeof parsed.hostKeyAlias) === 'string' ? { hostKeyAlias: parsed.hostKeyAlias, } : {}),
      ...((typeof parsed.hostname) === 'string' ? { hostname: parsed.hostname, } : {}),
      ...((typeof parsed.port) === 'number' ? { port: parsed.port, } : {}),
      ...((typeof parsed.proxyCommand) === 'string' ? { proxyCommand: parsed.proxyCommand, } : {}),
      ...((typeof parsed.proxyJump) === 'string' ? { proxyJump: parsed.proxyJump, } : {}),
      ...(parsed.holder === true ? { holder: true, } : {}),
      ...(delayMs === undefined ? {} : { delayMs, }),
      ...((typeof parsed.windowsIsoSource) === 'string' ? { windowsIsoSource: parsed.windowsIsoSource, } : {}),
      ...((typeof parsed.windowsNativeStderr) === 'string' ? { windowsNativeStderr: parsed.windowsNativeStderr, } : {}),
      ...((typeof parsed.hashDelayMs) === 'number' ? { hashDelayMs: parsed.hashDelayMs, } : {}),
      ...((typeof parsed.directMode) === 'string' ? { directMode: parsed.directMode, } : {}),
      ...(parsed.windowsNeverAnswers === true ? { windowsNeverAnswers: true, } : {}),
      ...((typeof parsed.windowsStartFails) === 'string' ? { windowsStartFails: parsed.windowsStartFails, } : {}),
      ...(parsed.windowsRejectsTrue === true ? { windowsRejectsTrue: true, } : {}),
      ...(parsed.windowsExecFailAfterChunks === true ? { windowsExecFailAfterChunks: true, } : {}),
      ...(parsed.windowsExecHang === true ? { windowsExecHang: true, } : {}),
      ...((typeof parsed.windowsExecSessionFailures) === 'number'
        ? { windowsExecSessionFailures: parsed.windowsExecSessionFailures, }
        : {}),
      ...((typeof parsed.windowsPullSessionFailures) === 'number'
        ? { windowsPullSessionFailures: parsed.windowsPullSessionFailures, }
        : {}),
      ...((typeof parsed.windowsExecSilentMs) === 'number'
        ? { windowsExecSilentMs: parsed.windowsExecSilentMs, }
        : {}),
      ...(Array.isArray(parsed.windowsExecChunks)
        ? {
          windowsExecChunks: parsed.windowsExecChunks
            .filter(isJsonValue,)
            .map(function chunkOf(entry: Readonly<Record<string, unknown>>,) {
              return {
                delayMs: ((typeof entry.delayMs) === 'number') ? entry.delayMs : 0,
                stream: ((typeof entry.stream) === 'string') ? entry.stream : 'O',
                ...((typeof entry.text) === 'string' ? { text: entry.text, } : {}),
                ...((typeof entry.textBase64) === 'string' ? { textBase64: entry.textBase64, } : {}),
              };
            },),
        }
        : {}),
      ...(parsed.windowsCorruptTransfer === true ? { windowsCorruptTransfer: true, } : {}),
      ...(parsed.windowsRunCommitSetupFails === true ? { windowsRunCommitSetupFails: true, } : {}),
      ...((typeof parsed.buildFailAt) === 'string' ? { buildFailAt: parsed.buildFailAt, } : {}),
      ...((typeof parsed.toolsBakeFailAt) === 'string' ? { toolsBakeFailAt: parsed.toolsBakeFailAt, } : {}),
      ...((typeof parsed.toolsInstallDelayMs) === 'number' ? { toolsInstallDelayMs: parsed.toolsInstallDelayMs, } : {}),
      ...(parsed.toolsInstallFail === true ? { toolsInstallFail: true, } : {}),
      ...((stringArrayOf(parsed.bakeFailLines,)
        .length
        > 0) ? { bakeFailLines: stringArrayOf(parsed.bakeFailLines,), } : {}),
      ...(parsed.execEchoArgs === true ? { execEchoArgs: true, } : {}),
      ...((typeof parsed.execStatus) === 'number' ? { execStatus: parsed.execStatus, } : {}),
      ...((typeof parsed.execStderr) === 'string' ? { execStderr: parsed.execStderr, } : {}),
      ...((typeof parsed.execStderrBase64) === 'string' ? { execStderrBase64: parsed.execStderrBase64, } : {}),
      ...((typeof parsed.execStdout) === 'string' ? { execStdout: parsed.execStdout, } : {}),
      ...((typeof parsed.execStdoutBase64) === 'string' ? { execStdoutBase64: parsed.execStdoutBase64, } : {}),
      ...(mode === undefined ? {} : { mode, }),
      ...((typeof parsed.screenMode) === 'string' ? { screenMode: parsed.screenMode, } : {}),
      ...(pauseContains === undefined ? {} : { pauseContains, }),
      ...(pauseReached === undefined ? {} : { pauseReached, }),
      ...(pauseRelease === undefined ? {} : { pauseRelease, }),
      ...(vms === undefined ? {} : { vms, }),
      ...(neighbors === undefined ? {} : { neighbors, }),
      ...((typeof parsed.startFails) === 'string' ? { startFails: parsed.startFails, } : {}),
      ...(parsed.makerEndFails === true ? { makerEndFails: true, } : {}),
      ...(parsed.sandboxStaysAfterStop === true ? { sandboxStaysAfterStop: true, } : {}),
      ...(parsed.stopTaskFails === true ? { stopTaskFails: true, } : {}),
      ...(parsed.tasksLeftOnCutOff === true ? { tasksLeftOnCutOff: true, } : {}),
      ...(taskChildren === undefined ? {} : { taskChildren, }),
      ...(parsed.taskHostCallBroke === true ? { taskHostCallBroke: true, } : {}),
      ...((typeof parsed.taskHostCallBrokeKind) === 'string' ? { taskHostCallBrokeKind: parsed.taskHostCallBrokeKind, } : {}),
      ...(parsed.taskNeverWritesIdentity === true ? { taskNeverWritesIdentity: true, } : {}),
      ...(parsed.taskNeverWritesStatus === true ? { taskNeverWritesStatus: true, } : {}),
      ...((typeof parsed.taskPid) === 'number' ? { taskPid: parsed.taskPid, } : {}),
      ...(parsed.taskProcessDied === true ? { taskProcessDied: true, } : {}),
      ...((typeof parsed.taskProcessDiedPid) === 'number' ? { taskProcessDiedPid: parsed.taskProcessDiedPid, } : {}),
      ...((typeof parsed.taskRunsMs) === 'number' ? { taskRunsMs: parsed.taskRunsMs, } : {}),
      ...((typeof parsed.taskStartTime) === 'string' ? { taskStartTime: parsed.taskStartTime, } : {}),
      ...((typeof parsed.runningTaskStartTime) === 'string' ? { runningTaskStartTime: parsed.runningTaskStartTime, } : {}),
      ...(parsed.refuseTaskFileRemoval === true ? { refuseTaskFileRemoval: true, } : {}),
    };
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return {};
  }
}

/**
 Keeps only hexadecimal digits of text.

 @param text - text to filter

 @returns uppercase hexadecimal digits
 */
function hexDigitsOnly(text: string,): string {
  /**
   Hex digits kept so far.
   */
  const kept: string[] = [];
  for (const character of text.toUpperCase()) {
    if ('0123456789ABCDEF'.includes(character,))
      kept.push(character,);
  }
  return kept.join('',);
}

/**
 Reads a whole decimal number just after a marker in text.

 @param text - text holding the marker and number

 @param marker - text just before the number

 @returns the number, or zero when no number follows
 */
function numberAfter({
  marker,
  text,
}: {
  readonly marker: string;
  readonly text: string
},): number {
  /**
   Start of the number.
   */
  const from = text.indexOf(marker,) + marker.length;
  if (from < marker.length)
    return 0;
  /**
   Digits read so far.
   */
  const digits: string[] = [];
  for (const character of text.slice(
    from,
    from + 20
  )) {
    if (!'0123456789'.includes(character,))
      break;
    digits.push(character,);
  }
  return Number(digits.join('',),);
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
  const cursor = {
    at: script.indexOf(marker,),
    from: 0,
  };
  while (cursor.at !== (-1)) {
    /**
     Position of the opening quote after the marker.
     */
    const open = script.indexOf(
      "'",
      cursor.at + marker.length,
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
    cursor.at = script.indexOf(
      marker,
      cursor.from,
    );
  }
  return literals;
}

/**
 Reads the single-quoted literals of one PowerShell array literal after a marker.

 @param marker - text naming the array, ending at its ``@(``

 @param script - script text

 @returns the literals in order
 */
function quotedListAfter({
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
   Position just after the marker.
   */
  const at = script.indexOf(marker,);
  if (at === (-1))
    return literals;
  /**
   Scan position after the marker.
   */
  let cursor = at + marker.length;
  while (cursor < script.length) {
    /**
     Next character, which ends the array at its closing parenthesis.
     */
    const character = script.charAt(cursor,);
    if (character === ')') {
      break;
    }
    if (character === "'") {
      /**
       Literal read at this position.
       */
      const read = readQuoted({
        open: cursor,
        text: script,
      },);
      literals.push(read.text,);
      cursor = read.next;
      continue;
    }
    cursor += 1;
  }
  return literals;
}

/**
 Longest command line `cmd.exe` takes, which OpenSSH for Windows starts for each
 command:
 https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/command-line-string-limitation
 */
const WINDOWS_COMMAND_LINE_LIMIT = 8_191;

/**
 Reads this invocation's standard input as text, empty when none arrives.

 @returns standard input text
 */
async function readAllStdin(): Promise<string> {
  /**
   Pieces collected so far.
   */
  const pieces: Buffer[] = [];
  for await (const piece of process.stdin) {
    pieces.push(Buffer.isBuffer(piece,) ? piece : Buffer.from(String(piece,),),);
  }
  return Buffer.concat(pieces,)
    .toString('utf8',);
}

/**
 One stream's bytes as base64.

 @param stream - text or bytes to encode

 @returns base64 text
 */
function base64Of(stream: string | Uint8Array,): string {
  if ((typeof stream) === 'string') {
    return Buffer.from(
      stream,
      'utf8',
    )
      .toString('base64',);
  }
  return Buffer.from(stream,)
    .toString('base64',);
}

/**
 Text one value holds when it is a string, empty text otherwise.

 @param value - parsed value

 @returns the text, or empty text
 */
function textOf(value: unknown,): string {
  return ((typeof value) === 'string') ? value : '';
}

/**
 Reads the base64 JSON payload on a marker line of a script.

 @param marker - line prefix naming the request

 @param script - script text

 @returns parsed payload

 @example
 ```ts
 linePayload({ marker: '# x ', script: '# x e30=' }); // {}
 ```
 */
function linePayload({
  marker,
  script,
}: {
  readonly marker: string;
  readonly script: string;
},): Record<string, unknown> {
  /**
   Line carrying the marker.
   */
  const line = script.split('\n',)
    .find(function marked(entry,) {
      return entry.startsWith(marker,);
    },);
  if (line === undefined)
    return {};
  try {
    /**
     Parsed request object.
     */
    const parsed: unknown = JSON.parse(Buffer.from(
      line.slice(marker.length,),
      'base64',
    )
      .toString('utf8',),);
    return isJsonValue(parsed,) ? parsed : {};
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return {};
  }
}

/**
 Reads the sandbox identifiers the stand-in host has open.

 @param stateFile - file holding the list

 @returns identifiers
 */
async function readSandboxes(stateFile: string,): Promise<string[]> {
  try {
    /**
     Parsed list value.
     */
    const parsed: unknown = JSON.parse(await readFile(
      stateFile,
      'utf8',
    ),);
    return Array.isArray(parsed,)
      ? parsed.filter(function id(entry,): entry is string {
        return (typeof entry) === 'string';
      },)
      : [];
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Applies one change to the stand-in host's open sandbox identifiers under its
 lock.

 @param stateFile - file holding the list

 @param change - the identifiers the change leaves and what to return

 @returns what the change answered
 */
async function changeSandboxes<Result>({
  stateFile,
  change,
}: {
  readonly stateFile: string;
  readonly change: (current: readonly string[],) => readonly [
    readonly string[],
    Result,
  ];
},): Promise<Result> {
  await mkdir(
    stateFile.slice(
      0,
      stateFile.lastIndexOf('/',),
    ),
    { recursive: true, },
  );
  return await changeJsonStateFile({
    change,
    path: stateFile,
    read: async function readCurrent(): Promise<readonly string[]> {
      return await readSandboxes(stateFile,);
    },
  },);
}

/**
 Removes one temporary task name from the stand-in task map.

 @param tasksFile - file mapping task names to their records

 @param taskName - task name to remove
 */
async function removeTask({
  taskName,
  tasksFile,
}: {
  readonly taskName: string;
  readonly tasksFile: string;
},): Promise<void> {
  await mkdir(
    tasksFile.slice(
      0,
      tasksFile.lastIndexOf('/',),
    ),
    { recursive: true, },
  );
  await changeJsonStateFile({
    change: function withoutTask(current: Readonly<Record<string, unknown>>,) {
      /**
       Map without this task.
       */
      const map = { ...current, };
      Reflect.deleteProperty(
        map,
        taskName,
      );
      return [
        map,
        undefined,
      ] as const;
    },
    path: tasksFile,
    read: async function readMap(): Promise<Readonly<Record<string, unknown>>> {
      try {
        /**
         Parsed map.
         */
        const parsed: unknown = JSON.parse(await readFile(
          tasksFile,
          'utf8',
        ),);
        return isJsonValue(parsed,) ? parsed : {};
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
        return {};
      }
    },
  },);
}

/**
 Records one task name in the stand-in task map.

 @param tasksFile - file mapping task names to their records

 @param taskName - task name to add
 */
async function recordTask({
  taskName,
  tasksFile,
}: {
  readonly taskName: string;
  readonly tasksFile: string;
},): Promise<void> {
  await mkdir(
    tasksFile.slice(
      0,
      tasksFile.lastIndexOf('/',),
    ),
    { recursive: true, },
  );
  await changeJsonStateFile({
    change: function withTask(current: Readonly<Record<string, unknown>>,) {
      return [
        {
          ...current,
          [taskName]: { at: Date.now(), },
        },
        undefined,
      ] as const;
    },
    path: tasksFile,
    read: async function readMap(): Promise<Readonly<Record<string, unknown>>> {
      try {
        /**
         Parsed map.
         */
        const parsed: unknown = JSON.parse(await readFile(
          tasksFile,
          'utf8',
        ),);
        return isJsonValue(parsed,) ? parsed : {};
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
        return {};
      }
    },
  },);
}

/**
 Records one sandbox event the tests read.

 @param alias - SSH alias

 @param event - event record
 */
async function recordSandboxEvent({
  alias,
  event,
}: {
  readonly alias: string;
  readonly event: Record<string, unknown>;
},): Promise<void> {
  await mkdir(
    join(
      state,
      alias,
    ),
    { recursive: true, },
  );
  await appendFile(
    join(
      state,
      alias,
      'sandbox-events.jsonl',
    ),
    `${JSON.stringify(event)}\n`,
  );
}

/**
 Emulates one Windows Sandbox operation the host task asks for.

 @param script - script text holding the base64 request

 @returns exit status and both streams
 */
async function runSandboxRequest({ script, }: { readonly script: string; },): Promise<{
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
}> {
  /**
   Request payload.
   */
  const payload = linePayload({
    marker: '# mvm-sandbox-request ',
    script,
  },);
  /**
   Alias this call reaches.
   */
  const alias = process.env
    .MVM_FAKE_HOST_ALIAS
    ?? '';
  /**
   World of this alias.
   */
  const world = await readWorld({
    alias,
    root: state,
  },);
  /**
   File holding the open sandbox identifiers.
   */
  const sandboxesFile = join(
    state,
    alias,
    'sandboxes.json',
  );
  /**
   File mapping temporary task names to records.
   */
  const tasksFile = join(
    state,
    alias,
    'tasks.json',
  );
  /**
   Operation asked.
   */
  const operation = isJsonValue(payload.operation,) ? payload.operation : {};
  /**
   Kind of operation.
   */
  const kind = textOf(operation.kind,);
  /**
   Operation's sandbox identity, when it names one.
   */
  const sandboxId = textOf(operation.sandboxId,);
  /**
   Temporary task name of this call.
   */
  const taskName = textOf(payload.taskName,);
  /**
   Paths this call writes its streams and status to.
   */
  const paths = isJsonValue(payload.paths,) ? payload.paths : {};
  /**
   Identity file the task writes its process into, empty when it writes none.
   */
  const identityPath = textOf(paths.identityPath,);
  /**
   Attempt folder the request names.
   */
  const requestFolder = textOf(payload.folder,);
  /**
   Process number the task writes into its identity file.
   */
  const taskPid = world.taskPid ?? process.pid;
  /**
   Start time the task writes into its identity file.
   */
  const taskStartTime = world.taskStartTime ?? STANDIN_TASK_START_TIME;
  /**
   Whether the task's own process died before its status appeared.
   */
  const taskParentDied = (world.taskProcessDied === true)
    && ((world.taskProcessDiedPid === undefined) || (world.taskProcessDiedPid === taskPid));
  if ((identityPath !== '') && (world.taskNeverWritesIdentity !== true)) {
    await mkdir(
      requestFolder,
      { recursive: true, },
    );
    await writeFile(
      identityPath,
      JSON.stringify({
        pid: taskPid,
        startTime: taskStartTime,
      },),
    );
  }
  /**
   Task script path the host call writes before registering the task.
   */
  const scriptPath = textOf(payload.scriptPath,);
  if (scriptPath !== '') {
    await mkdir(
      requestFolder,
      { recursive: true, },
    );
    await writeFile(
      scriptPath,
      '',
    );
  }
  /**
   Wait bound the task script names, zero when it names none.
   */
  const boundMs = numberAfter({
    marker: '$mvmDeadline = (Get-Date).AddMilliseconds(',
    text: script,
  },);
  if (taskParentDied) {
    if (!script.includes('$mvmTaskId',)) {
      return {
        status: 1,
        stderr: 'the host wait has no end: it does not look for the dead task process\n',
        stdout: '',
      };
    }
    await mkdir(
      requestFolder,
      { recursive: true, },
    );
    await writeFile(
      join(
        requestFolder,
        'task-alive',
      ),
      identityPath,
    );
    if (textOf(paths.stdoutPath,) !== '') {
      await writeFile(
        textOf(paths.stdoutPath,),
        world.execStdout ?? '',
      );
    }
    if (textOf(paths.stderrPath,) !== '') {
      await writeFile(
        textOf(paths.stderrPath,),
        world.execStderr ?? '',
      );
    }
    await recordSandboxEvent({
      alias,
      event: {
        event: 'task-process-gone',
        kind,
        pid: taskPid,
        startTime: taskStartTime,
      },
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'TASK_TIMEOUT\n',
    };
  }
  if (world.taskNeverWritesIdentity === true) {
    if (!script.includes('$mvmStartDeadline',)) {
      return {
        status: 1,
        stderr: 'the host wait has no end: the task wrote no identity file\n',
        stdout: '',
      };
    }
    await recordSandboxEvent({
      alias,
      event: {
        event: 'task-no-identity',
        kind,
        pid: taskPid,
        startTime: taskStartTime,
      },
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'TASK_TIMEOUT\n',
    };
  }
  if ((world.taskHostCallBroke === true)
    && ((world.taskHostCallBrokeKind === undefined)
      || (world.taskHostCallBrokeKind === kind))) {
    if (kind !== 'start') {
      await writeFile(
        join(
          requestFolder,
          'task-alive',
        ),
        identityPath,
      );
    }
    if (kind === 'start') {
      await mkdir(
        requestFolder,
        { recursive: true, },
      );
      await writeFile(
        join(
          requestFolder,
          'sandbox-id',
        ),
        sandboxId,
      );
      await recordTask({
        taskName,
        tasksFile,
      },);
    }
    if (textOf(paths.stdoutPath,) !== '') {
      await writeFile(
        textOf(paths.stdoutPath,),
        world.execStdout ?? '',
      );
    }
    if (textOf(paths.stderrPath,) !== '') {
      await writeFile(
        textOf(paths.stderrPath,),
        world.execStderr ?? '',
      );
    }
    await recordSandboxEvent({
      alias,
      event: {
        event: 'task-host-call-broke',
        kind,
        pid: taskPid,
        startTime: taskStartTime,
      },
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'HOST_CALL_BROKE\n',
    };
  }
  if ((world.taskNeverWritesStatus === true)
    || ((boundMs > 0) && ((world.taskRunsMs ?? 0) > boundMs))) {
    await writeFile(
      join(
        requestFolder,
        'task-alive',
      ),
      identityPath,
    );
    if (textOf(paths.stdoutPath,) !== '') {
      await writeFile(
        textOf(paths.stdoutPath,),
        world.execStdout ?? '',
      );
    }
    if (textOf(paths.stderrPath,) !== '') {
      await writeFile(
        textOf(paths.stderrPath,),
        world.execStderr ?? '',
      );
    }
    await recordSandboxEvent({
      alias,
      event: {
        event: 'task-timeout',
        kind,
        pid: taskPid,
        startTime: taskStartTime,
      },
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'TASK_TIMEOUT\n',
    };
  }
  /**
   Writes the call's streams and status files.

   @param status - exit status to record

   @param stdout - standard output text to write

   @param stderr - standard error bytes or text to write

   @returns the task done answer
   */
  async function finish({
    status,
    stderr,
    stdout,
  }: {
    readonly status: number;
    readonly stderr: string | Uint8Array;
    readonly stdout: string | Uint8Array;
  },): Promise<{
    readonly status: number;
    readonly stderr: string;
    readonly stdout: string;
  }> {
    /**
     Output path the script names.
     */
    const statusPath = textOf(paths.statusPath,);
    /**
     Output path the script names.
     */
    const stdoutPath = textOf(paths.stdoutPath,);
    /**
     Output path the script names.
     */
    const stderrPath = textOf(paths.stderrPath,);
    await Promise.all([
      stdoutPath,
      stderrPath,
      statusPath,
    ].map(async function makeParent(path,) {
      if (path === '')
        return;
      await mkdir(
        path.slice(
          0,
          Math.max(
            path.lastIndexOf('/'),
            path.lastIndexOf('\\',),
          ),
        ),
        { recursive: true, },
      );
    },),);
    if (stdoutPath !== '')
      await writeFile(
        stdoutPath,
        stdout,
      );
    if (stderrPath !== '')
      await writeFile(
        stderrPath,
        stderr,
      );
    if (statusPath !== '')
      await writeFile(
        statusPath,
        String(status,),
      );
    /**
     Answer lines the host call prints for the finished task.
     */
    const answer = [
      `MVM_SBX_STATUS ${String(status,)}`,
      `MVM_SBX_STDOUT ${base64Of(stdout,)}`,
      `MVM_SBX_STDERR ${base64Of(stderr,)}`,
      '',
    ]
      .join('\n',);
    await Promise.all(
      [
        statusPath,
        stdoutPath,
        stderrPath,
        scriptPath,
        ...(kind === 'start' ? [] : [identityPath,]),
      ]
        .filter(function present(path,) {
          return path !== '';
        },)
        .map(async function remove(taskPath,) {
          await rm(
            taskPath,
            { force: true, },
          );
        },),
    );
    return {
      status: 0,
      stderr: '',
      stdout: answer,
    };
  }
  if (kind === 'list') {
    /**
     Open identifiers.
     */
    const ids = await readSandboxes(sandboxesFile,);
    return await finish({
      status: 0,
      stderr: '',
      stdout: JSON.stringify({ WindowsSandboxEnvironments: ids, },),
    },);
  }
  if (kind === 'start') {
    /**
     Attempt folder the start writes its identity files into.
     */
    const folder = textOf(operation.folder,) || textOf(payload.folder,);
    await mkdir(
      folder,
      { recursive: true, },
    );
    await writeFile(
      join(
        folder,
        'maker.json',
      ),
      JSON.stringify({
        pid: taskPid,
        startTime: taskStartTime,
      },),
    );
    await writeFile(
      join(
        folder,
        'sandbox-id',
      ),
      sandboxId,
    );
    await recordTask({
      taskName,
      tasksFile,
    },);
    if (world.cutOffOnStart === true) {
      await changeSandboxes({
        change: function addCutOffSandbox(current,) {
        /**
         Open identifiers after this start.
         */
          const ids = [...current,];
          if ((!ids.includes(sandboxId,)) && (world.startFails === undefined))
            ids.push(sandboxId,);
          return [
            ids,
            undefined,
          ] as const;
        },
        stateFile: sandboxesFile,
      },);
      return {
        status: 0,
        stderr: '',
        stdout: 'TASK_TIMEOUT\n',
      };
    }
    if (world.startFails !== undefined) {
      await removeTask({
        taskName,
        tasksFile,
      },);
      return await finish({
        status: 1,
        stderr: world.startFails,
        stdout: '',
      },);
    }
    /**
     Whether this start took room, or found another sandbox open.
     */
    const startOutcome = await changeSandboxes({
      change: function addStartedSandbox(current,) {
        if ((current.length > 0) && (!current.includes(sandboxId,)))
          return [
            current,
            'busy',
          ] as const;
        /**
         Open identifiers after this start.
         */
        const ids = current.includes(sandboxId,) ? [...current,] : [
          ...current,
          sandboxId,
        ];
        return [
          ids,
          'started',
        ] as const;
      },
      stateFile: sandboxesFile,
    },);
    if (startOutcome === 'busy') {
      await removeTask({
        taskName,
        tasksFile,
      },);
      return await finish({
        status: 1,
        stderr: 'Application cannot be run more than once (0x800401F6 (CO_E_APPSINGLEUSE))',
        stdout: '',
      },);
    }
    await removeTask({
      taskName,
      tasksFile,
    },);
    return await finish({
      status: 0,
      stderr: '',
      stdout: JSON.stringify({ Id: sandboxId, },),
    },);
  }
  if (kind === 'stop') {
    if (world.sandboxStaysAfterStop !== true) {
      await changeSandboxes({
        change: function removeStoppedSandbox(current,) {
          return [
            current.filter(function keep(id,) {
              return id !== sandboxId;
            },),
            undefined,
          ] as const;
        },
        stateFile: sandboxesFile,
      },);
    }
    await removeTask({
      taskName,
      tasksFile,
    },);
    return await finish({
      status: 0,
      stderr: '',
      stdout: JSON.stringify({ Stopped: true, },),
    },);
  }
  if (WINAPP_OPERATIONS.has(kind,)) {
    /**
     Log file naming every winapp call.
     */
    const callsFile = join(
      state,
      alias,
      'winapp-calls.jsonl',
    );
    await mkdir(
      join(
        state,
        alias,
      ),
      { recursive: true, },
    );
    await appendFile(
      callsFile,
      `${JSON.stringify({
        kind,
        sandboxId,
        taskName,
      },)}\n`,
    );
    /**
     Folder in which the stand-in keeps guest files. It stands for the work area,
     which a fresh sandbox does not have.
     */
    const guestRoot = join(
      state,
      alias,
      'guest',
    );
    if (kind === 'make-work-area') {
      await mkdir(
        guestRoot,
        { recursive: true, },
      );
      return await finish({
        status: 0,
        stderr: '',
        stdout: '',
      },);
    }
    /**
     Names of what stands in this host's state folder.
     */
    const standing = await readdir(join(
      state,
      alias,
    ),);
    if ((kind === 'exec') && (!standing.includes('guest',))) {
      return await finish({
        status: WINAPP_REFUSED_STATUS,
        stderr: String.raw`The working directory 'C:\WinApp\work' does not exist inside Windows Sandbox.`,
        stdout: '',
      },);
    }
    if (kind === 'exec') {
      return await finish({
        status: world.execStatus ?? 0,
        stderr: world.execStderrBase64 === undefined
          ? (world.execStderr ?? '')
          : Buffer.from(
            world.execStderrBase64,
            'base64',
          ),
        stdout: world.execStdoutBase64 === undefined
          ? (world.execStdout ?? '')
          : Buffer.from(
            world.execStdoutBase64,
            'base64',
          ),
      },);
    }
    /**
     Guest path the operation names.
     */
    const guestPath = textOf(operation.guestPath,);
    /**
     Host path the operation names.
     */
    const hostPath = textOf(operation.hostPath,);
    if (kind === 'push') {
      await mkdir(
        guestRoot,
        { recursive: true, },
      );
      await writeFile(
        join(
          guestRoot,
          guestPath.replaceAll(
            '\\',
            '/'
          ),
        ),
        await readFile(hostPath,),
      );
    }
    else {
      /**
       Guest file.
       */
      const guestFile = join(
        guestRoot,
        guestPath.replaceAll(
          '\\',
          '/'
        ),
      );
      await mkdir(
        hostPath.slice(
          0,
          Math.max(
            hostPath.lastIndexOf('/'),
            hostPath.lastIndexOf('\\',),
          ),
        ),
        { recursive: true, },
      );
      try {
        await writeFile(
          hostPath,
          await readFile(guestFile,),
        );
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
        await removeTask({
          taskName,
          tasksFile,
        },);
        return await finish({
          status: 1,
          stderr: `cannot find ${guestPath} in the sandbox`,
          stdout: '',
        },);
      }
    }
    await removeTask({
      taskName,
      tasksFile,
    },);
    return await finish({
      status: 0,
      stderr: '',
      stdout: '',
    },);
  }
  return await finish({
    status: 1,
    stderr: `unknown sandbox operation ${kind}`,
    stdout: '',
  },);
}

//region Windows machines under Hyper-V

/**
 One Hyper-V machine the stand-in host remembers.
 */
type StandInHyperVVM = {
  readonly id: string;
  readonly name: string;
  readonly folder: string;
  readonly diskPath: string;
  readonly parentPath: string;
  readonly state: string;
  readonly computerName: string;
  readonly mac: string;
  readonly networkAdapter: boolean;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
};

/**
 File holding the stand-in host's Hyper-V machines for one alias.

 @param alias - SSH alias

 @returns JSON file path
 */
function hyperVVmsFile(alias: string,): string {
  return join(
    state,
    alias,
    'hyperv-vms.json',
  );
}

/**
 Reads the stand-in host's Hyper-V machines.

 @param alias - SSH alias

 @returns machine records
 */
async function readHyperVVms(alias: string,): Promise<StandInHyperVVM[]> {
  try {
    /**
     Parsed file value.
     */
    const parsed: unknown = JSON.parse(await readFile(
      hyperVVmsFile(alias,),
      'utf8',
    ),);
    if (!Array.isArray(parsed,))
      return [];
    /**
     Machine records collected.
     */
    const vms: StandInHyperVVM[] = [];
    for (const value of parsed) {
      if (!isJsonValue(value,))
        continue;
      vms.push({
        computerName: textOf(value.computerName,),
        diskPath: textOf(value.diskPath,),
        folder: textOf(value.folder,),
        id: textOf(value.id,),
        mac: textOf(value.mac,),
        ...((typeof value.memoryGiB) === 'number' ? { memoryGiB: value.memoryGiB, } : {}),
        name: textOf(value.name,),
        networkAdapter: value.networkAdapter !== false,
        parentPath: textOf(value.parentPath,),
        state: textOf(value.state,),
        ...((typeof value.vcpus) === 'number' ? { vcpus: value.vcpus, } : {}),
      },);
    }
    return vms;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Writes the stand-in host's Hyper-V machines.

 @param alias - SSH alias

 @param vms - machine records
 */
async function writeHyperVVms({
  alias,
  vms,
}: {
  readonly alias: string;
  readonly vms: readonly StandInHyperVVM[];
},): Promise<void> {
  /**
   Folder holding the machine file.
   */
  const file = hyperVVmsFile(alias,);
  await mkdir(
    file.slice(
      0,
      file.lastIndexOf('/',),
    ),
    { recursive: true, },
  );
  await writeFile(
    file,
    JSON.stringify(vms,),
  );
}

/**
 Guest file path in the stand-in guest's own filesystem.

 @param guestPath - path in the guest

 @returns local stand-in path
 */
function standInGuestFile(guestPath: string,): string {
  /**
   Alias this call reaches.
   */
  const alias = process.env
    .MVM_FAKE_HOST_ALIAS
    ?? '';
  /**
   Path with separators normalized and the drive colon removed.
   */
  const normalized = guestPath.replaceAll(
    '\\',
    '/',
  )
    .replaceAll(
    ':',
    '',
    );
  /**
   Guest path with no leading slash.
   */
  const clean = (function withoutLeadingSlashes(): string {
    /**
     First kept character index.
     */
    let start = 0;
    while ((start < normalized.length) && (normalized.charAt(start,) === '/'))
      start += 1;
    return normalized.slice(start,);
  })();
  return join(
    state,
    alias,
    'hyperv-guest',
    clean,
  );
}

/**
 Finds the machine a state answer names by identifier or folder.

 @param vms - machines on the host

 @param lookupId - identifier named by the state line

 @param lookupFolder - folder named by the state line

 @returns matching machines, empty when none stands
 */
function findStateMachine({
  vms,
  lookupId,
  lookupFolder,
}: {
  readonly vms: readonly StandInHyperVVM[];
  readonly lookupId: string;
  readonly lookupFolder: string;
},): readonly StandInHyperVVM[] {
  if (lookupId !== '')
    return vms.filter(function matchedById(entry,) {
      return entry.id === lookupId;
    },);
  return vms.filter(function matchedByFolder(entry,) {
    return (entry.folder === lookupFolder)
      || entry.folder
        .startsWith(`${lookupFolder}\\`,);
  },);
}

/**
 Writes standard output text in pieces of the size the environment names, so a
 control sees a long line arrive in many chunks.

 @param text - text to write
 */
function writeStdoutInPieces(text: string,): void {
  /**
   Largest piece written at once, zero when the test named none.
   */
  const pieceChars = Number(process.env[SSH_STDOUT_PIECE_CHARS_ENV] ?? '0');
  if ((!Number.isInteger(pieceChars,)) || (pieceChars <= 0)) {
    process.stdout
      .write(text,);
    return;
  }
  for (let at = 0; at < text.length; at += pieceChars) {
    process.stdout
      .write(text.slice(
        at,
        at + pieceChars,
      ),);
  }
}

/**
 Reads the exit status a cmd /c line in a PowerShell body names.

 @param body - PowerShell body text

 @returns exit status named by the cmd line, or zero when none is named
 */
function cmdExitStatusOf(body: string,): number {
  /**
   cmd /c argument the body names.
   */
  const cmdMarker = "'/c' ";
  /**
   Position of the cmd switch marker.
   */
  const cmdAt = body.indexOf(cmdMarker,);
  if (cmdAt === (-1))
    return 0;
  /**
   Opening quote of the cmd command line.
   */
  const open = body.indexOf(
    "'",
    cmdAt + cmdMarker.length,
  );
  if (open === (-1))
    return 0;
  /**
   Unquoted cmd command line.
   */
  const cmdLine = readQuoted({
    open,
    text: body,
  },)
    .text;
  for (const part of cmdLine.split(' & ',)) {
    /**
     Trimmed command piece.
     */
    const piece = part.trim();
    if (!piece.toLowerCase()
      .startsWith('exit '))
      continue;
    /**
     Numeric status named by the piece.
     */
    const value = Number(piece.slice(5,)
      .trim(),);
    if (Number.isFinite(value,))
      return value;
  }
  return 0;
}

/**
 Models the guest command a PowerShell body runs, for stand-in checks of
 echo, error and exit words.

 @param body - PowerShell body text

 @returns fake status and both streams
 */
function emulateWindowsCommandBody(body: string,): {
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
} {
  /**
   Status answered.
   */
  const status = cmdExitStatusOf(body,);
  /**
   Streams collected.
   */
  const streams: {
    stdout: string;
    stderr: string;
  } = {
    stderr: '',
    stdout: '',
  };
  /**
   First word the newer several-word body names, empty when the body is the
   older shape.
   */
  const commandName = body.includes('$mvmCommandName = ')
    ? quotedAfter({
      marker: '$mvmCommandName = ',
      script: body,
    },)
    : '';
  if (commandName !== '') {
    /**
     Arguments the newer body names as PowerShell values.
     */
    const args = quotedListAfter({
      marker: '$mvmArguments = @(',
      script: body,
    },);
    /**
     Lowered command name.
     */
    const lowered = commandName.toLowerCase();
    if ((lowered === 'cmd') || (lowered === 'cmd.exe')) {
      /**
       Position of the /c or /k switch among the arguments.
       */
      const switchAt = args.findIndex(function isSwitch(arg,) {
        return (arg.toLowerCase() === '/c') || (arg.toLowerCase() === '/k');
      },);
      /**
       Command line after the switch.
       */
      const cmdLine = (switchAt === (-1)) ? '' : args.slice(switchAt + 1,)
        .join(' ',);
      for (const part of cmdLine.split(' & ',)) {
        /**
         Trimmed command piece.
         */
        const piece = part.trim();
        if (!piece.toLowerCase()
          .startsWith('echo '))
          continue;
        /**
         Echoed text without its redirection.
         */
        const text = piece.slice(5,);
        if (text.includes('1>&2',))
          streams.stderr += `${text.replace(
            '1>&2',
            '',
          )
            .trim()}\n`;
        else
          streams.stdout += `${text}\n`;
      }
      /**
       Exit status the cmd line names.
       */
      let cmdStatus = 0;
      for (const part of cmdLine.split(' & ',)) {
        /**
         Trimmed command piece.
         */
        const piece = part.trim();
        if (piece.toLowerCase()
          .startsWith('exit ')) {
          /**
           Numeric status named by the piece.
           */
          const value = Number(piece.slice(5,)
            .trim(),);
          if (Number.isFinite(value,))
            cmdStatus = value;
        }
      }
      return {
        status: cmdStatus,
        stderr: streams.stderr,
        stdout: streams.stdout,
      };
    }
    if (lowered === 'write-output') {
      for (const arg of args) {
        streams.stdout += `${arg}\n`;
      }
    }
    return {
      status: Number.isFinite(status,) ? status : 0,
      stderr: streams.stderr,
      stdout: streams.stdout,
    };
  }
  /**
   cmd /c argument the body names.
   */
  const cmdMarker = "'/c' ";
  /**
   Position of the cmd switch marker.
   */
  const cmdAt = body.indexOf(cmdMarker,);
  if (cmdAt !== (-1)) {
    /**
     Opening quote of the cmd command line.
     */
    const open = body.indexOf(
      "'",
      cmdAt + cmdMarker.length,
    );
    /**
     Unquoted cmd command line.
     */
    const cmdLine = (open === (-1))
      ? ''
      : readQuoted({
        open,
        text: body,
      },)
        .text;
    for (const part of cmdLine.split(' & ',)) {
      /**
       Trimmed command piece.
       */
      const piece = part.trim();
      if (!piece.toLowerCase()
        .startsWith('echo ',))
        continue;
      /**
       Echoed text without its redirection.
       */
      const text = piece.slice(5,);
      if (text.includes('1>&2',))
        streams.stderr += `${text.replace(
          '1>&2',
          '',
        )
          .trim()}\n`;
      else
        streams.stdout += `${text}\n`;
    }
  }
  else {
    /**
     Position scanned so far.
     */
    let at = 0;
    while (at < body.length) {
      /**
       Next Write-Output occurrence.
       */
      const found = body.indexOf(
        'Write-Output ',
        at,
      );
      if (found === (-1))
        break;
      /**
       End of that line.
       */
      const lineEnd = body.indexOf(
        '\n',
        found,
      );
      /**
       Written text.
       */
      const raw = body.slice(
        found + 'Write-Output '.length,
        (lineEnd === (-1)) ? body.length : lineEnd,
      )
        .trim();
      /**
       Unquoted text.
       */
      const text = (raw.startsWith("'") && raw.endsWith("'"))
        ? raw.slice(
          1,
          -1,
        )
        : raw;
      streams.stdout += `${text.replaceAll(
        "''",
        "'",
      )}\n`;
      at = (lineEnd === (-1)) ? body.length : lineEnd + 1;
    }
  }
  return {
    status: Number.isFinite(status,) ? status : 0,
    stderr: streams.stderr,
    stdout: streams.stdout,
  };
}

/**
 Records one Windows run-commit guest script the stand-in received.

 @param kind - setup or command

 @param script - PowerShell script text

 @returns the script text the machine has after the push
 */
async function recordWindowsRunCommitStep({
  kind,
  script,
}: {
  readonly kind: string;
  readonly script: string;
},): Promise<string> {
  /**
   Alias this call reaches.
   */
  const alias = process.env
    .MVM_FAKE_HOST_ALIAS
    ?? '';
  /**
   Guest path the phase's script was pushed to.
   */
  const guestPath = (kind === 'setup')
    ? WINDOWS_RUN_COMMIT_SETUP_PATH
    : WINDOWS_RUN_COMMIT_COMMAND_PATH;
  /**
   Script text the machine now holds, or the launcher body when no file stands.
   */
  const recorded = await (async function pushedScript(): Promise<string> {
    try {
      return await readFile(
        standInGuestFile(guestPath,),
        'utf8',
      );
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return script;
    }
  })();
  await appendFile(
    join(
      state,
      alias,
      'windows-run-commit-steps.jsonl',
    ),
    `${JSON.stringify({
      kind,
      script: recorded,
    },)}\n`,
  );
  return recorded;
}

/**
 Progress lines one stand-in Windows exec returns for a finished guest script.

 @param status - exit status of the script

 @param stderr - error text, when any

 @returns progress stdout
 */
function windowsExecProgressOf({
  status,
  stderr = '',
}: {
  readonly status: number;
  readonly stderr?: string;
},): string {
  /**
   Lines of progress text.
   */
  const lines = ['S 4242',];
  if (stderr !== '')
    lines.push(`E ${Buffer.from(stderr,)
      .toString('base64',)}`,);
  lines.push(`X ${String(status,)}`,);
  return `${lines.join('\n')}\n`;
}

/**
 Emulates one guest script wrapped by the host's credentials-file wrapper.

 @param inner - guest script text

 @param world - alias world flags

 @returns exit status and both streams
 */
async function runWindowsGuestInner({
  inner,
  world,
}: {
  readonly inner: string;
  readonly world: AliasWorld;
},): Promise<{
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
}> {
  /**
   Alias this call reaches.
   */
  const alias = process.env
    .MVM_FAKE_HOST_ALIAS
    ?? '';
  if (inner.includes('# mvm-windows-tools-install')) {
    /**
     Host path of the pushed install script.
     */
    const hostScriptPath = quotedAfter({
      marker: '$mvmPath = ',
      script: inner,
    },);
    /**
     Host world this call belongs to.
     */
    const toolsWorld = await readWorld({
      alias,
      root: state,
    },);
    if (toolsWorld.toolsInstallDelayMs !== undefined) {
      /**
       Host progress file path the new install host script names.
       */
      const progressMarker = "$mvmProgress = '";
      /**
       Where the progress marker starts in the inner script.
       */
      const progressStart = inner.indexOf(progressMarker,);
      /**
       Where the quoted progress path ends, or -1 when absent.
       */
      const progressPathStart = Math.max(
        0,
        progressStart,
      ) + progressMarker.length;
      /**
       Where the quoted progress path ends, or -1 when absent.
       */
      const progressEnd = inner.indexOf(
        "'",
        progressPathStart,
      );
      if (progressEnd > progressPathStart) {
        /**
         Progress file path the stand-in appends lines to.
         */
        const progressPath = inner.slice(
          progressPathStart,
          progressEnd,
        );
        await writeFile(
          progressPath,
          'MVM_LOG mvm dev tools: step done node 1.2s\n',
        );
      }
      await delay(toolsWorld.toolsInstallDelayMs,);
    }
    /**
     Pushed recipe script text.
     */
    const recipeScript = await readFile(
      hostScriptPath,
      'utf8',
    );
    /**
     Digest the recipe script names.
     */
    const digestMarker = "$Digest = '";
    /**
     Where the digest marker starts in the recipe script.
     */
    const digestStart = recipeScript.indexOf(digestMarker,);
    /**
     Where the digest ends after the marker, or -1 when absent.
     */
    const digestValueStart = Math.max(
      0,
      digestStart,
    ) + digestMarker.length;
    /**
     Where the quoted digest ends, or -1 when absent.
     */
    const digestEnd = recipeScript.indexOf(
      "'",
      digestValueStart,
    );
    /**
     Digest text the marker names, empty when absent.
     */
    const digest = (digestEnd > digestValueStart)
      ? recipeScript.slice(
        digestValueStart,
        digestEnd,
      )
      : '';
    await mkdir(
      join(
        state,
        alias,
      ),
      { recursive: true, },
    );
    await writeFile(
      join(
        state,
        alias,
        'tools-pushed-recipe.ps1',
      ),
      recipeScript,
    );
    if (toolsWorld.toolsBakeFailAt === 'native-stderr') {
      if (recipeScript.includes('function Invoke-MvmNative {',))
        return {
          status: 0,
          stderr: '',
          stdout: 'mvm dev tools: step start rust\ninfo: profile set to minimal\nmvm dev tools: step done rust 1.0s\nMVM_BAKE_INSTALL_EXIT 0\n',
        };
      return {
        status: 0,
        stderr: '',
        stdout: 'info: profile set to minimal\n',
      };
    }
    if (toolsWorld.toolsBakeFailAt === 'native-exit-3') {
      if (recipeScript.includes('function Invoke-MvmNative {',))
        return {
          status: 0,
          stderr: '',
          stdout: 'mvm dev tools: step start rust\nmvm dev tools: step rust failed with exit code 3\nmvm dev tools: failed: step rust failed with exit code 3\nMVM_BAKE_INSTALL_EXIT 3\n',
        };
      return {
        status: 0,
        stderr: '',
        stdout: 'mvm dev tools: rustup-init failed\nMVM_BAKE_INSTALL_EXIT 1\n',
      };
    }
    if ((toolsWorld.toolsInstallFail === true) || (toolsWorld.toolsBakeFailAt === 'install')) {
      return {
        status: 0,
        stderr: '',
        stdout: 'mvm dev tools: download failed (56) from https://example.invalid/node.zip\nMVM_BAKE_INSTALL_EXIT 1\n',
      };
    }
    /**
     Marker entries the farm script writes into its manifest, as the stand-in's
     guest manifest.
     */
    const markerEntries: string[] = [];
    for (const line of recipeScript.split('\n',)) {
      if (!line.startsWith("  '"))
        continue;
      /**
       End of the quoted marker entry, before an optional comma.
       */
      const entryEnd = line.endsWith("',") ? line.length - 2 : (line.endsWith("'") ? line.length - 1 : -1);
      if (entryEnd <= 3)
        continue;
      /**
       Marker entry text between the quotes.
       */
      const entry = line.slice(
        3,
        entryEnd,
      );
      if (entry.includes('=',))
        markerEntries.push(entry,);
    }
    /**
     Guest manifest file the stand-in writes.
     */
    const manifestPath = standInGuestFile(WINDOWS_DEV_TOOLS_MANIFEST_PATH,);
    await mkdir(
      manifestPath.slice(
        0,
        Math.max(
          manifestPath.lastIndexOf('/'),
          manifestPath.lastIndexOf('\\'),
        ),
      ),
      { recursive: true, },
    );
    await writeFile(
      manifestPath,
      `${markerEntries.join('\n',)}\n`,
    );
    /**
     Guest copy of the install script the recipe removes at its end.
     */
    const guestScriptPath = standInGuestFile(WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,);
    await rm(
      guestScriptPath,
      { force: true, },
    );
    return {
      status: 0,
      stderr: '',
      stdout: `mvm dev tools: installed digest ${digest}\nMVM_BAKE_INSTALL_EXIT 0\n`,
    };
  }
  if (inner.includes('# mvm-windows-machine-direct')) {
    /**
     Machine identifier the script looks up.
     */
    const machineId = quotedAfter({
      marker: '$mvmId = ',
      script: inner,
    },);
    /**
     Machine record the host knows.
     */
    const vm = (await readHyperVVms(alias,)).find(function sameId(entry,) {
      return entry.id === machineId;
    },);
    if (vm === undefined)
      return {
        status: 3,
        stderr: '',
        stdout: 'VM_GONE\n',
      };
    if (world.windowsNeverAnswers === true) {
      /**
       Picture path the script would save at the end of its wait.
       */
      const picturePath = quotedAfter({
        marker: '$mvmPicture = ',
        script: inner,
      },);
      /**
       Lines answered.
       */
      let lines = '';
      if (picturePath !== '') {
        await mkdir(
          picturePath.slice(
            0,
            Math.max(
              picturePath.lastIndexOf('/',),
              picturePath.lastIndexOf('\\',),
            ),
          ),
          { recursive: true, },
        );
        await writeFile(
          picturePath,
          'stand-in machine thumbnail bytes\n',
        );
        lines += `PICTURE ${picturePath}\n`;
      }
      return {
        status: 0,
        stderr: '',
        stdout: `${lines}DIRECT_WAITING 0\n`,
      };
    }
    if (vm.state !== 'Running')
      return {
        status: 0,
        stderr: '',
        stdout: 'DIRECT_WAITING 0\n',
      };
    return {
      status: 0,
      stderr: '',
      stdout: `DIRECT_READY ${vm.computerName
        .toUpperCase()}\n`,
    };
  }
  if (inner.includes('# mvm-windows-machine-rename')) {
    /**
     Machine identifier the script renames.
     */
    const machineId = quotedAfter({
      marker: '$mvmId = ',
      script: inner,
    },);
    /**
     New computer name.
     */
    const newName = quotedAfter({
      marker: '-ArgumentList ',
      script: inner,
    },);
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    await writeHyperVVms({
      alias,
      vms: vms.map(function renamed(vm,) {
        return (vm.id === machineId)
          ? {
            ...vm,
            computerName: newName,
          }
          : vm;
      },),
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'RENAME_REQUESTED\n',
    };
  }
  if (inner.includes('# mvm-windows-exec')) {
    /**
     Machine identifier the script reaches.
     */
    const machineId = quotedAfter({
      marker: '$mvmId = ',
      script: inner,
    },);
    /**
     Machine record, when it stands.
     */
    const vm = (await readHyperVVms(alias,)).find(function sameId(entry,) {
      return entry.id === machineId;
    },);
    if (vm === undefined)
      return {
        status: 1,
        stderr: `machine ${machineId} not found\n`,
        stdout: '',
      };
    if ((world.windowsExecSessionFailures ?? 0) > 0) {
      /**
       File counting sessions this stand-in failed before opening.
       */
      const failureFile = join(
        state,
        alias,
        'exec-session-failures.txt',
      );
      /**
       Failures counted so far.
       */
      const counted = Number(await (async function countFailures(): Promise<string> {
        try {
          return (await readFile(
            failureFile,
            'utf8',
          )).trim() || '0';
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
          return '0';
        }
      })());
      if (counted < (world.windowsExecSessionFailures ?? 0)) {
        await writeFile(
          failureFile,
          String(counted + 1,),
        );
        return {
          status: 1,
          stderr: 'New-PSSession : The Hyper-V socket target process has ended\n',
          stdout: '',
        };
      }
    }
    /**
     Encoded body script.
     */
    const encodedBody = quotedAfter({
      marker: '$mvmBody = ',
      script: inner,
    },);
    /**
     Decoded PowerShell body.
     */
    const body = Buffer.from(
      encodedBody,
      'base64',
    )
      .toString('utf16le',);
    if (body.includes(WINDOWS_RUN_COMMIT_SETUP_PATH)) {
      await recordWindowsRunCommitStep({
        kind: 'setup',
        script: body,
      },);
      if (world.windowsRunCommitSetupFails === true) {
        return {
          status: 0,
          stderr: '',
          stdout: windowsExecProgressOf({
            status: 125,
            stderr: 'mvm run-commit: setup failed: stand-in setup refusal\n',
          },),
        };
      }
      return {
        status: 0,
        stderr: '',
        stdout: windowsExecProgressOf({ status: 0, },),
      };
    }
    /**
     Body the stand-in emulates: the pushed command script for the command phase.
     */
    const emulationBody = body.includes(WINDOWS_RUN_COMMIT_COMMAND_PATH)
      ? await recordWindowsRunCommitStep({
        kind: 'command',
        script: body,
      },)
      : body;
    await appendFile(
      join(
        state,
        alias,
        'exec-runs.jsonl',
      ),
      `${JSON.stringify({ at: Date.now(), },)}\n`,
    );
    /**
     Emulated result of the body.
     */
    const emulated = emulateWindowsCommandBody(emulationBody,);
    /**
     Whether the world overrides the command output.
     */
    const overridden = (world.execStatus !== undefined) || (world.execStdout !== undefined)
      || (world.execStderr !== undefined);
    /**
     Status reported.
     */
    const status = overridden ? (world.execStatus ?? 0) : emulated.status;
    /**
     Standard output reported, or the native argument texts the world asks to
     read back.
     */
    const stdout = (world.execEchoArgs === true)
      ? JSON.stringify(quotedListAfter({
        marker: '$mvmNativeArguments = @(',
        script: body,
      },),)
      : (overridden ? (world.execStdout ?? '') : emulated.stdout);
    /**
     Standard error reported, with the startup progress banner when the body
     does not silence progress before its first statement.
     */
    const stderr = (overridden ? (world.execStderr ?? '') : emulated.stderr)
      + (body.startsWith('$ProgressPreference = \'SilentlyContinue\'\n',) ? '' : WINDOWS_GUEST_PROGRESS_TEXT);
    /**
     Progress lines printed, flushed one by one.
     */
    const lines: string[] = [];
    if (world.windowsExecHang === true) {
      // The command started and never ended: the caller's interrupt or its
      // start bound is what ends this stand-in's wait.
      await delay(SILENT_HOLD_MS,);
      return {
        status: 0,
        stderr: '',
        stdout: '',
      };
    }
    if (world.windowsExecSilentMs !== undefined) {
      // Nothing arrives for a while before the command starts, as a Hyper-V
      // socket that is slow to open would do.
      await delay(world.windowsExecSilentMs,);
    }
    lines.push(`S ${String(4_242,)}`,);
    for (const chunk of world.windowsExecChunks ?? []) {
      if ((chunk.delayMs ?? 0) > 0) {
        // oxlint-disable-next-line no-await-in-loop -- each chunk arrives after its own pause
        await delay(chunk.delayMs ?? 0,);
      }
      /**
       Chunk bytes.
       */
      const bytes = (chunk.textBase64 === undefined)
        ? Buffer.from(
          chunk.text ?? '',
          'utf8',
        )
        : Buffer.from(
          chunk.textBase64,
          'base64',
        );
      lines.push(`${chunk.stream} ${bytes.toString('base64',)}`,);
    }
    if (world.windowsExecChunks === undefined) {
      if (stdout !== '')
        lines.push(`O ${Buffer.from(stdout,)
          .toString('base64',)}`,);
      if (stderr !== '')
        lines.push(`E ${Buffer.from(stderr,)
          .toString('base64',)}`,);
    }
    lines.push(`X ${String(status,)}`,);
    return {
      status: 0,
      stderr: '',
      stdout: `${lines.join('\n',)}\n`,
    };
  }
  if (inner.includes('# mvm-windows-stop')) {
    /**
     Guest process identifier the stop names.
     */
    const pid = numberAfter({
      marker: '-ArgumentList ',
      text: inner,
    },);
    await appendFile(
      join(
        state,
        alias,
        'stopped-pids.jsonl',
      ),
      `${JSON.stringify({ pid, },)}\n`,
    );
    return {
      status: 0,
      stderr: '',
      stdout: 'STOPPED\n',
    };
  }
  if (inner.includes('# mvm-windows-push')) {
    /**
     Guest path the script writes.
     */
    const guestPath = quotedAfter({
      marker: '$mvmPath = ',
      script: inner,
    },);
    /**
     Host file the script copies from.
     */
    const hostPath = quotedAfter({
      marker: '$mvmHost = ',
      script: inner,
    },);
    /**
     Bytes uploaded to the host.
     */
    const bytes = await readFile(hostPath,);
    /**
     Stand-in guest file path.
     */
    const path = standInGuestFile(guestPath,);
    await mkdir(
      path.slice(
        0,
        path.lastIndexOf('/',),
      ),
      { recursive: true, },
    );
    await writeFile(
      path,
      bytes,
    );
    /**
     SHA-256 hash the guest reports.
     */
    const hash = world.windowsCorruptTransfer === true
      ? 'F'.repeat(64,)
      : createHash('sha256',)
        .update(bytes,)
        .digest('hex',)
        .toUpperCase();
    return {
      status: 0,
      stderr: '',
      stdout: `GUEST_SHA256 ${hash}\nGUEST_SIZE ${String(bytes.length,)}\n`,
    };
  }
  if (inner.includes('# mvm-windows-pull')) {
    if ((world.windowsPullSessionFailures ?? 0) > 0) {
      /**
       File counting pull sessions this stand-in failed before opening.
       */
      const failureFile = join(
        state,
        alias,
        'pull-session-failures.txt',
      );
      /**
       Failures counted so far.
       */
      let counted = 0;
      try {
        counted = Number(
          (await readFile(
            failureFile,
            'utf8',
          )).trim(),
        );
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
      }
      if (counted < (world.windowsPullSessionFailures ?? 0)) {
        await writeFile(
          failureFile,
          String(counted + 1,),
        );
        return {
          status: 1,
          stderr: 'New-PSSession : The Hyper-V socket target process has ended\n',
          stdout: '',
        };
      }
    }
    /**
     Guest path the script reads.
     */
    const guestPath = quotedAfter({
      marker: '$mvmPath = ',
      script: inner,
    },);
    /**
     Stand-in guest file path.
     */
    const path = standInGuestFile(guestPath,);
    try {
      /**
       Guest file bytes.
       */
      const bytes = await readFile(path,);
      /**
       Bytes printed in DATA lines, altered when the world asks for a corrupt pull.
       */
      const sent = world.windowsCorruptTransfer === true
        ? Buffer.concat([
          bytes,
          Buffer.from([0,],),
        ],)
        : bytes;
      /**
       SHA-256 hash of the guest file.
       */
      const hash = createHash('sha256',)
        .update(bytes,)
        .digest('hex',)
        .toUpperCase();
      return {
        status: 0,
        stderr: '',
        stdout: `GUEST_SHA256 ${hash}\nGUEST_SIZE ${String(bytes.length,)}\nDATA ${sent.toString('base64',)}\n`,
      };
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return {
        status: 2,
        stderr: '',
        stdout: 'GUEST_MISSING\n',
      };
    }
  }
  return {
    status: 1,
    stderr: 'stand-in does not know this Windows guest script\n',
    stdout: '',
  };
}

//endregion Windows machines under Hyper-V

/**
 Unique sentinel the stand-in answers when the world asks it to stream no
 chunks and the ordinary PowerShell emulation runs instead.
 */
const NO_STREAMED_STATUS: unique symbol = Symbol('the world asked for no streamed chunks',);

/**
 Streams one Windows exec stand-in's scripted chunks as progress lines while
 the world asks for them, ending the ssh process at its own pace so a control
 sees output before the command finishes and can interrupt it.

 @param script - PowerShell script text the host received

 @returns exit status, or {@link NO_STREAMED_STATUS} when the world asks for no streamed chunks
 */
async function streamStandInWindowsExec({ script, }: { readonly script: string; },): Promise<number | typeof NO_STREAMED_STATUS> {
  if (!script.includes('# mvm-windows-guest-host'))
    return NO_STREAMED_STATUS;
  /**
   Alias this call reaches.
   */
  const alias = process.env
    .MVM_FAKE_HOST_ALIAS
    ?? '';
  /**
   World this call runs in.
   */
  const world = await readWorld({
    alias,
    root: state,
  },);
  if (world.windowsExecChunks === undefined)
    return NO_STREAMED_STATUS;
  /**
   Encoded inner guest script.
   */
  const encodedInner = quotedAfter({
    marker: '$mvmInner = ',
    script,
  },);
  /**
   Decoded inner guest script.
   */
  const inner = Buffer.from(
    encodedInner,
    'base64',
  )
    .toString('utf16le',);
  if (!inner.includes('# mvm-windows-exec'))
    return NO_STREAMED_STATUS;
  await appendFile(
    join(
      state,
      alias,
      'exec-runs.jsonl',
    ),
    `${JSON.stringify({ at: Date.now(), },)}\n`,
  );
  /**
   Encoded command body.
   */
  const encodedBody = quotedAfter({
    marker: '$mvmBody = ',
    script: inner,
  },);
  /**
   Decoded command body.
   */
  const body = Buffer.from(
    encodedBody,
    'base64',
  )
    .toString('utf16le',);
  if (body.includes(WINDOWS_RUN_COMMIT_SETUP_PATH)) {
    await recordWindowsRunCommitStep({
      kind: 'setup',
      script: body,
    },);
    if (world.windowsRunCommitSetupFails === true) {
      process.stdout
        .write('S 4242\n',);
      process.stdout
        .write(`E ${Buffer.from('mvm run-commit: setup failed: stand-in setup refusal\n',)
          .toString('base64',)}\n`,);
      process.stdout
        .write('X 125\n',);
      return 0;
    }
    process.stdout
      .write('S 4242\nX 0\n',);
    return 0;
  }
  /**
   Body the stand-in emulates: the pushed command script for the command phase.
   */
  const emulationBody = body.includes(WINDOWS_RUN_COMMIT_COMMAND_PATH)
    ? await recordWindowsRunCommitStep({
      kind: 'command',
      script: body,
    },)
    : body;
  /**
   Emulated result of the body.
   */
  const emulated = emulateWindowsCommandBody(emulationBody,);
  /**
   Status the command reports.
   */
  const status = world.execStatus ?? emulated.status;
  if ((world.windowsExecSilentMs ?? 0) > 0)
    await delay(world.windowsExecSilentMs ?? 0,);
  process.stdout
    .write(`S 4242\n`,);
  for (const chunk of world.windowsExecChunks ?? []) {
    if ((chunk.delayMs ?? 0) > 0) {
      // oxlint-disable-next-line no-await-in-loop -- each chunk arrives after its own pause
      await delay(chunk.delayMs ?? 0,);
    }
    /**
     Chunk bytes.
     */
    const bytes = (chunk.textBase64 === undefined)
      ? Buffer.from(
        chunk.text ?? '',
        'utf8',
      )
      : Buffer.from(
        chunk.textBase64,
        'base64',
      );
    process.stdout
      .write(`${chunk.stream} ${bytes.toString('base64',)}\n`,);
  }
  if (world.windowsExecFailAfterChunks === true) {
    process.stderr
      .write('the Hyper-V socket target process has ended\n',);
    return 1;
  }
  process.stdout
    .write(`X ${String(status,)}\n`,);
  return 0;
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
  script: hostScript,
}: {
  readonly home: string;
  readonly script: string;
},): Promise<{
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
}> {
  /**
   Script text with every host path below the folder the test gave the stand-in.
   */
  const script = mapHostPathsInScript({
    home,
    script: hostScript,
  },);
  if ((state !== '') && isAbsolute(state,)) {
    /**
     Folder this stand-in runs from, so a relative path reaches no checkout.
     */
    const workingFolder = join(
      home,
      'working-folder',
    );
    await mkdir(
      workingFolder,
      { recursive: true, },
    );
    process.chdir(workingFolder,);
  }
  if (script.includes('# mvm-stand-in-exit ',)) {
    return {
      status: numberAfter({
        marker: '# mvm-stand-in-exit ',
        text: script,
      },),
      stderr: '',
      stdout: '',
    };
  }
  // A sandbox request names itself, and it registers a scheduled task as a machine's deadline does:
  //  it is asked for before any look at what a script does.
  if (script.includes('# mvm-sandbox-request ',)) {
    return await runSandboxRequest({ script, });
  }
  if (script.includes('# mvm-sandbox-stop-task',)) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Identity file the task wrote.
     */
    const identityPath = quotedAfter({
      marker: '$mvmTaskFile = ',
      script,
    },);
    /**
     Attempt folder holding the identity file.
     */
    const folder = identityPath.slice(
      0,
      Math.max(
        identityPath.lastIndexOf('/',),
        identityPath.lastIndexOf('\\',),
      ),
    );
    /**
     World of this alias.
     */
    const world = await readWorld({
      alias,
      root: state,
    },);
    /**
     Process number the task wrote, defaulting to the stand-in process.
     */
    const taskPid = world.taskPid ?? process.pid;
    /**
     Start time the task wrote, defaulting to the stand-in start time.
     */
    const taskStartTime = world.taskStartTime ?? STANDIN_TASK_START_TIME;
    /**
     Process number read from the identity file, zero when absent.
     */
    let identityPid = 0;
    /**
     Start time read from the identity file, empty when absent.
     */
    let identityStartTime = '';
    try {
      /**
       Parsed identity file value.
       */
      const parsed: unknown = JSON.parse(await readFile(
        identityPath,
        'utf8',
      ),);
      if (isJsonValue(parsed,)) {
        identityPid = ((typeof parsed.pid) === 'number') ? parsed.pid : 0;
        identityStartTime = textOf(parsed.startTime,);
      }
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    /**
     Whether the task's own process died before this stop ran.
     */
    const taskParentDied = (world.taskProcessDied === true)
      && ((world.taskProcessDiedPid === undefined) || (world.taskProcessDiedPid === identityPid));
    /**
     Start time of a live process holding the task's number, empty when none.
     */
    const currentStartTime = taskParentDied ? '' : (world.runningTaskStartTime ?? identityStartTime);
    /**
     Whether the process holding the task's number is the task's own process.
     */
    const taskProcessMatches = (identityPid > 0)
      && (identityStartTime !== '')
      && (!taskParentDied)
      && (currentStartTime === identityStartTime);
    /**
     Whether the stop script also looks for children of a process that is gone.
     */
    const handlesOrphans = script.includes('Win32_Process',) && script.includes('ParentProcessId',);
    /**
     Children the old task started after it began and before a reused number's process.
     */
    const oldChildren = (world.taskChildren ?? []).filter(function oldTaskChild(child,) {
      if ((identityPid <= 0)
        || (identityStartTime === '')
        || (child.parentPid !== identityPid))
        return false;
      if (Date.parse(child.startTime,) <= Date.parse(identityStartTime,))
        return false;
      if ((!taskParentDied) && (currentStartTime !== identityStartTime)
        && (Date.parse(child.startTime,) >= Date.parse(currentStartTime,)))
        return false;
      return true;
    },);
    /**
     Process numbers this stop ends.
     */
    let killed: number[] = [];
    if (world.stopTaskFails === true) {
      await recordSandboxEvent({
        alias,
        event: {
          event: 'task-stop',
          failed: true,
          kept: [
            {
              name: 'winapp.exe',
              pid: 5_000,
            },
          ],
          killed: [],
          pid: (identityPid > 0) ? identityPid : taskPid,
          script,
          startTime: (identityStartTime !== '') ? identityStartTime : taskStartTime,
        },
      },);
      return {
        status: 1,
        stderr: 'the task could not be stopped\n',
        stdout: '',
      };
    }
    if (taskProcessMatches) {
      killed = [
        identityPid,
        identityPid + 1,
        identityPid + 2,
      ];
    } else if (handlesOrphans) {
      /**
       Process numbers killed, each matching old child with its descendants.
       */
      const killNumbers = oldChildren.map(function childNumber(child,) {
        return child.pid;
      },);
      for (const parentNumber of killNumbers) {
        for (const child of world.taskChildren ?? []) {
          if ((child.parentPid === parentNumber)
            && (!killNumbers.includes(child.pid,)))
            killNumbers.push(child.pid,);
        }
      }
      killed = killNumbers;
    }
    /**
     Whether an old child of the task still runs and holds its files.
     */
    const oldChildRemains = (!taskProcessMatches)
      && oldChildren.some(function childSurvives(child,) {
        return !killed.includes(child.pid,);
      },);
    if ((world.refuseTaskFileRemoval !== true) && (!oldChildRemains)) {
      try {
        await unlink(join(
          folder,
          'task-alive',
        ),);
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
      }
    }
    await recordSandboxEvent({
      alias,
      event: {
        event: 'task-stop',
        kept: [
          {
            name: 'winapp.exe',
            pid: 5_000,
          },
        ],
        killed,
        pid: (identityPid > 0) ? identityPid : taskPid,
        script,
        startTime: (identityStartTime !== '') ? identityStartTime : taskStartTime,
      },
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'TASK_STOPPED\n',
    };
  }
  if (script.includes('# mvm-windows-guest-host')) {
    /**
     Credentials file path the outer script reads on the host.
     */
    const credentialsPath = quotedAfter({
      marker: '$mvmCredentials = Get-Content -LiteralPath ',
      script,
    },);
    /**
     Encoded inner guest script.
     */
    const encodedInner = quotedAfter({
      marker: '$mvmInner = ',
      script,
    },);
    try {
      /**
       Parsed credentials file.
       */
      const credentials: unknown = JSON.parse(await readFile(
        credentialsPath,
        'utf8',
      ),);
      if ((!isJsonValue(credentials,)) || ((typeof credentials.password) !== 'string')
        || (credentials.password === '')) {
        return {
          status: 1,
          stderr: 'the Windows base credentials file holds no password\n',
          stdout: '',
        };
      }
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return {
        status: 1,
        stderr: `cannot read the Windows base credentials file ${credentialsPath}\n`,
        stdout: '',
      };
    }
    /**
     Decoded inner guest script.
     */
    const inner = Buffer.from(
      encodedInner,
      'base64',
    )
      .toString('utf16le',);
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if (script.includes('$mvmScriptBytes = ',)) {
      /**
       Host path the outer script writes the pushed install script to.
       */
      const pushedPath = quotedAfter({
        marker: '$mvmScriptPath = ',
        script,
      },);
      /**
       Pushed install script bytes, base64 text.
       */
      const pushedBytes = quotedAfter({
        marker: '$mvmScriptBytes = ',
        script,
      },);
      await mkdir(
        pushedPath.slice(
          0,
          Math.max(
            pushedPath.lastIndexOf('/'),
            pushedPath.lastIndexOf('\\'),
          ),
        ),
        { recursive: true, },
      );
      await writeFile(
        pushedPath,
        Buffer.from(
          pushedBytes,
          'base64',
        ),
      );
    }
    /**
     What the guest script answered.
     */
    const guestAnswer = await runWindowsGuestInner({
      inner,
      world,
    },);
    return {
      ...guestAnswer,
      stderr: (script.startsWith('$ProgressPreference = \'SilentlyContinue\'\n',) ? '' : WINDOWS_GUEST_PROGRESS_TEXT)
        + guestAnswer.stderr,
    };
  }
  if (script.includes('# mvm-hyper-v-bake-result')) {
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if (world.bakeFailLines !== undefined) {
      /**
       Lines the failed recipe log reports.
       */
      const lines = world.bakeFailLines
        .map(function logLine(line,) {
          return `MVM_BAKE_LOG ${line}`;
        },)
        .join('\n',);
      return {
        status: 0,
        stderr: '',
        stdout: `MVM_BAKE_RESULT FAILED\n${lines}\n`,
      };
    }
    return {
      status: 0,
      stderr: '',
      stdout: 'MVM_BAKE_RESULT OK\n',
    };
  }
  if (script.includes('# mvm-hyper-v-bake-watch')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Machine identifier the script watches.
     */
    const machineId = quotedAfter({
      marker: '$mvmVm = Get-VM -Id ',
      script,
    },);
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    await writeHyperVVms({
      alias,
      vms: vms.map(function finished(entry,) {
        return (entry.id === machineId)
          ? {
            ...entry,
            state: 'Off',
          }
          : entry;
      },),
    },);
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias,
      root: state,
    },);
    if (world.bakeFailLines !== undefined) {
      /**
       Lines the failed recipe log reports.
       */
      const lines = world.bakeFailLines
        .map(function logLine(line,) {
          return `LOG ${line}`;
        },)
        .join('\n',);
      return {
        status: 0,
        stderr: '',
        stdout: `${lines}\nRESULT FAILED\n`,
      };
    }
    return {
      status: 0,
      stderr: '',
      stdout: 'RESULT OK\n',
    };
  }
  if (script.includes('# mvm-hyper-v-bake-create')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Temporary bake folder.
     */
    const folder = quotedAfter({
      marker: 'New-Item -ItemType Directory -Force -Path ',
      script,
    },);
    /**
     Existing base disk copied.
     */
    const sourceBase = quotedAfter({
      marker: 'Copy-Item -LiteralPath ',
      script,
    },);
    /**
     New base disk destination.
     */
    const basePath = quotedAfter({
      marker: ' -Destination ',
      script,
    },);
    /**
     Machine name Hyper-V shows.
     */
    const name = quotedAfter({
      marker: 'New-VM -Name ',
      script,
    },);
    await mkdir(
      folder,
      { recursive: true, },
    );
    if (!await pathStands(sourceBase,))
      return {
        status: 1,
        stderr: `Copy-Item: the base disk ${sourceBase} does not stand\n`,
        stdout: '',
      };
    await copyFile(
      sourceBase,
      basePath,
    );
    await chmod(
      basePath,
      0o644,
    );
    await writeFile(
      join(
        folder,
        'maker.json',
      ),
      JSON.stringify({
        pid: process.pid,
        startTime: '2026-12-26T00:00:00.0000000Z',
      },),
    );
    /**
     Hyper-V identifier chosen for the temporary bake machine.
     */
    const id = randomUUID();
    /**
     Hardware address the stand-in gives the machine.
     */
    const mac = `00155D${id.replaceAll(
      '-',
      '',
    )
      .slice(
        0,
        6,
      )}`.toUpperCase();
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    vms.push({
      computerName: name,
      diskPath: basePath,
      folder,
      id,
      mac,
      memoryGiB: 4,
      name,
      networkAdapter: true,
      parentPath: '',
      state: 'Off',
      vcpus: 4,
    },);
    await writeHyperVVms({
      alias,
      vms,
    },);
    return {
      status: 0,
      stderr: '',
      stdout: `MACHINE_ID ${id}\n`,
    };
  }
  if (script.includes('# mvm-hyper-v-bake-state')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Machine identifier the script asks about.
     */
    const machineId = quotedAfter({
      marker: '$mvmVm = Get-VM -Id ',
      script,
    },);
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    /**
     Matching machine.
     */
    const vm = vms.find(function sameId(entry,) {
      return entry.id === machineId;
    },);
    if (vm === undefined)
      return {
        status: 0,
        stderr: '',
        stdout: 'GONE\n',
      };
    await writeHyperVVms({
      alias,
      vms: vms.map(function baked(entry,) {
        return (entry.id === machineId)
          ? {
            ...entry,
            state: 'Off',
          }
          : entry;
      },),
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'OFF\n',
    };
  }
  if (script.includes('# mvm-base-length')) {
    /**
     Base disk the script measures.
     */
    const file = quotedAfter({
      marker: '$mvmBaseFile = ',
      script,
    },);
    return {
      status: 0,
      stderr: '',
      stdout: `${String((await stat(file,)).size,)}\n`,
    };
  }
  if (script.includes('# mvm-hyper-v-create')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Attempt folder the script makes.
     */
    const folder = quotedAfter({
      marker: 'New-Item -ItemType Directory -Force -Path ',
      script,
    },);
    /**
     Child disk path.
     */
    const diskPath = quotedAfter({
      marker: 'New-VHD -Path ',
      script,
    },);
    /**
     Parent disk path.
     */
    const parentPath = quotedAfter({
      marker: '-ParentPath ',
      script,
    },);
    /**
     Machine name Hyper-V shows.
     */
    const name = quotedAfter({
      marker: 'New-VM -Name ',
      script,
    },);
    /**
     Memory the script names in gibibytes.
     */
    const memoryGiB = numberAfter({
      marker: '-MemoryStartupBytes ',
      text: script,
    },);
    /**
     Processor count the script names.
     */
    const vcpus = numberAfter({
      marker: '-Count ',
      text: script,
    },);
    await mkdir(
      folder,
      { recursive: true, },
    );
    if (!await pathStands(parentPath,))
      return {
        status: 1,
        stderr: `New-VHD: the parent disk ${parentPath} does not stand\n`,
        stdout: '',
      };
    await writeFile(
      diskPath,
      'stand-in differencing Linux child disk\n',
    );
    await writeFile(
      `${diskPath}.parent`,
      parentPath,
    );
    await writeFile(
      join(
        folder,
        'maker.json',
      ),
      JSON.stringify({
        pid: process.pid,
        startTime: '2026-12-26T00:00:00.0000000Z',
      },),
    );
    /**
     Hyper-V identifier chosen for the new machine.
     */
    const id = randomUUID();
    /**
     Hardware address the stand-in gives the machine.
     */
    const mac = `00155D${id.replaceAll(
      '-',
      '',
    )
      .slice(
        0,
        6,
      )}`.toUpperCase();
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    vms.push({
      computerName: name,
      diskPath,
      folder,
      id,
      mac,
      memoryGiB,
      name,
      networkAdapter: true,
      parentPath,
      state: 'Off',
      vcpus,
    },);
    await writeHyperVVms({
      alias,
      vms,
    },);
    await appendFile(
      join(
        state,
        alias,
        'hyper-v-create-log.jsonl',
      ),
      `${JSON.stringify({
        id,
        memoryGiB,
        name,
        vcpus,
      },)}\n`,
    );
    /**
     Alias world this call runs in.
     */
    const world = await readWorld({
      alias,
      root: state,
    },);
    await writeFile(
      join(
        state,
        `${alias}.json`,
      ),
      JSON.stringify({
        ...world,
        vms: {
          ...world.vms,
          [id]: { address: STANDIN_HYPER_V_GUEST_ADDRESS, },
        },
      },),
    );
    return {
      status: 0,
      stderr: '',
      stdout: `MACHINE_ID ${id}\n`,
    };
  }
  if (script.includes('# mvm-hyper-v-start')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Machine identifier the start script names.
     */
    const machineId = quotedAfter({
      marker: '$mvmVm = Get-VM -Id ',
      script,
    },);
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    /**
     Started machine record, when found.
     */
    const vm = vms.find(function sameId(entry,) {
      return entry.id === machineId;
    },);
    if (vm === undefined)
      return {
        status: 1,
        stderr: `Get-VM: machine ${machineId} not found\n`,
        stdout: '',
      };
    await writeHyperVVms({
      alias,
      vms: vms.map(function started(entry,) {
        return (entry.id === machineId)
          ? {
            ...entry,
            state: 'Running',
          }
          : entry;
      },),
    },);
    return {
      status: 0,
      stderr: '',
      stdout: `STARTED ${vm.mac}\n`,
    };
  }
  if (script.includes('# mvm-windows-machine-create')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Attempt folder the script makes.
     */
    const folder = quotedAfter({
      marker: '$mvmFolder = ',
      script,
    },);
    /**
     Child disk path.
     */
    const diskPath = quotedAfter({
      marker: 'New-VHD -Path ',
      script,
    },);
    /**
     Parent disk path.
     */
    const parentPath = quotedAfter({
      marker: '-ParentPath ',
      script,
    },);
    /**
     Machine name Hyper-V shows.
     */
    const name = quotedAfter({
      marker: 'New-VM -Name ',
      script,
    },);
    await mkdir(
      folder,
      { recursive: true, },
    );
    if (!await pathStands(parentPath,))
      return {
        status: 1,
        stderr: `New-VHD: the parent disk ${parentPath} does not stand\n`,
        stdout: '',
      };
    await writeFile(
      diskPath,
      'stand-in differencing Windows child disk\n',
    );
    await writeFile(
      `${diskPath}.parent`,
      parentPath,
    );
    await writeFile(
      join(
        folder,
        'maker.json',
      ),
      JSON.stringify({
        pid: process.pid,
        startTime: '2026-12-26T00:00:00.0000000Z',
      },),
    );
    /**
     Hyper-V identifier chosen for the new machine.
     */
    const id = randomUUID();
    /**
     Whether the script attached the Default Switch adapter.
     */
    const switchesToDefault = script.includes("-SwitchName 'Default Switch'",);
    /**
     Whether the script removed the default adapter.
     */
    const removesAdapter = script.includes('Remove-VMNetworkAdapter',);
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    vms.push({
      computerName: 'mvm-win-base',
      diskPath,
      folder,
      id,
      mac: `00155D${id.slice(
        0,
        6,
      )}`.toUpperCase(),
      name,
      networkAdapter: switchesToDefault && (!removesAdapter),
      parentPath,
      state: 'Off',
    },);
    await writeHyperVVms({
      alias,
      vms,
    },);
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias,
      root: state,
    },);
    if (world.cutOffOnStart === true)
      return {
        status: 0,
        stderr: '',
        stdout: 'CREATE_STALLED\n',
      };
    return {
      status: 0,
      stderr: '',
      stdout: `MACHINE_ID ${id}\n`,
    };
  }
  if (script.includes('# mvm-windows-machine-start')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Machine identifier the start script names.
     */
    const machineId = quotedAfter({
      marker: '$mvmVm = Get-VM -Id ',
      script,
    },);
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias,
      root: state,
    },);
    if (world.windowsStartFails !== undefined)
      return {
        status: 1,
        stderr: `${world.windowsStartFails}\n`,
        stdout: '',
      };
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    /**
     Started machine record, when found.
     */
    const vm = vms.find(function sameId(entry,) {
      return entry.id === machineId;
    },);
    if (vm === undefined)
      return {
        status: 1,
        stderr: `Get-VM: machine ${machineId} not found\n`,
        stdout: '',
      };
    await writeHyperVVms({
      alias,
      vms: vms.map(function started(entry,) {
        return (entry.id === machineId)
          ? {
            ...entry,
            state: 'Running',
          }
          : entry;
      },),
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'STARTED\n',
    };
  }
  if (script.includes('Register-ScheduledTask -TaskName ')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Task name the script registers.
     */
    const taskName = quotedAfter({
      marker: 'Register-ScheduledTask -TaskName ',
      script,
    },);
    await recordTask({
      taskName,
      tasksFile: join(
        state,
        alias,
        'tasks.json',
      ),
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'REGISTERED\n',
    };
  }
  if (script.includes('DisallowStartIfOnBatteries : ')) {
    return {
      status: 0,
      stderr: '',
      stdout: 'DisallowStartIfOnBatteries : False\nStopIfGoingOnBatteries : False\nStartWhenAvailable : True\n',
    };
  }
  if (script.includes('Write-Output ("STATE "')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    /**
     Identifier looked up for the current note.
     */
    let lookupId = '';
    /**
     Folder looked up for the current note.
     */
    let lookupFolder = '';
    /**
     Lines of state answered.
     */
    let stdout = '';
    for (const line of script.split('\n',)) {
      if (line.includes('$mvmVm = Get-VM -Id ')) {
        lookupId = quotedAfter({
          marker: '$mvmVm = Get-VM -Id ',
          script: line,
        },);
        lookupFolder = '';
      }
      else if (line.includes('$_.Path -eq ')) {
        lookupFolder = quotedAfter({
          marker: '$_.Path -eq ',
          script: line,
        },);
        lookupId = '';
      }
      else if (line.includes('Write-Output ("STATE "')) {
        /**
         Attempt identifier.
         */
        const attempt = (function attemptOf(): string {
          /**
           Marker before the quoted attempt identifier.
           */
          const marker = 'Write-Output ("STATE " + ';
          /**
           Position of that marker in the line.
           */
          const markerAt = line.indexOf(marker,);
          if (markerAt === (-1))
            return '';
          /**
           Opening quote of the attempt identifier.
           */
          const open = line.indexOf(
            "'",
            markerAt + marker.length,
          );
          if (open === (-1))
            return '';
          return readQuoted({
            open,
            text: line,
          },)
            .text;
        })();
        /**
         Matching machine.
         */
        const matches = findStateMachine({
          vms,
          lookupId,
          lookupFolder,
        },);
        /**
         Matching machine, when one stands.
         */
        const [vm,] = matches;
        stdout += (vm === undefined)
          ? `STATE ${attempt} ended\n`
          : `STATE ${attempt} ${vm.state}\n`;
      }
    }
    return {
      status: 0,
      stderr: '',
      stdout,
    };
  }
  if (script.includes('FOLDER_GONE') && script.includes('MAKER_GONE')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Folder the clean-up removes.
     */
    const folder = quotedAfter({
      marker: '$_.Path -eq ',
      script,
    },);
    /**
     Machine identifier the clean-up also matches, when any.
     */
    const machineId = quotedAfter({
      marker: '$_.Id.ToString() -eq ',
      script,
    },);
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    /**
     Machines removed.
     */
    const removed = vms.filter(function matched(entry,) {
      return (entry.folder === folder)
        || (entry.folder
          .startsWith(`${folder}\\`,))
        || ((machineId !== '') && (entry.id === machineId));
    },);
    if (!script.includes('Stop-VM',)) {
      if (removed.length > 0) {
        return {
          status: 0,
          stderr: '',
          stdout: `${removed.map(function machine(vm,) {
            return `MACHINE ${vm.id}\n`;
          },)
            .join('',)}FOLDER_LEFT\n`,
        };
      }
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
      /**
       Whether the folder still stands after the removal.
       */
      const left = await pathStands(folder,);
      return {
        status: 0,
        stderr: '',
        stdout: `MAKER_GONE\n${left ? 'FOLDER_LEFT' : 'FOLDER_GONE'}\n`,
      };
    }
    for (const vm of removed) {
      // oxlint-disable-next-line no-await-in-loop -- each removal rewrites one shared tasks file
      await removeTask({
        taskName: `mvm-deadline-${vm.id}`,
        tasksFile: join(
          state,
          alias,
          'tasks.json',
        ),
      },);
    }
    await writeHyperVVms({
      alias,
      vms: vms.filter(function kept(entry,) {
        return !removed.includes(entry,);
      },),
    },);
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
    /**
     Folder left after removal.
     */
    const left = await pathStands(folder,);
    return {
      status: 0,
      stderr: '',
      stdout: `MAKER_GONE\n${left ? 'FOLDER_LEFT' : 'FOLDER_GONE'}\n`,
    };
  }
  if (script.includes('$mvmSeen = @{}')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Machine identifier the destroy names, when any.
     */
    const machineId = quotedAfter({
      marker: 'Get-VM -Id ',
      script,
    },);
    /**
     Folder the destroy removes.
     */
    const folder = quotedAfter({
      marker: '$mvmFolder = ',
      script,
    },);
    /**
     Task name the destroy unregisters, when any.
     */
    const taskName = quotedAfter({
      marker: 'Unregister-ScheduledTask -TaskName ',
      script,
    },);
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    /**
     Machines matched by the destroy.
     */
    const matched = vms.filter(function matched(entry,) {
      return ((machineId !== '') && (entry.id === machineId))
        || (entry.folder === folder)
        || entry.folder
          .startsWith(`${folder}\\`,);
    },);
    await writeHyperVVms({
      alias,
      vms: vms.filter(function kept(entry,) {
        return !matched.includes(entry,);
      },),
    },);
    if (taskName !== '') {
      await removeTask({
        taskName,
        tasksFile: join(
          state,
          alias,
          'tasks.json',
        ),
      },);
    }
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
    /**
     What the host still holds.
     */
    const left: string[] = [];
    /**
     Machines still recorded after the destroy.
     */
    const remaining = await readHyperVVms(alias,);
    for (const entry of remaining) {
      /**
       Whether the destroy matched this remaining machine.
       */
      const wasMatched = matched.some(function same(one,) {
        return one.id === entry.id;
      },);
      if (wasMatched)
        left.push(`machine ${entry.id}`,);
    }
    if (await pathStands(folder,))
      left.push(`folder ${folder}`,);
    return {
      status: 0,
      stderr: '',
      stdout: left.length === 0 ? 'GONE\n' : `LEFT ${left.join('; ')}\n`,
    };
  }
  if (script.includes('$mvmTaskVm = Get-VM -Id ')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Machine identifier the deadline script ends.
     */
    const machineId = quotedAfter({
      marker: 'param([string]$MachineId = ',
      script,
    },);
    /**
     Folder the deadline script removes.
     */
    const folder = quotedAfter({
      marker: '$mvmFolder = ',
      script,
    },);
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(alias,);
    await writeHyperVVms({
      alias,
      vms: vms.filter(function kept(entry,) {
        return entry.id !== machineId;
      },),
    },);
    await removeTask({
      taskName: `mvm-deadline-${machineId}`,
      tasksFile: join(
        state,
        alias,
        'tasks.json',
      ),
    },);
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
    return {
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  if (script.includes('New-Item -ItemType Directory -Force -Path ')
    && script.trim()
      .startsWith('New-Item -ItemType Directory -Force -Path ',)
    && script.trim()
      .endsWith('| Out-Null',)) {
    /**
     Folder the script makes.
     */
    const folder = quotedAfter({
      marker: 'New-Item -ItemType Directory -Force -Path ',
      script,
    },);
    await mkdir(
      folder,
      { recursive: true, },
    );
    return {
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  if (script.includes('# mvm-hyper-v-screenshot')) {
    /**
     Alias this call reaches.
     */
    const alias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Machine identifier the script looks up.
     */
    const machineId = quotedAfter({
      marker: '$mvmId = ',
      script,
    },);
    /**
     PNG file path the script writes.
     */
    const pngPath = quotedAfter({
      marker: '$mvmPng = ',
      script,
    },);
    /**
     Machine record the stand-in host knows.
     */
    const vm = (await readHyperVVms(alias,)).find(function sameId(entry,) {
      return entry.id === machineId;
    },);
    if (vm === undefined) {
      return {
        status: 0,
        stderr: '',
        stdout: 'SCREEN_GONE\n',
      };
    }
    if (vm.state !== 'Running') {
      return {
        status: 0,
        stderr: '',
        stdout: `SCREEN_STATE ${vm.state}\n`,
      };
    }
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias,
      root: state,
    },);
    if (world.screenMode === 'no-picture') {
      return {
        status: 0,
        stderr: '',
        stdout: 'SCREEN_ERROR the thumbnail call returned no picture\n',
      };
    }
    /**
     Whole stand-in PNG bytes, or only its signature when the world asks for a
     truncated file; a black screen is a whole PNG with a zero body.
     */
    const png = (world.screenMode === 'truncated')
      ? STAND_IN_PNG_SIGNATURE
      : Buffer.concat([
        STAND_IN_PNG_SIGNATURE,
        (world.screenMode === 'black') ? Buffer.alloc(STAND_IN_PNG_BODY.length,) : STAND_IN_PNG_BODY,
        STAND_IN_PNG_IEND,
      ],);
    await mkdir(
      pngPath.slice(
        0,
        Math.max(
          pngPath.lastIndexOf('/',),
          pngPath.lastIndexOf('\\',),
        ),
      ),
      { recursive: true, },
    );
    await writeFile(
      pngPath,
      png,
    );
    return {
      status: 0,
      stderr: '',
      stdout: 'SCREEN_PNG\n',
    };
  }
  if (script.includes('# mvm-windows-iso',)) {
    /**
     Path the evaluation ISO is kept at.
     */
    const isoPath = quotedAfter({
      marker: '$mvmIso = ',
      script,
    },);
    /**
     Alias world this call runs in.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if ((world.windowsNativeStderr === 'iso') && (!script.includes('function Invoke-MvmNative {',)))
      return {
        status: 1,
        stderr: 'curl.exe: info: lookup failed\n',
        stdout: '',
      };
    if (await pathStands(isoPath,)) {
      return {
        status: 0,
        stderr: '',
        stdout: 'ISO_PRESENT\n',
      };
    }
    if (world.windowsIsoSource === undefined) {
      return {
        status: 1,
        stderr: 'downloading the evaluation ISO failed with curl status 22\n',
        stdout: '',
      };
    }
    await mkdir(
      isoPath.slice(
        0,
        Math.max(
          isoPath.lastIndexOf('/'),
          isoPath.lastIndexOf('\\'),
        ),
      ),
      { recursive: true, },
    );
    await copyFile(
      world.windowsIsoSource,
      isoPath,
    );
    return {
      status: 0,
      stderr: '',
      stdout: 'ISO_DOWNLOADED\n',
    };
  }
  if (script.includes('# mvm-windows-rights',)) {
    /**
     Alias world this call runs in.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if (world.buildFailAt === 'rights') {
      return {
        status: 1,
        stderr: 'the stand-in SSH session lacks the rights Mount-VHD and DISM need\n',
        stdout: '',
      };
    }
    if ((world.windowsNativeStderr === 'rights') && (!script.includes('function Invoke-MvmNative {',)))
      return {
        status: 1,
        stderr: 'dism.exe: info: image info written to standard error\n',
        stdout: '',
      };
    return {
      status: 0,
      stderr: '',
      stdout: 'RIGHTS_OK\n',
    };
  }
  if (script.includes('# mvm-windows-build',)) {
    /**
     Work folder the build script names.
     */
    const workFolder = quotedAfter({
      marker: '$mvmWork = ',
      script,
    },);
    /**
     Disk path the build script names.
     */
    const diskPath = quotedAfter({
      marker: '$mvmDisk = ',
      script,
    },);
    /**
     EFI and Windows access folders the build script names.
     */
    const efiFolder = quotedAfter({
      marker: '$mvmEfi = ',
      script,
    },);
    /**
     Windows access folder the build script names.
     */
    const windowsFolder = quotedAfter({
      marker: '$mvmWin = ',
      script,
    },);
    /**
     Evaluation ISO path the build script names.
     */
    const isoPath = quotedAfter({
      marker: '$mvmIso = ',
      script,
    },);
    await mkdir(
      efiFolder,
      { recursive: true, },
    );
    await mkdir(
      windowsFolder,
      { recursive: true, },
    );
    await writeFile(
      diskPath,
      'stand-in built Windows base disk\n'.repeat(64,),
    );
    /**
     Alias world this call runs in.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if ((world.buildFailAt !== undefined) && (world.buildFailAt !== 'rights')) {
      await writeFile(
        join(
          state,
          'windows-mounted.json',
        ),
        JSON.stringify({
          iso: isoPath,
          vhd: diskPath,
        },),
      );
      return {
        status: 1,
        stderr: `the stand-in Windows base build failed at ${world.buildFailAt}\n`,
        stdout: `MVM_FREE_GB 3000\nMVM_ABOUT: mount ISO read-only ${isoPath}\nMVM_STEP mount-iso 1\n`,
      };
    }
    return {
      status: 0,
      stderr: '',
      stdout: [
        'MVM_FREE_GB 3000.5',
        `MVM_ABOUT: mount ISO read-only ${isoPath}`,
        'MVM_STEP prepare 0.1',
        'MVM_STEP mount-iso 1.2',
        'MVM_STEP new-vhd 0.4',
        'MVM_STEP partitions 2.3',
        'MVM_STEP apply-image 185.4',
        'MVM_STEP bcdboot 1.1',
        'MVM_STEP answer-file 0.2',
        'BUILD_OK',
        '',
      ]
        .join('\n',),
    };
  }
  if (script.includes('# mvm-windows-clean',)) {
    for (const marker of [
      '$mvmDisk = ',
      '$mvmWork = ',
      '$mvmEfi = ',
      '$mvmWin = ',
      '$mvmMachine = ',
      '$mvmAnswer = ',
      '$mvmFinal = ',
      '$mvmRecord = ',
    ]) {
      /**
       Path the cleanup script names at this marker.
       */
      const path = quotedAfter({
        marker,
        script,
      },);
      if (path !== '') {
        // oxlint-disable-next-line no-await-in-loop -- each named path is removed before the next is read
        await rm(
          path,
          {
            force: true,
            recursive: true,
          },
        );
      }
    }
    await rm(
      join(
        state,
        'windows-mounted.json',
      ),
      { force: true, },
    );
    /**
     Machine folder the cleanup script names, whose machines it removes.
     */
    const machineFolder = quotedAfter({
      marker: '$mvmMachine = ',
      script,
    },);
    if (machineFolder !== '') {
      /**
       Alias this call reaches.
       */
      const cleanAlias = process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '';
      /**
       Machine records of this alias.
       */
      const cleanVms = await readHyperVVms(cleanAlias,);
      await writeHyperVVms({
        alias: cleanAlias,
        vms: cleanVms.filter(function kept(entry,) {
          /**
           Whether the entry is the machine folder itself.
           */
          const same = entry.folder === machineFolder;
          /**
           Folder of the entry, read once for its prefix checks.
           */
          const { folder, } = entry;
          /**
           Whether the entry stands below the machine folder.
           */
          const below = [
            `${machineFolder}/`,
            `${machineFolder}\\`,
          ].some(function prefixOf(prefix,) {
            return folder.startsWith(prefix,);
          },);
          return !(same || below);
        },),
      },);
    }
    return {
      status: 0,
      stderr: '',
      stdout: 'CLEAN_DONE\n',
    };
  }
  if (script.includes('# mvm-windows-tools-copy')) {
    /**
     Destination disk path the copy script names.
     */
    const diskPath = quotedAfter({
      marker: '$mvmDisk = ',
      script,
    },);
    /**
     Source plain base disk path the copy script names.
     */
    const plainPath = quotedAfter({
      marker: 'Copy-Item -LiteralPath ',
      script,
    },);
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if (world.toolsBakeFailAt === 'copy')
      return {
        status: 1,
        stderr: 'Copy-Item: the stand-in copy failed\n',
        stdout: '',
      };
    /**
     Parent folder of the destination disk, which Copy-Item needs to stand.
     */
    const diskParent = diskPath.slice(
      0,
      Math.max(
        diskPath.lastIndexOf('/'),
        diskPath.lastIndexOf('\\'),
      ),
    );
    if (script.includes('New-Item -ItemType Directory -Force -Path $mvmParent',))
      await mkdir(
        diskParent,
        { recursive: true, },
      );
    if (!await pathStands(diskParent,))
      return {
        status: 1,
        stderr: `Copy-Item: the folder ${diskParent} does not stand\n`,
        stdout: '',
      };
    await copyFile(
      plainPath,
      diskPath,
    );
    await chmod(
      diskPath,
      0o644,
    );
    return {
      status: 0,
      stderr: '',
      stdout: 'COPY_OK\n',
    };
  }
  if (script.includes('# mvm-windows-tools-machine')) {
    /**
     Alias this call reaches.
     */
    const toolsAlias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Folder the machine's files go in.
     */
    const folder = quotedAfter({
      marker: '$mvmFolder = ',
      script,
    },);
    /**
     Disk path of the machine.
     */
    const diskPath = quotedAfter({
      marker: '-VHDPath ',
      script,
    },);
    /**
     Machine name Hyper-V shows.
     */
    const name = quotedAfter({
      marker: 'New-VM -Name ',
      script,
    },);
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias: toolsAlias,
      root: state,
    },);
    if (world.toolsBakeFailAt === 'machine')
      return {
        status: 1,
        stderr: 'New-VM: the stand-in machine create failed\n',
        stdout: '',
      };
    if (!await pathStands(diskPath,))
      return {
        status: 1,
        stderr: `New-VM: the disk ${diskPath} does not stand\n`,
        stdout: '',
      };
    await mkdir(
      folder,
      { recursive: true, },
    );
    /**
     Hyper-V identifier chosen for the bake machine.
     */
    const id = randomUUID();
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(toolsAlias,);
    vms.push({
      computerName: 'mvm-win-base',
      diskPath,
      folder,
      id,
      mac: `00155D${id.replaceAll(
        '-',
        '',
      )
        .slice(
          0,
          6,
        )}`.toUpperCase(),
      memoryGiB: 6,
      name,
      networkAdapter: script.includes("-SwitchName 'Default Switch'",),
      parentPath: '',
      state: 'Running',
      vcpus: 4,
    },);
    await writeHyperVVms({
      alias: toolsAlias,
      vms,
    },);
    return {
      status: 0,
      stderr: '',
      stdout: `MACHINE_ID ${id}\n`,
    };
  }
  if (script.includes('# mvm-windows-tools-shutdown')) {
    /**
     Alias this call reaches.
     */
    const toolsAlias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Credentials file path the shutdown script reads on the host.
     */
    const credentialsPath = quotedAfter({
      marker: '$mvmCredentials = Get-Content -LiteralPath ',
      script,
    },);
    /**
     Machine identifier the shutdown script names.
     */
    const machineId = quotedAfter({
      marker: '$mvmId = ',
      script,
    },);
    try {
      /**
       Parsed credentials text.
       */
      const credentials: unknown = JSON.parse(await readFile(
        credentialsPath,
        'utf8',
      ),);
      if ((!isJsonValue(credentials,)) || ((typeof credentials.password) !== 'string')
        || (credentials.password === ''))
        return {
          status: 1,
          stderr: 'the Windows base credentials file holds no password\n',
          stdout: '',
        };
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return {
        status: 1,
        stderr: `cannot read the Windows base credentials file ${credentialsPath}\n`,
        stdout: '',
      };
    }
    /**
     World this call runs in.
     */
    const shutdownWorld = await readWorld({
      alias: toolsAlias,
      root: state,
    },);
    if (shutdownWorld.toolsBakeFailAt === 'shutdown')
      return {
        status: 0,
        stderr: '',
        stdout: 'SHUTDOWN_WAITING\n',
      };
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(toolsAlias,);
    await writeHyperVVms({
      alias: toolsAlias,
      vms: vms.map(function stopped(entry,) {
        return (entry.id === machineId)
          ? {
            ...entry,
            state: 'Off',
          }
          : entry;
      },),
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'GUEST_OFF\n',
    };
  }
  if (script.includes('# mvm-windows-tools-finish')) {
    /**
     Alias this call reaches.
     */
    const toolsAlias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     Disk path the finish script moves.
     */
    const diskPath = quotedAfter({
      marker: 'Move-Item -LiteralPath ',
      script,
    },);
    /**
     Final base path the finish script names.
     */
    const finalPath = quotedAfter({
      marker: '-Destination ',
      script,
    },);
    /**
     Work folder the finish script removes.
     */
    const workFolder = quotedAfter({
      marker: '$mvmWork = ',
      script,
    },);
    /**
     Machine identifier the finish script ends.
     */
    const machineId = quotedAfter({
      marker: '$mvmVm = Get-VM -Id ',
      script,
    },);
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias: toolsAlias,
      root: state,
    },);
    if (world.toolsBakeFailAt === 'finish')
      return {
        status: 1,
        stderr: 'the stand-in finish failed\n',
        stdout: '',
      };
    /**
     Machine records of this alias.
     */
    const vms = await readHyperVVms(toolsAlias,);
    await writeHyperVVms({
      alias: toolsAlias,
      vms: vms.filter(function kept(entry,) {
        return entry.id !== machineId;
      },),
    },);
    await mkdir(
      finalPath.slice(
        0,
        Math.max(
          finalPath.lastIndexOf('/'),
          finalPath.lastIndexOf('\\'),
        ),
      ),
      { recursive: true, },
    );
    await copyFile(
      diskPath,
      finalPath,
    );
    await rm(
      workFolder,
      {
        force: true,
        recursive: true,
      },
    );
    return {
      status: 0,
      stderr: '',
      stdout: `BASE_READY ${String((await stat(finalPath,)).size,)}\n`,
    };
  }
  if (script.includes('# mvm-windows-machine',)) {
    /**
     Machine folder the start script names.
     */
    const folder = quotedAfter({
      marker: '$mvmFolder = ',
      script,
    },);
    await mkdir(
      folder,
      { recursive: true, },
    );
    return {
      status: 0,
      stderr: '',
      stdout: 'MACHINE_ID 11111111-2222-3333-4444-555555555555\n',
    };
  }
  if (script.includes('# mvm-windows-direct',)) {
    /**
     Password the caller handed on standard input.
     */
    const password = await readAllStdin();
    /**
     Password line without its ending.
     */
    const firstLine = password.split('\n',)[0] ?? '';
    if (firstLine === '')
      return {
        status: 0,
        stderr: '',
        stdout: 'DIRECT_WAITING 0\n',
      };
    /**
     Alias world this call runs in.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if (world.directMode === 'stall-once') {
      /**
       Marker file counting how many looks happened.
       */
      const counterPath = join(
        home,
        'windows-direct-calls.txt',
      );
      /**
       Whether an earlier look already ran.
       */
      const seen = (await (async function counter(): Promise<boolean> {
        try {
          return (await readFile(
            counterPath,
            'utf8',
          )).trim() !== '';
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
          return false;
        }
      })());
      if (!seen) {
        await writeFile(
          counterPath,
          '1\n',
        );
        /**
         Picture path the wait script names.
         */
        const picturePath = quotedAfter({
          marker: '$mvmPicture = ',
          script,
        },);
        await writeFile(
          picturePath,
          'stand-in stall picture bytes',
        );
        return {
          status: 0,
          stderr: '',
          stdout: `STALL_WAITING 95\nPICTURE ${picturePath}\nDIRECT_WAITING 95\n`,
        };
      }
      return {
        status: 0,
        stderr: '',
        stdout: 'DIRECT_READY windows-stand-in\n',
      };
    }
    return {
      status: 0,
      stderr: '',
      stdout: 'DIRECT_READY windows-stand-in\n',
    };
  }
  if (script.includes('# mvm-host-read-binary',)) {
    /**
     File path the script names.
     */
    const path = quotedAfter({
      marker: 'ReadAllBytes(',
      script,
    },);
    try {
      return {
        status: 0,
        stderr: '',
        stdout: (await readFile(path,)).toString('base64',),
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
  if (script.includes('# mvm-windows-shutdown',)) {
    await readAllStdin();
    return {
      status: 0,
      stderr: '',
      stdout: 'GUEST_OFF\n',
    };
  }
  if (script.includes('# mvm-windows-finish',)) {
    /**
     Machine folder the finish script names.
     */
    const folder = quotedAfter({
      marker: '$mvmFolder = ',
      script,
    },);
    /**
     Final base path the finish script names.
     */
    const finalPath = quotedAfter({
      marker: '-Destination ',
      script,
    },);
    /**
     Built disk path the finish script names.
     */
    const diskPath = quotedAfter({
      marker: 'Move-Item -LiteralPath ',
      script,
    },);
    /**
     Work folder the finish script names.
     */
    const workFolder = quotedAfter({
      marker: '$mvmWork = ',
      script,
    },);
    await mkdir(
      finalPath.slice(
        0,
        Math.max(
          finalPath.lastIndexOf('/'),
          finalPath.lastIndexOf('\\'),
        ),
      ),
      { recursive: true, },
    );
    await copyFile(
      diskPath,
      finalPath,
    );
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
    await rm(
      workFolder,
      {
        force: true,
        recursive: true,
      },
    );
    return {
      status: 0,
      stderr: '',
      stdout: `BASE_READY ${String((await stat(finalPath,)).size,)}\n`,
    };
  }
  if (script.includes('# mvm-windows-credentials',)) {
    /**
     Alias world this call runs in.
     */
    const credentialsWorld = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if ((credentialsWorld.windowsNativeStderr === 'credentials') && (!script.includes('function Invoke-MvmNative {',)))
      return {
        status: 1,
        stderr: 'icacls.exe: info: access rule written to standard error\n',
        stdout: '',
      };
    /**
     Password the caller handed on standard input.
     */
    const password = await readAllStdin();
    /**
     Credentials file path the script names.
     */
    const path = quotedAfter({
      marker: '$mvmPath = ',
      script,
    },);
    await mkdir(
      path.slice(
        0,
        Math.max(
          path.lastIndexOf('/'),
          path.lastIndexOf('\\'),
        ),
      ),
      { recursive: true, },
    );
    await writeFile(
      path,
      JSON.stringify({ password: password.split('\n',)[0] ?? '', },),
    );
    /**
     Whether the script closes the file to other accounts.
     */
    const closed = script.includes('/inheritance:r',)
      && script.includes('/grant:r',)
      && script.includes('SYSTEM:F',)
      && (!script.includes('Everyone',))
      && (!script.includes('Users:',));
    await writeFile(
      `${path}.acl`,
      JSON.stringify({
        closed,
        grants: closed
          ? [
            'current account',
            'SYSTEM',
          ]
          : ['inherited'],
      },),
    );
    await chmod(
      path,
      closed ? 0o600 : 0o644,
    );
    return {
      status: 0,
      stderr: '',
      stdout: 'CREDENTIALS_STORED\n',
    };
  }
  if (script.includes('# mvm-sandbox-write-binary ',)) {
    /**
     Request payload line.
     */
    const payload = linePayload({
      marker: '# mvm-sandbox-write-binary ',
      script,
    },);
    /**
     Destination path.
     */
    const path = textOf(payload.path,);
    /**
     Base64 bytes waiting on standard input.
     */
    const bytes = await readAllStdin();
    await mkdir(
      path.slice(
        0,
        Math.max(
          path.lastIndexOf('/'),
          path.lastIndexOf('\\',),
        ),
      ),
      { recursive: true, },
    );
    await writeFile(
      path,
      Buffer.from(
        bytes.trim(),
        'base64',
      ),
    );
    return {
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  if (script.includes('# mvm-sandbox-end-maker ',)) {
    /**
     Alias of the host whose maker is to end.
     */
    const makerEndAlias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    /**
     World of this alias.
     */
    const makerWorld = await readWorld({
      alias: makerEndAlias,
      root: state,
    },);
    if (makerWorld.makerEndFails === true) {
      return {
        status: 0,
        stderr: '',
        stdout: 'MAKER_LEFT\n',
      };
    }
    /**
     Request payload line.
     */
    const payload = linePayload({
      marker: '# mvm-sandbox-end-maker ',
      script,
    },);
    /**
     Attempt folder the request names.
     */
    const folder = textOf(payload.folder,);
    /**
     Temporary task name the request names.
     */
    const taskName = textOf(payload.taskName,);
    /**
     File holding the maker task's process number and start time.
     */
    const makerFile = join(
      folder,
      'maker.json',
    );
    /**
     Process number read from the maker file.
     */
    let makerPid = 0;
    /**
     Start time read from the maker file.
     */
    let makerStartTime = '';
    try {
      /**
       Parsed maker file value.
       */
      const parsed: unknown = JSON.parse(await readFile(
        makerFile,
        'utf8',
      ),);
      if (isJsonValue(parsed,)) {
        makerPid = ((typeof parsed.pid) === 'number') ? parsed.pid : 0;
        makerStartTime = textOf(parsed.startTime,);
      }
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    await rm(
      makerFile,
      { force: true, },
    );
    /**
     Alias of the host whose maker stopped.
     */
    const makerAlias = makerEndAlias;
    await recordSandboxEvent({
      alias: makerAlias,
      event: {
        event: 'maker-stop',
        kept: [
          {
            name: 'winapp.exe',
            pid: 5_000,
          },
        ],
        killed: ((makerPid > 0) && (makerStartTime !== '')) ? [makerPid,] : [],
        pid: makerPid,
        startTime: makerStartTime,
      },
    },);
    await removeTask({
      taskName,
      tasksFile: join(
        state,
        makerAlias,
        'tasks.json',
      ),
    },);
    return {
      status: 0,
      stderr: '',
      stdout: 'MAKER_GONE\n',
    };
  }
  if (script.includes('# mvm-sandbox-list-tasks ',)) {
    /**
     Request payload line.
     */
    const payload = linePayload({
      marker: '# mvm-sandbox-list-tasks ',
      script,
    },);
    /**
     Attempt folder whose task identity files are listed.
     */
    const folder = textOf(payload.folder,);
    try {
      /**
       Entry names of the attempt folder.
       */
      const entries = await readdir(folder,);
      /**
       Full paths of the task identity files.
       */
      const tasks = entries
        .filter(function taskIdentity(name,) {
          return name.startsWith('task-',) && name.endsWith('.json',);
        },)
        .map(function taskPath(name,) {
          return join(
            folder,
            name,
          );
        },);
      return {
        status: 0,
        stderr: '',
        stdout: (tasks.length === 0) ? '' : `${tasks.join('\n',)}\n`,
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
  if (script.includes('# mvm-sandbox-remove-folder ',)) {
    /**
     Request payload line.
     */
    const payload = linePayload({
      marker: '# mvm-sandbox-remove-folder ',
      script,
    },);
    /**
     Attempt folder the request names.
     */
    const folder = textOf(payload.folder,);
    if (await pathStands(join(
      folder,
      'task-alive',
    ),)) {
      await recordSandboxEvent({
        alias: process.env
          .MVM_FAKE_HOST_ALIAS
          ?? '',
        event: {
          event: 'remove-folder-refused',
          folder,
        },
      },);
      return {
        status: 0,
        stderr: '',
        stdout: 'FOLDER_LEFT\n',
      };
    }
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
    return {
      status: 0,
      stderr: '',
      stdout: 'FOLDER_GONE\n',
    };
  }
  if (script.includes('# mvm-sandbox-read-binary ',)) {
    /**
     Request payload line.
     */
    const payload = linePayload({
      marker: '# mvm-sandbox-read-binary ',
      script,
    },);
    /**
     Source path.
     */
    const path = textOf(payload.path,);
    try {
      return {
        status: 0,
        stderr: '',
        stdout: (await readFile(path,)).toString('base64',),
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
  if (script.includes('# mvm-base-inspect',)) {
    /**
     Base disk path the script names.
     */
    const file = quotedAfter({
      marker: '$mvmBaseFile = ',
      script,
    },);
    /**
     Record path the script names.
     */
    const recordPath = quotedAfter({
      marker: '$mvmBaseMeta = ',
      script,
    },);
    /**
     Whether the base disk stands.
     */
    const fileStands = await pathStands(file,);
    /**
     Whether the record stands.
     */
    const recordStands = await pathStands(recordPath,);
    if (fileStands && recordStands) {
      return {
        status: 0,
        stderr: '',
        stdout: `LENGTH ${String((await stat(file,)).size,)}\n${await readFile(
          recordPath,
          'utf8',
        )}`,
      };
    }
    return {
      status: 0,
      stderr: '',
      stdout: fileStands ? 'BASE_WITHOUT_META\n' : 'ABSENT\n',
    };
  }
  if (script.includes('# mvm-base-hash',)) {
    /**
     Base disk path the script names.
     */
    const file = quotedAfter({
      marker: '$mvmBaseFile = ',
      script,
    },);
    /**
     World the call runs in, whose mode may make the hash differ.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    if (world.mode === 'wrong-hash') {
      return {
        status: 0,
        stderr: '',
        stdout: 'F'.repeat(64,),
      };
    }
    if ((world.hashDelayMs ?? 0) > 0)
      await delay(world.hashDelayMs ?? 0,);
    return {
      status: 0,
      stderr: '',
      stdout: `${createHash('sha256',)
        .update(await readFile(file,))
        .digest('hex',)
        .toUpperCase()}\n`,
    };
  }
  if (script.includes('# mvm-base-readonly',)) {
    /**
     Base disk path the script names.
     */
    const file = quotedAfter({
      marker: '$mvmBaseFile = ',
      script,
    },);
    await chmod(
      file,
      0o444,
    );
    return {
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  if (script.includes('# mvm-base-remove',)) {
    /**
     // oxlint-disable-next-line no-await-in-loop -- serial loop waits for each step before the next
     Base disk path the script names.
     */
    const file = quotedAfter({
      marker: '$mvmBaseFile = ',
      script,
    },);
    /**
     Record path the script names.
     */
    const recordPath = quotedAfter({
      marker: '$mvmBaseMeta = ',
      script,
    },);
    await Promise.all([
      file,
      recordPath,
    ].map(async function removeOne(path,) {
      try {
        await chmod(
          path,
          0o644,
        );
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
      }
      try {
        await unlink(path,);
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
      }
    },),);
    return {
      status: 0,
      stderr: '',
      stdout: `${(await pathStands(file,)) ? 'BASE_LEFT' : 'BASE_GONE'}\n`,
    };
  }
  if (script.includes('# mvm-base-child-parents',)) {
    /**
     Root folder the script walks.
     */
    const root = quotedAfter({
      marker: '$mvmBaseRoot = ',
      script,
    },);
    /**
     Every entry below the root, when the root stands.
     */
    const entries = (await pathStands(root,))
      ? await readdir(
        root,
        { recursive: true, },
      )
      : [];
    /**
     Line each child disk's stand-in sidecar names, empty when it has none.
     */
    const found = await Promise.all(entries.filter(function isDisk(entry,) {
      return entry.endsWith('.vhdx',);
    },)
      .map(async function parentLine(entry,) {
      /**
       Path of the child disk.
       */
        const disk = join(
          root,
          entry,
        );
      /**
       Stand-in sidecar naming the disk's parent, since this stand-in has no
       Hyper-V to ask `Get-VHD`.
       */
        const sidecar = `${disk}.parent`;
        if (!await pathStands(sidecar,))
          return '';
        return `PARENT ${(await readFile(
        sidecar,
        'utf8',
      )).trim()}`;
      },),);
    /**
     Lines the script prints, one per child disk whose stand-in sidecar
     names a parent.
     */
    const lines = found.filter(function present(line,) {
      return line !== '';
    },);
    return {
      status: 0,
      stderr: '',
      stdout: lines.length === 0 ? '' : `${lines.join('\n',)}\n`,
    };
  }
  if (script.includes('# mvm-guest-address')) {
    /**
     Folder the script writes the address into.
     */
    const folder = quotedAfter({
      marker: '$mvmDir = ',
      script,
    },);
    /**
     Machine identifier the script looks up.
     */
    const machineId = quotedAfter({
      marker: '$mvmVm = Get-VM -Id ',
      script,
    },);
    /**
     Hardware address the script matches.
     */
    const machineMac = quotedAfter({
      marker: '$mvmRawMac = (',
      script,
    },);
    /**
     World this call runs in.
     */
    const world = await readWorld({
      alias: process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '',
      root: state,
    },);
    /**
     Machine entry when the world knows it.
     */
    const vm = world.vms?.[machineId];
    if ((vm === undefined) || (vm.gone === true)) {
      return {
        status: 0,
        stderr: '',
        stdout: 'MACHINE_GONE\n',
      };
    }
    /**
     Hardware address normalized to the neighbour table's dashed form.
     */
    const raw = hexDigitsOnly(machineMac.toUpperCase(),);
    /**
     Address the machine itself carries, when the world names one.
     */
    let address = (typeof vm.address) === 'string' ? vm.address : undefined;
    /**
     Addresses the world names for this machine.
     */
    const addresses = vm.addresses ?? [];
    /**
     Next address the world names.
     */
    const [next,] = addresses;
    if ((address === undefined) && ((typeof next) === 'string')) {
      address = next;
      /**
       Remaining addresses after this lookup.
       */
      const remaining = addresses.slice(1,);
      /**
       Alias this lookup runs for.
       */
      const alias = process.env
        .MVM_FAKE_HOST_ALIAS
        ?? '';
      await writeFile(
        join(
          state,
          `${alias}.json`,
        ),
        JSON.stringify({
          ...world,
          vms: {
            ...world.vms,
            [machineId]: {
              ...vm,
              addresses: remaining,
            },
          },
        },),
      );
    }
    if (address === undefined) {
      for (const neighbor of world.neighbors ?? []) {
        /**
         Address of this neighbour entry.
         */
        const { address: neighborAddress, } = neighbor;
        if ((hexDigitsOnly((neighbor.mac ?? '').toUpperCase(),)
          === raw)
          && ((neighbor.state ?? 'Reachable') !== 'Unreachable')
          && ((typeof neighborAddress) === 'string')) {
          address = neighborAddress;
          break;
        }
      }
    }
    if (address === undefined) {
      return {
        status: 0,
        stderr: '',
        stdout: 'WAITING\n',
      };
    }
    if (folder !== '') {
      await mkdir(
        folder,
        { recursive: true, },
      );
      await writeFile(
        `${folder}\\guest-ip.txt`,
        address,
      );
    }
    return {
      status: 0,
      stderr: '',
      stdout: `ADDRESS ${address}\n`,
    };
  }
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
    const folder = localHostPath({
      home,
      path: paths[0] ?? '',
    },);
    /**
     Legacy notes file path.
     */
    const legacy = localHostPath({
      home,
      path: paths[1] ?? '',
    },);
    /**
     Lines this read answers.
     */
    const lines: string[] = [];
    /**
     Note file name this call removes just before reading it, when the test asks.
     */
    const vanishName = process.env[WINDOWS_VANISH_NOTE_ENV] ?? '';
    /**
     Whether the script catches a read failure and rethrows only while the file stands.
     */
    const catchesGone = script.includes('catch { if (Test-Path -LiteralPath $f.FullName -PathType Leaf) { throw } }',);
    /**
     Whether the legacy read catches a failure and rethrows only while the file stands.
     */
    const legacyCatchesGone = script.includes(
      `catch { if (Test-Path -LiteralPath '${legacy}' -PathType Leaf) { throw } }`,
    );
    try {
      /**
       Entry names of the notes folder.
       */
      const entries = await readdir(folder,);
      for (const name of entries) {
        if (!name.endsWith('.json',))
          continue;
        /**
         Whether this note was removed just before its read.
         */
        let vanished = false;
        if ((vanishName !== '') && (name === vanishName)) {
          try {
            // oxlint-disable-next-line no-await-in-loop -- remove the one note this call models vanishing
            await unlink(join(
              folder,
              name,
            ),);
            vanished = true;
          }
          catch (error: unknown) {
            if (!Error.isError(error,))
              throw error;
          }
        }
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
          if (vanished && (!catchesGone)) {
            return {
              status: 1,
              stderr: `Exception calling "ReadAllBytes" with "1" argument(s): "Could not find file '${join(
                folder,
                name,
              )}'."`,
              stdout: lines.length === 0 ? '' : `${lines.join('\n',)}\n`,
            };
          }
        }
      }
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    /**
     Whether the legacy file was removed just before its read.
     */
    let legacyVanished = false;
    if ((vanishName !== '') && (legacy.endsWith(`/${vanishName}`,) || legacy.endsWith(`\\${vanishName}`,))) {
      try {
        await unlink(legacy,);
        legacyVanished = true;
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
      }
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
      if (legacyVanished && (!legacyCatchesGone)) {
        return {
          status: 1,
          stderr: `Exception calling "ReadAllBytes" with "1" argument(s): "Could not find file '${legacy}'."`,
          stdout: lines.length === 0 ? '' : `${lines.join('\n',)}\n`,
        };
      }
    }
    return {
      status: 0,
      stderr: '',
      stdout: lines.length === 0 ? '' : `${lines.join('\n',)}\n`,
    };
  }
  if (script.includes('Get-Process -Id') && script.includes('Stop-Process -Id')) {
    /**
     Process number the script stops.
     */
    const stopped = numberAfter({
      marker: 'Stop-Process -Id ',
      text: script,
    },);
    if (stopped > 0) {
      await appendFile(
        join(
          state,
          'relays.jsonl',
        ),
        `${JSON.stringify({
          event: 'stop',
          pid: stopped,
        },)}\n`,
      );
    }
    return {
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  if (script.includes('[IO.File]::Open(',)) {
    /**
     Hold file path.
     */
    const path = localHostPath({
      home,
      path: quotedAfter({
        marker: '[IO.File]::Open(',
        script,
      },),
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
    if (script.includes(', $true)',))
      return {
        status: 1,
        stderr: 'Cannot find an overload for "Move" and the argument count: "3".\n',
        stdout: '',
      };
    /**
     Temporary path written first.
     */
    const temp = localHostPath({
      home,
      path: quotedAfter({
        marker: '[System.IO.File]::WriteAllBytes(',
        script,
      },),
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
    const path = localHostPath({
      home,
      path: readQuoted({
        open: secondOpen,
        text: script,
      },)
        .text,
    },);
    /**
     Folder made first.
     */
    const folder = localHostPath({
      home,
      path: quotedAfter({
        marker: 'New-Item -ItemType Directory -Force -Path ',
        script,
      },),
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
    const overwrite = script.includes('[IO.File]::Replace(',);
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
    const path = localHostPath({
      home,
      path: quotedAfter({
        marker: '[System.IO.File]::WriteAllBytes(',
        script,
      },),
    },);
    /**
     Folder made first.
     */
    const folder = localHostPath({
      home,
      path: quotedAfter({
        marker: 'New-Item -ItemType Directory -Force -Path ',
        script,
      },),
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
    const path = localHostPath({
      home,
      path: quotedAfter({
        marker: 'Test-Path -LiteralPath ',
        script,
      },),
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
    const path = localHostPath({
      home,
      path: quotedAfter({
        marker: 'Remove-Item -LiteralPath ',
        script,
      },),
    },);
    /**
     Alias this call reaches.
     */
    const eventAlias = process.env
      .MVM_FAKE_HOST_ALIAS
      ?? '';
    await recordSandboxEvent({
      alias: eventAlias,
      event: {
        event: 'remove',
        path,
      },
    },);
    /**
     Lock file a task left while it still runs.
     */
    const lock = join(
      path.slice(
        0,
        Math.max(
          path.lastIndexOf('/',),
          path.lastIndexOf('\\',),
        ),
      ),
      'task-alive',
    );
    /**
     Base name of the removed path.
     */
    const name = path.slice(
      Math.max(
        path.lastIndexOf('/',),
        path.lastIndexOf('\\',),
      ) + 1,
    );
    if ((await pathStands(lock,))
      && (name.startsWith('out-',)
        || name.startsWith('err-',)
        || name.startsWith('status-',))) {
      await recordSandboxEvent({
        alias: eventAlias,
        event: {
          event: 'remove-refused',
          path,
        },
      },);
      return {
        status: 1,
        stderr: 'the task still holds its files\n',
        stdout: '',
      };
    }
    /**
     Whether the script checks the path stands before it removes it.
     */
    const guarded = script.includes('if (Test-Path -LiteralPath ',);
    if (guarded && (!await pathStands(path,))) {
      return {
        status: 0,
        stderr: '',
        stdout: '',
      };
    }
    try {
      await unlink(path,);
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      try {
        await chmod(
          path,
          0o644,
        );
        await unlink(path,);
      }
      catch (secondError: unknown) {
        if (!Error.isError(secondError,))
          throw secondError;
        /* The stand-in models Windows PowerShell exiting 1 when Remove-Item names a path that is not there. */
        return {
          status: 1,
          stderr: `Remove-Item: cannot find path '${path}' because it does not exist.\n`,
          stdout: '',
        };
      }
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
    const path = localHostPath({
      home,
      path: quotedAfter({
        marker: 'Test-Path -LiteralPath ',
        script,
      },),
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
  if (script.includes('[IO.File]::ReadAllBytes(')
    && script.includes('[Convert]::ToBase64String(')) {
    /**
     Read path.
     */
    const path = localHostPath({
      home,
      path: quotedAfter({
        marker: 'Test-Path -LiteralPath ',
        script,
      },),
    },);
    try {
      return {
        status: 0,
        stderr: '',
        stdout: (await readFile(path,))
          .toString('base64',),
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
    const path = localHostPath({
      home,
      path: quotedAfter({
        marker: 'Test-Path -LiteralPath ',
        script,
      },),
    },);
    try {
      return {
        status: 0,
        stderr: '',
        stdout: (await readFile(path,))
          .toString('utf8',),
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
   Program folder a test puts ahead of the stand-in host's usual path.
   */
  const pathPrefix = process.env[HOST_PATH_PREFIX_ENV] ?? '';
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
      cwd: home,
      env: {
        HOME: home,
        PATH: `${pathPrefix === '' ? '' : `${pathPrefix}:`}/usr/bin:/bin:${process.env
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
 Process number of the background holder a kept connection leaves behind, or
 zero when none is recorded.

 @param socket - kept connection socket

 @returns its process number, or zero

 @example
 ```ts
 const pid = await holderPidOf('/run/user/1000/s');
 ```
 */
async function holderPidOf(socket: string,): Promise<number> {
  try {
    /**
     Recorded process number as text.
     */
    const text = await readFile(
      `${socket}.holder`,
      'utf8',
    );
    return Number(
      text.trim(),
    );
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return 0;
  }
}

/**
 Whether the background holder a kept connection left still runs.

 @param socket - kept connection socket

 @returns whether it runs

 @example
 ```ts
 await holderRuns('/run/user/1000/s');
 ```
 */
async function holderRuns(socket: string,): Promise<boolean> {
  /**
   Its process number, zero when none is recorded.
   */
  const pid = await holderPidOf(socket,);
  if (pid <= 0)
    return false;
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Prints the configuration `ssh -G` would answer for one alias, when its world
 names any part of it. Nothing is logged as a connection, because `ssh -G`
 connects to nothing.

 @returns the exit status

 @example
 ```ts
 process.exitCode = await printHostConfiguration();
 ```
 */
async function printHostConfiguration(): Promise<number> {
  /**
   Arguments after the program and this file.
   */
  const argv = process.argv
    .slice(2,);
  /**
   Alias after the `-G` flag.
   */
  const alias = argv[argv.indexOf('-G',) + 1] ?? '';
  /**
   Alias's world.
   */
  const world = await readWorld({
    alias,
    root: state,
  },);
  if (world.hostname !== undefined)
    process.stdout
      .write(`hostname ${world.hostname}\n`,);
  if (world.port !== undefined)
    process.stdout
      .write(`port ${String(world.port,)}\n`,);
  if (world.proxyJump !== undefined)
    process.stdout
      .write(`proxyjump ${world.proxyJump}\n`,);
  if (world.proxyCommand !== undefined)
    process.stdout
      .write(`proxycommand ${world.proxyCommand}\n`,);
  if (world.hostKeyAlias !== undefined)
    process.stdout
      .write(`hostkeyalias ${world.hostKeyAlias}\n`,);
  return 0;
}

/**
 Names the kind of task file a path holds, by its base name alone.

 @param path - file path

 @returns task file kind, or base name for another file
 */
function taskFileRole(path: string,): string {
  /**
   Base name of the path.
   */
  const name = path.slice(
    Math.max(
      path.lastIndexOf('/',),
      path.lastIndexOf('\\',),
    ) + 1,
  );
  if (name.startsWith('task-',) && name.endsWith('.ps1',))
    return 'task script';
  if (name.startsWith('task-',) && name.endsWith('.json',))
    return 'task identity';
  if (name.startsWith('status-',))
    return 'task status';
  if (name.startsWith('err-',))
    return 'task stderr';
  if (name.startsWith('out-',))
    return 'task stdout';
  return name;
}

/**
 Names what one host call's PowerShell script is for, for tests reading
 `calls.jsonl`.

 @param script - PowerShell script text the call carries, empty when it carries none

 @returns short name of the call
 */
function hostCallPurpose(script: string,): string {
  if (script === '')
    return 'other';
  if (script.includes('# mvm-sandbox-request ',)) {
    /**
     Request payload the script carries.
     */
    const payload = linePayload({
      marker: '# mvm-sandbox-request ',
      script,
    },);
    /**
     Operation the request names.
     */
    const operation = isJsonValue(payload.operation,) ? payload.operation : {};
    return `sandbox task ${textOf(operation.kind,)}`;
  }
  if (script.includes('# mvm-sandbox-stop-task',))
    return 'stop sandbox task';
  if (script.includes('# mvm-sandbox-list-tasks ',))
    return 'list sandbox tasks';
  if (script.includes('# mvm-sandbox-end-maker ',))
    return 'end maker task';
  if (script.includes('# mvm-sandbox-remove-folder ',))
    return 'remove attempt folder';
  if (script.includes('# mvm-sandbox-write-binary ',))
    return 'write host binary';
  if (script.includes('# mvm-sandbox-read-binary ',))
    return 'read host binary';
  if (script.includes("'F' + [char]9",))
    return 'read host notes';
  if (script.includes('WriteAllBytes',)) {
    return `write ${taskFileRole(quotedAfter({
      marker: 'WriteAllBytes(',
      script,
    },),)}`;
  }
  if (script.includes('ReadAllBytes',)) {
    return `read ${taskFileRole(quotedAfter({
      marker: 'ReadAllBytes(',
      script,
    },),)}`;
  }
  if (script.includes('Remove-Item',)) {
    return `remove ${taskFileRole(quotedAfter({
      marker: 'Remove-Item -LiteralPath ',
      script,
    },),)}`;
  }
  return 'other';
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
  if (process.argv[2] === '--hold') {
    /**
     Socket this holder keeps alive.
     */
    const socket = process.argv[3] ?? '';
    /**
     Milliseconds the connection stays idle before it ends.
     */
    const idleMs = Number(process.argv[4] ?? '0',);
    /**
     When this idle life ends.
     */
    const deadline = Date.now() + idleMs;
    // oxlint-disable-next-line no-await-in-loop -- one look at the socket per wait step
    while ((Date.now() < deadline) && (await pathStands(socket,)))
      // oxlint-disable-next-line no-await-in-loop -- one look at the socket per wait step
      await delay(25,);
    try {
      await unlink(socket,);
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    try {
      await unlink(`${socket}.holder`,);
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    return 0;
  }
  if (process.argv[2] === '--scp') {
    /**
     Arguments after the stand-in's own marker.
     */
    const scpArgs = process.argv
      .slice(3,);
    /**
     Words that are not the value of a preceding option.
     */
    const positionals: string[] = [];
    for (let index = 0; index < scpArgs.length; index += 1) {
      /**
       Current word.
       */
      const word = scpArgs[index] ?? '';
      if ((word === '-o') || (word === '-i')
        || (word === '-F')
        || (word === '-l')
        || (word === '-P')
        || (word === '-S')
        || (word === '-c')
        || (word === '-J')) {
        index += 1;
        continue;
      }
      if (word.startsWith('-',))
        continue;
      positionals.push(word,);
    }
    /**
     Local file copied in.
     */
    const local = positionals.at(-2,) ?? '';
    /**
     Remote word alias:path.
     */
    const remoteWord = positionals.at(-1,) ?? '';
    /**
     Alias the copy names, empty when the word holds no colon.
     */
    const colon = remoteWord.indexOf(':',);
    /**
     Path the copy lands at on the stand-in host, below the folder the test gave
     it.
     */
    const remote = localHostPath({
      home: join(
        state,
        (colon === (-1)) ? '' : remoteWord.slice(
          0,
          colon,
        ),
        'home',
      ),
      path: remoteWord.slice(colon + 1,),
    },);
    /**
     Delay in milliseconds the stand-in scp waits before copying, when set.
     */
    const delayMs = Number(process.env
      .MVM_FAKE_SCP_DELAY_MS
      ?? '0',);
    if (delayMs > 0)
      await delay(delayMs,);
    /**
     Folder the copy lands in.
     */
    const folder = remote.slice(
      0,
      Math.max(
        remote.lastIndexOf('/',),
        remote.lastIndexOf('\\',),
      ),
    );
    await mkdir(
      folder,
      { recursive: true, },
    );
    await copyFile(
      local,
      remote,
    );
    /**
     Log file naming every copy, when the test names one.
     */
    const log = process.env
      .MVM_FAKE_SCP_LOG
      ?? '';
    if (log !== '')
      await appendFile(
        log,
        `${remote}\n`,
      );
    return 0;
  }
  if (process.argv
    .includes('-G',))
    return await printHostConfiguration();
  /**
   Parsed arguments.
   */
  const parsed = parseArguments();
  /**
   What OpenSSH says to an option it refuses.
   */
  const refusal = refusedNumberIn(parsed.options,);
  if (refusal !== '') {
    process.stderr
      .write(`${refusal}\n`,);
    return 255;
  }
  if (parsed.operation !== '') {
    if (parsed.operation === 'check') {
      if ((parsed.controlPath !== '') && (await pathStands(parsed.controlPath,)))
        return 0;
      await writeMessage({
        message: `Control socket connect(${parsed.controlPath}): No such file or directory`,
        messagesFile: parsed.messagesFile,
      });
      return 255;
    }
    if ((parsed.operation === 'exit') || (parsed.operation === 'stop')) {
      if (parsed.controlPath !== '') {
        /**
         Process number of the holder behind this socket, zero when none.
         */
        const holderPid = await holderPidOf(parsed.controlPath,);
        if (holderPid > 0) {
          try {
            process.kill(
              holderPid,
              'SIGKILL',
            );
          }
          catch (error: unknown) {
            if (!Error.isError(error,))
              throw error;
          }
        }
        try {
          await unlink(`${parsed.controlPath}.holder`,);
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
        }
      }
      if ((parsed.controlPath !== '') && (await pathStands(parsed.controlPath,))) {
        try {
          await unlink(parsed.controlPath,);
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
        }
      }
      /**
       Sidecar a broken kept connection leaves beside its socket.
       */
      const brokenSidecar = `${parsed.controlPath}.broken`;
      if ((parsed.controlPath !== '') && (await pathStands(brokenSidecar,))) {
        try {
          await unlink(brokenSidecar,);
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
        }
      }
      return 0;
    }
    await writeMessage({
      message: `unknown -O operation ${parsed.operation}`,
      messagesFile: parsed.messagesFile,
    });
    return 255;
  }
  /**
   Alias world.
   */
  const world = await readWorld({
    alias: parsed.alias,
    root: state,
  },);
  /**
   Whether this call travels a kept connection that must already stand.
   */
  const keptOnly = (parsed.controlPath !== '') && (parsed.controlPath !== 'none')
    && (parsed.controlMaster === 'no');
  /**
   Whether the kept connection the call names is gone.
   */
  const connectionGone = (parsed.controlPath !== '') && ((!await pathStands(parsed.controlPath,))
    || ((world.holder === true) && (!await holderRuns(parsed.controlPath,))));
  if (keptOnly && connectionGone) {
    await writeMessage({
      message: `Control socket connect(${parsed.controlPath}): No such file or directory`,
      messagesFile: parsed.messagesFile,
    });
    return 255;
  }
  /**
   Whether the call may open a kept connection.
   */
  const mayOpenKept = (parsed.controlPath !== '') && (parsed.controlPath !== 'none')
    && (parsed.controlMaster === 'auto');
  /**
   Whether a kept connection's socket already stood before this call opened one.
   */
  const keptSocketStood = (parsed.controlPath !== '') && (parsed.controlPath !== 'none')
    && await pathStands(parsed.controlPath,);
  if (mayOpenKept && keptSocketStood) {
    await writeMessage({
      message: `ControlSocket ${parsed.controlPath} already exists, disabling multiplexing`,
      messagesFile: parsed.messagesFile,
    },);
  }
  if (mayOpenKept && (!keptSocketStood)) {
    if (world.holder === true) {
      /**
       Seconds the connection stays idle when its last client leaves.
       */
      const idleSeconds = Number(parsed.controlPersist === '' ? '30' : parsed.controlPersist,);
      /**
       Background process that holds the connection until its idle time ends.
       */
      const holder = spawn(
        STAND_IN_RUNTIME,
        [
          process.argv[1] ?? '',
          '--hold',
          parsed.controlPath,
          String((Number.isFinite(idleSeconds) ? idleSeconds : 30) * 1_000,),
        ],
        { stdio: 'ignore', },
      );
      holder.unref();
      await writeFile(
        parsed.controlPath,
        parsed.alias,
      );
      if (holder.pid !== undefined) {
        await writeFile(
          `${parsed.controlPath}.holder`,
          String(holder.pid,),
        );
        await appendFile(
          join(
            state,
            'holders.jsonl',
          ),
          `${String(holder.pid,)}\n`,
        );
      }
    }
    else {
      await writeFile(
        parsed.controlPath,
        parsed.alias,
      );
    }
  }
  /**
   Dead addresses the alias world models, when it names any.
   */
  const { deadAddresses, } = world;
  if ((!keptOnly)
    && (parsed.operation === '')
    && (parsed.hostName === '')
    && (deadAddresses !== undefined)
    && (deadAddresses.length > 0)
    && ((world.deadAddressDelayMs ?? 0) > 0)) {
    await delay((deadAddresses.length * (world.deadAddressDelayMs ?? 0)),);
  }
  /**
   Command line the shell of a Windows host is handed.
   */
  const hostCommandLine = parsed.remoteWords
    .join(' ',);
  if ((parsed.remoteWords[0] === 'powershell') && (hostCommandLine.length > WINDOWS_COMMAND_LINE_LIMIT)) {
    process.stderr
      .write('The command line is too long.\n',);
    return 1;
  }
  /**
   Index of the encoded script word in the remote command, or -1 when none.
   */
  const encodedAt = parsed.remoteWords
    .indexOf('-EncodedCommand',);
  /**
   Encoded script word, empty when the call carries none.
   */
  const encodedWord = (encodedAt === (-1)) ? '' : (parsed.remoteWords[encodedAt + 1] ?? '');
  /**
   Script text before reading standard input.
   */
  const baseScript = (encodedWord === '')
    ? ''
    : Buffer.from(
      encodedWord,
      'base64',
    )
      .toString('utf16le',);
  /**
   Script text this call runs, read from standard input when the command carries the bootstrap that does.
   */
  const carriedScript = baseScript.includes('# mvm-stdin-script',)
    ? Buffer.from(
      (await readAllStdin()).trim(),
      'base64',
    )
      .toString('utf8',)
    : baseScript;
  await appendFile(
    join(
      state,
      'calls.jsonl',
    ),
    `${JSON.stringify({
      alias: parsed.alias,
      at: Date.now(),
      ...(parsed.hostKeyAlias === '' ? {} : { hostKeyAlias: parsed.hostKeyAlias, }),
      ...(parsed.hostName === '' ? {} : { hostName: parsed.hostName, }),
      kind: keptOnly ? 'kept' : 'direct',
      ...(parsed.controlMaster === 'auto' ? { opensConnection: true, } : {}),
      purpose: hostCallPurpose(carriedScript,),
    },)}\n`,
  );
  /**
   Mode this alias world asks for.
   */
  const mode = world.mode ?? 'ok';
  /**
   Whether this call travels a kept connection named by a real socket path.
   */
  const hasControlPath = (parsed.controlPath !== '') && (parsed.controlPath !== 'none');
  if (mode === 'broke-once') {
    /**
     Marker saying the one break of this world already happened.
     */
    const consumed = join(
      state,
      `${parsed.alias}.broke-once-consumed`,
    );
    /**
     Sidecar a broken kept connection leaves beside its socket while it stands.
     */
    const brokenSidecar = `${parsed.controlPath}.broken`;
    if (!await pathStands(consumed,)) {
      await writeFile(
        consumed,
        '1',
      );
      if (hasControlPath)
        await writeFile(
          brokenSidecar,
          'broken',
        );
      await writeMessage({
        message: 'client_loop: send disconnect: Broken pipe',
        messagesFile: parsed.messagesFile,
      },);
      return 255;
    }
    if (hasControlPath && await pathStands(brokenSidecar,)) {
      await writeMessage({
        message: 'client_loop: send disconnect: Broken pipe',
        messagesFile: parsed.messagesFile,
      },);
      return 255;
    }
  }
  if (mode === 'silent') {
    await delay(SILENT_HOLD_MS,);
    return 0;
  }
  if ((world.delayMs ?? 0) > 0)
    await delay(world.delayMs ?? 0,);
  /**
   Pause marker when the world names one, empty text otherwise.
   */
  const pauseContains = world.pauseContains ?? '';
  /**
   Remote words of this invocation.
   */
  const { remoteWords, } = parsed;
  if ((world.windowsRejectsTrue === true)
    && (remoteWords.length === 1)
    && (remoteWords[0] === 'true')) {
    // Captured on 2026-12-27 from a Windows host over OpenSSH: Windows cmd.exe
    // does not know `true`, so an opener that ran it answered status 1.
    process.stderr
      .write("'true' is not recognized as an internal or external command,\r\n");
    process.stderr
      .write('operable program or batch file.\r\n');
    return 1;
  }
  /**
   Remote words joined for the pause check.
   */
  const remoteText = remoteWords.join(' ',);
  if ((pauseContains !== '')
    && (remoteText.includes(pauseContains,)
      || carriedScript.includes(pauseContains,))) {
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
      message: 'client_loop: send disconnect: Broken pipe',
      messagesFile: parsed.messagesFile,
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
    /**
     Whether the holder ended while the remote script ran.
     */
    const holderEnded = (world.holder === true) && hasControlPath
      && (!await holderRuns(parsed.controlPath,));
    if (holderEnded) {
      await writeMessage({
        message: 'client_loop: send disconnect: Broken pipe',
        messagesFile: parsed.messagesFile,
      },);
      return 255;
    }
    process.stdout
      .write(result.stdout,);
    process.stderr
      .write(result.stderr,);
    return result.status;
  }
  if ((parsed.remoteWords[0] === 'powershell')
    && parsed.remoteWords
      .includes('-File',)) {
    /**
     Script file path the command names, quotes read off.
     */
    const rawPath = parsed.remoteWords[parsed.remoteWords
      .indexOf('-File',)
      + 1] ?? '';
    /**
     Script path without quotes.
     */
    const scriptPath = localHostPath({
      home,
      path: (rawPath.startsWith("'") && rawPath.endsWith("'"))
        ? rawPath.slice(
          1,
          -1,
        )
        : rawPath,
    },);
    /**
     Script text the file holds.
     */
    const script = await readFile(
      scriptPath,
      'utf8',
    );
    /**
     Status the stand-in returned when it streamed the script's chunks itself.
     */
    const streamedStatus = await streamStandInWindowsExec({ script, },);
    if (streamedStatus !== NO_STREAMED_STATUS)
      return streamedStatus;
    /**
     What the script answered.
     */
    const result = await runPowerShellScript({
      home,
      script,
    },);
    writeStdoutInPieces(result.stdout,);
    process.stderr
      .write(result.stderr,);
    return result.status;
  }
  if ((parsed.remoteWords[0] === 'powershell')
    && parsed.remoteWords
      .includes('-Command',)
    && (parsed.remoteWords[parsed.remoteWords
      .indexOf('-Command',)
      + 1] === '-')) {
    /**
     Script handed on standard input.
     */
    /**
     Pieces handed on standard input.
     */
    const chunks: string[] = [];
    process.stdin
      .setEncoding('utf8',);
    for await (const chunk of process.stdin) {
      chunks.push(String(chunk,),);
    }
    /**
     Script handed on standard input.
     */
    const script = chunks.join('',);
    if (script.includes('# mvm-relay')) {
      /**
       Guest address the relay script names.
       */
      const address = quotedAfter({
        marker: '[void][MvmRelay]::Run(',
        script,
      },);
      /**
       Loopback port this stand-in relay reports.
       */
      const port = 20_000 + (process.pid % 20_000);
      await appendFile(
        join(
          state,
          'relays.jsonl',
        ),
        `${JSON.stringify({
          address,
          event: 'start',
          pid: process.pid,
          port,
        },)}\n`,
      );
      process.stdout
        .write(`RELAY_LISTENING ${String(port,)} ${String(process.pid,)}
`,);
      await delay(SILENT_HOLD_MS,);
      return 0;
    }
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
  if ((parsed.remoteWords[0] === 'powershell')
    && parsed.remoteWords
      .includes('-EncodedCommand',)) {
    /**
     Full remote command line the host receives.
     */
    const commandLine = parsed.remoteWords
      .join(' ',);
    if (commandLine.length > WINDOWS_COMMAND_LINE_MAX_CHARACTERS) {
      process.stderr
        .write('The command line is too long.\r\n',);
      return 1;
    }
    /**
     What the script answered.
     */
    const result = await runPowerShellScript({
      home,
      script: carriedScript,
    },);
    if (result.stdout
      .includes('HOST_CALL_BROKE',)) {
      await writeMessage({
        message: 'client_loop: send disconnect: Broken pipe',
        messagesFile: parsed.messagesFile,
      },);
      return 255;
    }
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
