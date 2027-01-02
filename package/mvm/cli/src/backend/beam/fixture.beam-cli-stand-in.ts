/**
 Stand-in for the `beam` command, for the Beam backend's unit tests.

 It is a stand-in written by hand from the JSON the real `beam` CLI was measured
 printing on 2026-12-16 (`beam --json vm new`, `vm list`, `vm exec`, `vm rm` in
 issue 6977 and the probe kept in that run's scratch), not a capture of a
 provider answer: no claim about what Beam really answers rests on these shapes.
 It reaches no provider; every machine and file lives in the state directory named
 by `MVM_FAKE_BEAM_DIR`. Its `vm exec` wakes a paused or stopped machine only when
 the machine's spec carries `auto_resume: true`, and otherwise refuses with the
 message the installed `beam-client` 0.2.245 writes at
 `beta9/abstractions/vm/__init__.py:843`.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  access,
  appendFile,
  mkdir,
  open,
  readdir,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { promisify, } from 'node:util';
import { pauseStandIn, } from '../../fixture.stand-in-pause.ts';
import { LAST_RESORT_MS, } from '../../fixture.test-limits-values.ts';

/**
 Sentinel the streaming wrapper prints on standard error after its guest script
 has ended, copied from
 `package/mvm/cli/src/backend/beam/beam-client-end.ts` (line beside the
 definition). Kept here rather than importing the built package entry, which
 takes about 95 ms of CPU to load under bun on every stand-in call.
 */
const BEAM_STREAM_END_MARKER = '__MVM_BEAM_STREAM_END_5c2f0a__';

/**
 Waits in the stand-in until the case releases its holds, loading the hold
 helper only when a hold is reached.

 @param stateDirectory - stand-in's state folder
 */
async function heldUntilReleased(stateDirectory: string,): Promise<void> {
  /**
   Hold helper shared by the stand-ins.
   */
  const { heldUntilReleased: held, } = await import('../../fixture.stand-in-hold.ts');
  await held(stateDirectory,);
}

//region State

/**
 Directory holding this stand-in's state.
 */
const stateDirectory = process.env
  .MVM_FAKE_BEAM_DIR
  ?? '';

/**
 File holding the stand-in's world.
 */
const worldPath = join(
  stateDirectory,
  'world.json',
);

/**
 Directory holding the guest files the push and pull commands write and read,
 one file per machine and guest path so parallel ranges never share a lock.
 */
const guestFilesDirectory = join(
  stateDirectory,
  'guest-files',
);

/**
 File in the state directory recording each phase command the stand-in let run,
 one line per actual run, for cases checking a command ran once.
 */
const PHASE_RUNS_FILE = 'phase-runs.log';

/**
 Exit status the stand-in answers a sending whose claim file already exists, the
 same status the guest claim uses.
 */
const PHASE_CLAIM_TAKEN_EXIT_STATUS = 125;

/**
 Interval between two looks for another phase sending or its claim file.
 */
const PHASE_LOOK_MS = 20;

/**
 Longest the stand-in waits for a late sending's claim file before proceeding
 without one, which lets a case show the guest claim was what stopped a second run.
 */
const PHASE_CLAIM_WAIT_MS = 5_000;

/**
 Sentinel saying a guest file is absent from both the stored files and the
 scenario's file contents.
 */
const NO_SAVED_FILE = Symbol('NO_SAVED_FILE: guest file absent from the stand-in',);

/**
 Sentinel saying a phase script carries no start claim file path.
 */
const NO_CLAIM_PATH = Symbol('NO_CLAIM_PATH: phase script carries no start claim',);

/**
 Bytes one `mvm pull` chunk command returns, matching `PULL_CHUNK_BYTES`.
 */
const GUEST_PULL_CHUNK_BYTES = 10_485_760;

/**
 Every argument vector the stand-in was invoked with, one JSON line each.
 */
const callsPath = join(
  stateDirectory,
  'calls.jsonl',
);

/**
 One machine record as the stand-in's world holds it.
 */
type StandInMachine = {
  readonly name: string;
  readonly status: string;
  readonly error?: string;
  readonly template?: string;
  readonly id: string;
  readonly container_id: string;
  readonly public_ipv6: string;
  readonly spec: {
    readonly cpu: number;
    readonly memory: number;
    readonly cpu_tier: string;
    readonly ssh: boolean;
    readonly desktop: boolean;
    readonly idle_timeout: number;
    readonly idle_action: string;
    readonly auto_resume: boolean;
    readonly disk_size: string;
  };
};

/**
 One Beam container sandbox record as the stand-in's world holds it.
 */
type StandInContainer = {
  readonly container_id: string;
  readonly name: string;
  readonly status: string;
};

/**
 What one ask for a container sandbox held, as mvm's handler reads it.
 */
type StandInContainerAsk = {
  readonly cpu: number;
  readonly image_id: string;
  readonly memory_mib: number;
  readonly name: string;
  readonly start_seconds: number;
  readonly tier: string;
  readonly ttl_seconds: number;
};

/**
 What one `beam image build` was given.
 */
type StandInImageBuild = {
  readonly dockerfile: string;
  readonly handler: string;
  readonly text: string;
  readonly mode: number;
  readonly contextNames: readonly string[];
};

/**
 One Beam template record as the stand-in's world holds it.
 */
type StandInTemplate = {
  readonly description?: string;
  readonly createdAtMs?: number;
  readonly created_at?: string | number;
};

/**
 One scenario a case writes into the world.
 */
type StandInWorld = {
  readonly machines: Readonly<Record<string, StandInMachine>>;
  /**
   Container sandboxes the stand-in's world holds.
   */
  readonly containers?: Readonly<Record<string, StandInContainer>>;
  /**
   The output and exit status `beam container exec` answers with.
   */
  readonly containerExecReply?: {
    readonly exit_code: number;
    readonly stdout: string;
    readonly stderr: string;
  };
  /**
   Whether `beam container exec` answers only once the case releases it.
   */
  readonly containerExecHeld?: boolean;
  /**
   What Beam refuses every ask for a container sandbox with.
   */
  readonly containerCreateFails?: string;
  /**
   Capacity tiers without room for a container sandbox: the ask is taken, and the
   sandbox never starts.
   */
  readonly containerTiersWithoutRoom?: readonly string[];
  /**
   What each ask for a container sandbox held, oldest first.
   */
  readonly containerAsks?: readonly StandInContainerAsk[];
  /**
   Words of a failed `beam image build`; absent for a build that succeeds.
   */
  readonly imageBuildFails?: string;
  /**
   What a `beam image build` that exits 0 prints instead of its usual answer.
   */
  readonly imageBuildAnswers?: string;
  /**
   What each `beam image build` was given, oldest first.
   */
  readonly imageBuilds?: readonly StandInImageBuild[];
  /**
   Whether `beam container stop` refuses with exit status 1.
   */
  readonly containerStopFails?: boolean;
  /**
   Container identifiers whose `beam container stop` refuses with exit status 1.
   */
  readonly containerStopFailsFor?: readonly string[];
  /**
   Files `beam container cp` copies out, keyed by guest path.
   */
  readonly containerFileContents?: Readonly<Record<string, string>>;
  /**
   Extra raw rows the stand-in appends to `vm list`, letting a case plant a
   malformed or foreign row without changing the typed machine records.
   */
  readonly extraListRows?: readonly unknown[];
  /**
   Raw standard output `vm list` writes instead of the JSON list, for a listing
   that is not JSON.
   */
  readonly listAnswer?: string;
  /**
   Text `vm list` writes on standard error before exiting 1.
   */
  readonly listFails?: string;
  /**
   Whether `vm list` writes nothing and stays alive until killed.
   */
  readonly listHangs?: boolean;
  readonly templates?: Readonly<Record<string, boolean | StandInTemplate>>;
  /**
   Text `beam vm template list` writes on standard error before exiting 1.
   */
  readonly templateListFails?: string;
  /**
   Text `beam vm template rm <name>` writes on standard error for one named
   template before exiting 1, keeping every other removal working.
   */
  readonly templateRmFailsFor?: Readonly<Record<string, string>>;
  /**
   Text `beam vm template rm` writes on standard error before exiting 1.
   */
  readonly templateRmFails?: string;
  /**
   Whether `beam vm template rm` answers success without removing the template.
   */
  readonly templateRmLeaves?: boolean;
  /**
   Whether `beam vm template rm` waits until the case releases the stand-ins
   before it removes anything.
   */
  readonly templateRmHeld?: boolean;
  /**
   Templates `beam vm new --template` refuses as not found.
   */
  readonly refuseTemplates?: readonly string[];
  readonly fileContents?: Readonly<Record<string, string>>;
  readonly unavailableTiers?: readonly string[];
  readonly tierFailures?: Readonly<Record<string, string>>;
  /**
   Number of `vm new` calls the scenario refuses for the account processor
   quota before answering with room; absent or zero makes the first attempt.
   */
  readonly quotaRefusalsBeforeRoom?: number;
  readonly newEndsInError?: {
    readonly message: string;
    readonly exitStatus?: number;
  };
  readonly newUnreadableAnswer?: boolean;
  readonly newHangs?: boolean;
  readonly rmFails?: boolean;
  readonly rmLeaves?: boolean;
  /**
   Whether `vm rm` waits until the case releases the stand-ins before it removes anything.
   */
  readonly rmHeld?: boolean;
  readonly execReply?: {
    readonly exit_code: number;
    readonly stdout: string;
    readonly stderr: string;
  };
  /**
   Guest command body (`sh -c` script) the stand-in refuses with exit 1.
   */
  readonly execFailsOn?: string;
  /**
   Replies keyed by text contained in the guest command body, each with its own
   exit status and streams, so setup and the caller's command can differ.
   */
  readonly execContainsReplies?: readonly {
    readonly contains: string;
    readonly exit_code: number;
    readonly stdout: string;
    readonly stderr: string;
  }[];
  /**
   Scenario whose client ends with the two lines Beam's client prints when its
   process manager address is unavailable, after the command's output, and
   changes what Beam's listing then holds for the machine.
   */
  readonly clientEndsWithGoneWords?: {
    readonly whenCommandIncludes?: string;
    readonly outputStderr?: string;
    readonly machineAfter?: {
      readonly remove?: boolean;
      readonly status?: string;
      readonly error?: string;
      readonly stopReason?: string;
    };
  };
  /**
   Scenario whose command phase answers normally and leaves the machine gone
   just afterwards, so the next exec of that machine fails as on a machine
   Beam no longer names.
   */
  readonly machineEndsAfterCommand?: {
    readonly whenCommandIncludes?: string;
    readonly machineAfter: {
      readonly remove?: boolean;
      readonly status?: string;
      readonly error?: string;
      readonly stopReason?: string;
    };
    readonly once?: boolean;
  };
  /**
   Text any `beam vm exec` writes on standard error before exiting 1, for a
   CLI failure such as Beam refusing an answer larger than its gRPC message.
   */
  readonly execRefusal?: string;
  /**
   Words a guest command must contain for the scenario's refusal to answer it,
   letting setup and status-read execs answer normally; absent refuses every one.
   */
  readonly execRefusalContains?: string;
  /**
   Standard output written before the scenario's refusal, for a case checking
   streamed lines arrive once.
   */
  readonly execRefusalStdout?: string;
  /**
   Standard error written before the scenario's refusal, for a case checking
   streamed lines arrive once.
   */
  readonly execRefusalStderr?: string;
  readonly execHeld?: boolean;
  /**
   Byte answer for streaming exec,
   optionally holding after its first stdout or stderr line.
   */
  readonly execBytes?: {
    readonly contains?: string;
    readonly exit_code: number;
    readonly holdAfterFirstStderrLine?: boolean;
    readonly holdAfterFirstStdoutLine?: boolean;
    readonly stderrBase64: string;
    readonly stdoutBase64: string;
  };
  /**
   Whether a streaming reply leaves a child holding both output pipes open.
   */
  readonly execLeavesChildHoldingPipes?: boolean;
  /**
   Streaming lines written until the hold releases,
   for a case whose stdout reader goes away.
   */
  readonly execLineSpam?: {
    readonly contains?: string;
    readonly delayMs: number;
    readonly line: string;
  };
  /**
   Repeated output on both streams before a hold,
   for a case checking that neither output is kept whole.
   */
  readonly execRepeatedOutput?: {
    readonly chunk: string;
    readonly contains?: string;
    readonly repeats: number;
  };
  /**
   How one guest phase command answers on its first and later sendings: never
   starts, starts late after a second sending, or starts silently until released.
   */
  readonly phaseSends?: readonly {
    readonly behavior:
      | 'first-holds-second-fails'
        | 'never-starts'
        | 'never-starts-always'
        | 'silent-started'
        | 'starts-late';
    readonly contains: string;
    readonly reply?: {
      readonly exit_code: number;
      readonly stderr: string;
      readonly stdout: string;
    };
  }[];
  /**
   Counts of matching phase sends already made, keyed by the scenario text.
   */
  readonly phaseSendCounts?: Readonly<Record<string, number>>;
  /**
   Claim files of sendings the case holds back before they claim, kept by the
   stand-in itself. A start question calls only these absent; any other sending
   claims as soon as its program runs, however slowly this machine starts it.
   */
  readonly claimsHeldBack?: readonly string[];
  /**
   How many `test -e` questions the stand-in holds without answering before it
   answers normally.
   */
  readonly questionHangsTimes?: number;
  /**
   Counts of `test -e` questions already asked, used by the stand-in itself.
   */
  readonly questionCount?: number;
  /**
   How many claim-token `cat` questions the stand-in holds without answering
   before it answers normally.
   */
  readonly claimQuestionHangsTimes?: number;
  /**
   Counts of claim-token `cat` questions already asked, used by the stand-in
   itself.
   */
  readonly claimQuestionCount?: number;
  /**
   Piece of a pulled file that comes back empty with status 0, and how many
   reads of it do.
   */
  readonly pieceThatComesEmpty?: {
    readonly piece: number;
    readonly times: number;
  };
  /**
   Length `stat` answers for every file, as read before the file grew.
   */
  readonly sizeReadBeforeTheFileGrew?: number;
  /**
   Text `beam vm template create` writes on standard error before exiting 1.
   */
  readonly templateCreateFails?: string;
};

//endregion State

//region Reads and writes

/**
 Whether a parsed value carries a machines object.

 @param value - parsed JSON value
 
 @returns whether the value has the world's machines shape
 */
function isStandInWorld(value: unknown,): value is StandInWorld {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (!('machines' in value))
    return false;
  if ((typeof value.machines) !== 'object')
    return false;
  if (value.machines === null)
    return false;
  return !Array.isArray(value.machines,);
}

/**
 Reads the world the case wrote, or an empty one.

 @returns the world
 */
async function readWorld(): Promise<StandInWorld> {
  try {
    /**
     Parsed value of the world file, before its shape is checked.
     */
    const parsed: unknown = JSON.parse(await readFile(
      worldPath,
      'utf8',
    ),);
    if (!isStandInWorld(parsed,))
      throw new Error('the stand-in world file holds no machines object',);
    return parsed;
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return { machines: {}, };
    throw error;
  }
}

/**
 Reads the current world under its lock, applies one change, and writes it
 back before the lock is released.

 @param change - applies this invocation's change to the current world and answers the world to write and what to return

 @returns what the change answered
 */
async function changeWorld<Result>(
  change: (current: StandInWorld,) => readonly [
    StandInWorld,
    Result
  ],
): Promise<Result> {
  /**
   Locked JSON state file helper, loaded only by invocations that change the world.
   */
  const { changeJsonStateFile, } = await import('../../fixture.json-state-file.ts');
  return await changeJsonStateFile({
    change,
    path: worldPath,
    read: readWorld,
  },);
}

/**
 Applies one change to the current world.

 @param change - the world the change leaves
 */
async function editWorld(change: (current: StandInWorld,) => StandInWorld,): Promise<void> {
  await changeWorld(function applyChange(current,) {
    return [
      change(current,),
      undefined,
    ] as const;
  },);
}

/**
 Whether a parsed value is a map of path maps.

/**
 Path under the stand-in state where one machine and guest path's bytes live
 without a shared lock or a shared JSON document.

 @param name - full machine name

 @param guestPath - path in the guest

 @returns the file's path in the stand-in state
 */
function guestFilePathOf({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): string {
  /**
   Machine name bytes encoded so no separator or traversal can reach a parent folder.
   */
  const machineBytes = Buffer.from(
    name,
    'utf8',
  );
  /**
   Guest path bytes encoded the same way.
   */
  const guestPathBytes = Buffer.from(
    guestPath,
    'utf8',
  );
  return join(
    guestFilesDirectory,
    machineBytes.toString('hex',),
    guestPathBytes.toString('hex',),
  );
}

/**
 Reads one guest file's bytes from the stored files or a scenario.

 @param name - full machine name

 @param guestPath - path in the guest

 @param world - stand-in world holding scenario file contents

 @returns the bytes, or {@link NO_SAVED_FILE}
 */
async function readGuestFile({
  guestPath,
  name,
  world,
}: {
  readonly guestPath: string;
  readonly name: string;
  readonly world: StandInWorld;
},): Promise<Buffer | typeof NO_SAVED_FILE> {
  try {
    return await readFile(guestFilePathOf({
      guestPath,
      name,
    },),);
  }
  catch (error) {
    if (!(Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')))
      throw error;
  }
  /**
   Scenario file content, when the case wrote one.
   */
  const scenario = world.fileContents?.[guestPath];
  if (scenario === undefined)
    return NO_SAVED_FILE;
  return Buffer.from(
    scenario,
    'utf8',
  );
}

/**
 Stores one guest file's bytes in its own file.

 @param name - full machine name

 @param guestPath - path in the guest

 @param bytes - content to store
 */
async function writeGuestFile({
  bytes,
  guestPath,
  name,
}: {
  readonly bytes: Buffer;
  readonly guestPath: string;
  readonly name: string;
},): Promise<void> {
  /**
   File this guest path lives in.
   */
  const path = guestFilePathOf({
    guestPath,
    name,
  },);
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    bytes,
  );
}

/**
 Removes one stored guest file, ignoring one that was never stored.

 @param name - full machine name

 @param guestPath - path in the guest
 */
async function removeGuestFile({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<void> {
  await rm(
    guestFilePathOf({
      guestPath,
      name,
    },),
    { force: true, },
  );
}

/**
 Decompresses one gzip buffer without blocking the event loop.

 @param input - gzip bytes to decompress

 @returns decompressed bytes
 */
async function gunzipBuffer(input: Buffer,): Promise<Buffer> {
  /**
   Gzip functions, loaded only by a compressed guest transfer.
   */
  const { gunzip, } = await import('node:zlib');
  return await promisify(gunzip,)(input,);
}

/**
 Compresses one buffer as gzip without blocking the event loop.

 @param input - bytes to compress

 @returns gzip bytes
 */
async function gzipBuffer(input: Buffer,): Promise<Buffer> {
  /**
   Gzip functions, loaded only by a compressed guest transfer.
   */
  const { gzip, } = await import('node:zlib');
  return await promisify(gzip,)(input,);
}


/**
 How often one piece of a guest file was asked for, the running call included.

 @param blockWord - index of the piece as the command named it

 @param guestPath - file the pieces belong to

 @returns number of recorded calls for that piece
 */
async function pieceReadsSoFar({
  blockWord,
  guestPath,
}: {
  readonly blockWord: string;
  readonly guestPath: string;
},): Promise<number> {
  return (await readFile(
    callsPath,
    'utf8',
  ))
    .split('\n',)
    .filter(function asksForThePiece(line,) {
      return line.endsWith(`${JSON.stringify(guestPath,)},${JSON.stringify(blockWord,)}]}`,);
    },)
    .length;
}

/**
 Claim token word an `env` prefix hands a command, empty when none stands.

 @param command - guest command words

 @returns the `NAME=value` word, or empty text
 */
function claimTokenWordOf(command: readonly string[],): string {
  if (command[0] !== 'env')
    return '';
  /**
   Second command word, the environment assignment when one stands.
   */
  const [, word,] = command;
  if ((typeof word) !== 'string')
    return '';
  if (!word.startsWith('MVM_RUN_COMMIT_CLAIM_TOKEN=',))
    return '';
  return word;
}

/**
 Words after a claim-token `env` prefix word, or all words when none stands.

 @param command - guest command words

 @returns the words that name the program run
 */
function scriptWordsOf(command: readonly string[],): readonly string[] {
  if (claimTokenWordOf(command,) === '')
    return command;
  return command.slice(2,);
}

/**
 Whether words run `sh <script file>`.

 @param words - guest command words

 @returns whether the words name the shell and one script file
 */
function isShFileWords(words: readonly string[],): boolean {
  if (words.length !== 2)
    return false;
  if ((typeof words[1]) !== 'string')
    return false;
  /**
   Shell the words name.
   */
  const [shell,] = words;
  if (shell === 'sh')
    return true;
  if (shell === undefined)
    return false;
  return shell.endsWith('/sh',);
}

/**
 Reads the script text a command runs from a file, or answers its inline script.

 @param command - guest command words

 @param name - machine name the file lives on

 @param scriptWords - command words after any claim-token prefix

 @param world - the scenario's world

 @returns the script text
 */
async function scriptTextOfCommand({
  command,
  name,
  scriptWords,
  world,
}: {
  readonly command: readonly string[];
  readonly name: string;
  readonly scriptWords: readonly string[];
  readonly world: StandInWorld;
},): Promise<string> {
  /**
   Inline script word of a `sh -c` invocation, empty for a file invocation.
   */
  const inline = command[2] ?? '';
  if (!isShFileWords(scriptWords,))
    return inline;
  /**
   Saved bytes of the script file this command runs.
   */
  const saved = await readGuestFile({
    guestPath: scriptWords[1] ?? '',
    name,
    world,
  },);
  return (saved === NO_SAVED_FILE) ? inline : saved.toString('utf8',);
}

/**
 Recorded words of one invocation, with the script text a file-running call
 executes kept after its arguments.

 @param args - arguments after the script path

 @returns words written to the call log
 */
async function recordedArgsOf(args: readonly string[],): Promise<readonly string[]> {
  /**
   Where the `vm` subcommand stands in the words.
   */
  const vmAt = args.indexOf('vm',);
  if ((vmAt === (-1)) || (args[vmAt + 1] !== 'exec'))
    return args;
  /**
   Command words and machine name of the exec call.
   */
  const parsed = execWordsOf(args.slice(vmAt + 2,),);
  /**
   Words after a claim-token `env` prefix, or all words when none stands.
   */
  const scriptWords = scriptWordsOf(parsed.command,);
  if (!isShFileWords(scriptWords,))
    return args;
  /**
   Saved bytes of the script file the call runs.
   */
  const saved = await readGuestFile({
    guestPath: scriptWords[1] ?? '',
    name: parsed.name,
    world: await readWorld(),
  },);
  if (saved === NO_SAVED_FILE)
    return args;
  return [
    ...args,
    saved.toString('utf8',),
  ];
}

/**
 Whether one command writes or removes a `run-commit` script file.

 @param command - guest command words

 @returns whether the command moves a script file and is not itself a phase
 */
function isScriptFileTransferCommand(command: readonly string[],): boolean {
  /**
   Program the words run.
   */
  const [program,] = command;
  if (program === 'sh') {
    /**
     Option word and shell line of a `sh -c` command.
     */
    const [, option, line,] = command;
    return (option === '-c') && (line === 'umask 077; cat > "$1"');
  }
  if (program === 'rm') {
    /**
     Option words and guest path of an `rm` command.
     */
    const [, option, separator, guestPath,] = command;
    if (option !== '--force')
      return false;
    if (separator !== '--')
      return false;
    if ((typeof guestPath) !== 'string')
      return false;
    return guestPath.startsWith('/root/.mvm-run-commit-script.',);
  }
  return false;
}

/**
 Records one invocation.

 @param args - arguments after the script path
 */
async function record(args: readonly string[],): Promise<void> {
  await mkdir(
    stateDirectory,
    { recursive: true, },
  );
  /**
   Where the `vm` subcommand stands in the words.
   */
  const vmAt = args.indexOf('vm',);
  if ((vmAt !== (-1)) && (args[vmAt + 1] === 'exec')) {
    /**
     Command words of the exec call.
     */
    const { command, } = execWordsOf(args.slice(vmAt + 2,),);
    if (isScriptFileTransferCommand(command,))
      return;
  }
  /**
   Recorded words, with the script text a file-running call executes kept after its arguments.
   */
  const recorded = await recordedArgsOf(args,);
  await appendFile(
    callsPath,
    `${JSON.stringify({ args: recorded, },)}\n`,
  );
}

/**
 Writes one JSON answer on standard output and exits with a status.

 @param value - JSON value to print
 
 @param status - exit status
 */
function answerJson({
  status = 0,
  value,
}: {
  readonly value: unknown;
  readonly status?: number;
},): void {
  process.stdout
    .write(`${JSON.stringify(value,)}\n`,);
  process.exitCode = status;
}

/**
 Builds one machine record as the real command's JSON was measured to carry it.

 @param cpu - millicores
 
 @param memory - MiB
 
 @param name - full machine name
 
 @param tier - CPU tier word
 
 @param ttl - idle timeout in seconds
 
 @returns the record
 */
function recordOf({
  autoResume,
  cpu,
  error,
  idleAction,
  memory,
  name,
  status = 'running',
  template,
  tier,
  ttl,
}: {
  readonly cpu: number;
  readonly memory: number;
  readonly name: string;
  readonly tier: string;
  readonly ttl: number;
  readonly idleAction: string;
  readonly autoResume: boolean;
  readonly status?: string;
  readonly error?: string;
  readonly template?: string;
},): StandInMachine {
  return {
    container_id: 'vm-standin-container-0123456789abcdef',
    id: 'vm-standin-0123456789abcdef',
    name,
    public_ipv6: '2001:db8::1',
    spec: {
      auto_resume: autoResume,
      cpu,
      cpu_tier: tier,
      desktop: false,
      disk_size: '53687091200',
      idle_action: idleAction,
      idle_timeout: ttl,
      memory,
      ssh: false,
    },
    status,
    ...((error === undefined) ? {} : { error, }),
    ...(((template === undefined) || (template === '')) ? {} : { template, }),
  };
}

//endregion Reads and writes

/**
 Reads this process's standard input to its end.

 @returns the bytes read, empty when the input is at its end

 @example
 ```ts
 const input = await readStdin();
 ```
 */
async function readStdin(): Promise<Buffer> {
  /**
   Chunks read so far.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of process.stdin) {
    chunks.push(Buffer.isBuffer(chunk,) ? chunk : Buffer.from(String(chunk,),),);
  }
  return Buffer.concat(chunks,);
}

//region Commands

/**
 The flags and name one `vm new` invocation carries.
 */
type NewWords = {
  readonly cpu: number;
  readonly memory: number;
  readonly tier: string;
  readonly ttl: number;
  readonly idleAction: string;
  readonly autoResume: boolean;
  readonly name: string;
  readonly template: string;
};

/**
 Reads the flags and last positional name of `vm new`.

 @param args - words after `vm new`
 
 @returns the parsed words
 */
function newWordsOf(args: readonly string[],): NewWords {
  return (function parse(): NewWords {
    /**
     Millicores the command asks for.
     */
    let cpu = 4_000;
    /**
     MiB of memory the command asks for.
     */
    let memory = 8_192;
    /**
     CPU tier word.
     */
    let tier = '';
    /**
     Idle timeout in seconds.
     */
    let ttl = 0;
    /**
     Idle action word the create asked for; Beam's default is stop.
     */
    let idleAction = 'stop';
    /**
     Whether the create asked for automatic resume.
     */
    let autoResume = false;
    /**
     Saved template the machine boots from, empty when none was asked.
     */
    let template = '';
    /**
     Full machine name.
     */
    let name = '';
    /**
     Where the scan of `args` stands.
     */
    let index = 0;
    while (index < args.length) {
      /**
       Current word.
       */
      const word = args[index] ?? '';
      if ((word === '--no-desktop') || (word === '--no-ssh')) {
        index += 1;
        continue;
      }
      if (word === '--auto-resume') {
        autoResume = true;
        index += 1;
        continue;
      }
      if (word === '--no-auto-resume') {
        autoResume = false;
        index += 1;
        continue;
      }
      if (word === '--idle-action') {
        idleAction = args[index + 1] ?? 'stop';
        index += 2;
        continue;
      }
      if (word === '--cpu') {
        cpu = Number(args[index + 1] ?? '0',) * 1_000;
        index += 2;
        continue;
      }
      if (word === '--memory') {
        memory = Number(args[index + 1] ?? '0',);
        index += 2;
        continue;
      }
      if (word === '--cpu-tier') {
        tier = args[index + 1] ?? '';
        index += 2;
        continue;
      }
      if (word === '--ttl') {
        ttl = Number(args[index + 1] ?? '0',);
        index += 2;
        continue;
      }
      if (word === '--image') {
        index += 2;
        continue;
      }
      if (word === '--template') {
        template = args[index + 1] ?? '';
        index += 2;
        continue;
      }
      if (word === '--metadata') {
        index += 2;
        continue;
      }
      name = word;
      index += 1;
    }
    return {
      autoResume,
      cpu,
      idleAction,
      memory,
      name,
      template,
      tier,
      ttl,
    };
  })();
}

/**
 Runs the stand-in's `vm new`.

 @param args - words after `vm new`
 */
async function vmNew(args: readonly string[],): Promise<void> {
  /**
   Parsed flags and name.
   */
  const words = newWordsOf(args,);
  /**
   The world as it stood.
   */
  const world = await readWorld();
  /**
   Remaining account processor quota refusals this scenario answers before a
   create has room.
   */
  if (await changeWorld(function takeQuotaRefusal(current,) {
    /**
     Refusals left before this create.
     */
    const left = current.quotaRefusalsBeforeRoom ?? 0;
    if (left <= 0)
      return [
        current,
        false,
      ] as const;
    return [
      {
        ...current,
        quotaRefusalsBeforeRoom: left - 1,
      },
      true,
    ] as const;
  },)) {
    // Copied from the real Beam answer captured on 2026-12-17 in
    // `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
    process.stderr
      .write('Error: concurrency_limit_reached: cpu quota exceeded\n',);
    process.exitCode = 1;
    return;
  }
  /**
   Exact failure text the case set for this tier, when it set one.
   */
  const failure = world.tierFailures?.[words.tier];
  if (failure !== undefined) {
    process.stderr
      .write(failure,);
    process.exitCode = 1;
    return;
  }
  if (world.machines[words.name] !== undefined) {
    // Copied from the real Beam answer captured in the pilot run's log
    // (the failure of a same-name create beside a standing machine).
    process.stderr
      .write('Error: name already exists\n',);
    process.exitCode = 1;
    return;
  }
  if ((words.template !== '')
    && (world.refuseTemplates
      ?.includes(words.template,)
      === true)) {
    process.stderr
      .write(`Error: template ${words.template} was not found\n`,);
    process.exitCode = 1;
    return;
  }
  if (world.unavailableTiers
    ?.includes(words.tier,)
    === true) {
    process.stderr
      .write(`Error: no spare capacity for the ${words.tier} tier\n`,);
    process.exitCode = 1;
    return;
  }
  /**
   The error-state scenario this world set, when it set one.
   */
  const endsInError = world.newEndsInError;
  /**
   The machine this create makes.
   */
  const machine = recordOf({
    autoResume: words.autoResume,
    cpu: words.cpu,
    ...((endsInError === undefined) ? {} : { error: endsInError.message, }),
    idleAction: words.idleAction,
    memory: words.memory,
    name: words.name,
    status: (endsInError === undefined) ? 'running' : 'error',
    template: words.template,
    tier: words.tier,
    ttl: words.ttl,
  },);
  await editWorld(function addMachine(current,) {
    return {
      ...current,
      machines: {
        ...current.machines,
        [words.name]: machine,
      },
    };
  },);
  if (endsInError !== undefined) {
    if (endsInError.exitStatus === 0) {
      answerJson({ value: machine, },);
      return;
    }
    /**
     The error text the scenario puts in the record.
     */
    const failureMessage = endsInError.message;
    // The real CLI prints `Error: <message>` for a VM whose status is error:
    // installed beam-client 0.2.245 beta9/abstractions/vm/__init__.py:545-546
    // raises the record's error text from VM.wait(), and beta9/cli/vm.py:54-55
    // turns it into a click error line. The message itself is the scenario's.
    process.stderr
      .write(`Error: ${failureMessage}\n`,);
    process.exitCode = 1;
    return;
  }
  if (world.newUnreadableAnswer === true) {
    process.stdout
      .write('not json\n',);
    return;
  }
  if (world.newHangs === true) {
    await writeFile(
      join(
        stateDirectory,
        'new-started',
      ),
      '',
    );
    // The create answers only long after a test has interrupted it, so a test
    // that kills the maker outright leaves no stand-in running for ever.
    setTimeout(
      function endHangingCreate() {
        // The create never answered; this keeps the stand-in's life bounded.
      },
      5_000,
    );
    return;
  }
  answerJson({ value: machine, },);
}

/**
 Runs the stand-in's `vm template` command.

 @param args - words after `template`

 @param world - the world to update
 */
async function vmTemplate({
  args,
  world,
}: {
  readonly args: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   The template subcommand word.
   */
  const subcommand = args[0] ?? '';
  if (subcommand === 'list') {
    if (world.templateListFails !== undefined) {
      process.stderr
        .write(`Error: ${world.templateListFails}\n`,);
      process.exitCode = 1;
      return;
    }
    answerJson({
      value: Object.keys(world.templates ?? {},)
        .map(function templateRecord(name: string,) {
          /**
           Stored value describing this template, a boolean for a planted
           record or an object with its metadata.
           */
          const held = world.templates?.[name];
          /**
           Metadata object describing this template, empty for a boolean planted
           record.
           */
          const metadata: StandInTemplate = ((typeof held) === 'object') ? held : {};
          return {
            name,
            ...((metadata.description === undefined) ? {} : { description: metadata.description, }),
            ...((metadata.createdAtMs === undefined)
              ? {}
              : { created_at: new Date(metadata.createdAtMs,).toISOString(), }),
            ...((metadata.created_at === undefined) ? {} : { created_at: metadata.created_at, }),
          };
        },),
    },);
    return;
  }
  if (subcommand === 'rm') {
    /**
     Template name to remove.
     */
    const name = args[1] ?? '';
    /**
     Stand-in refusal only this named template's removal answers.
     */
    const namedFailure = world.templateRmFailsFor?.[name];
    if (namedFailure !== undefined) {
      process.stderr
        .write(`Error: ${namedFailure}\n`,);
      process.exitCode = 1;
      return;
    }
    if (world.templateRmFails !== undefined) {
      process.stderr
        .write(`Error: ${world.templateRmFails}\n`,);
      process.exitCode = 1;
      return;
    }
    if (world.templateRmHeld === true)
      await heldUntilReleased(stateDirectory,);
    if (world.templateRmLeaves === true) {
      answerJson({ value: { name, }, },);
      return;
    }
    await editWorld(function removeTemplate(current,) {
      /**
       Templates left after removal.
       */
      const templates: Record<string, boolean | StandInTemplate> = { ...current.templates, };
      Reflect.deleteProperty(
        templates,
        name,
      );
      return {
        ...current,
        templates,
      };
    },);
    answerJson({ value: { name, }, },);
    return;
  }
  if (subcommand === 'create') {
    /**
     Template name to save.
     */
    const name = args[2] ?? '';
    if (world.templateCreateFails !== undefined) {
      process.stderr
        .write(`Error: ${world.templateCreateFails}\n`,);
      process.exitCode = 1;
      return;
    }
    /**
     Index of the description option, or -1 when none was passed.
     */
    const descriptionAt = args.indexOf('--description',);
    /**
     Description text passed after the option, empty when none was.
     */
    const description = (descriptionAt === (-1)) ? '' : (args[descriptionAt + 1] ?? '');
    await editWorld(function saveTemplate(current,) {
      return {
        ...current,
        templates: {
          ...current.templates,
          [name]: {
            createdAtMs: Date.now(),
            ...((description === '') ? {} : { description, }),
          },
        },
      };
    },);
    answerJson({ value: { name, }, },);
    return;
  }
  process.stderr
    .write(`Error: the stand-in does not answer vm template ${subcommand}\n`,);
  process.exitCode = 1;
}

/**
 Runs the stand-in's `vm list`.

 @param world - the world to print
 */
async function vmList(world: StandInWorld,): Promise<void> {
  if (world.listHangs === true) {
    // Longer than any listing deadline a case allows, so only a kill ends it.
    await delay(LAST_RESORT_MS,);
    return;
  }
  if (world.listFails !== undefined) {
    process.stderr
      .write(`Error: ${world.listFails}\n`,);
    process.exitCode = 1;
    return;
  }
  if (world.listAnswer !== undefined) {
    process.stdout
      .write(world.listAnswer,);
    return;
  }
  answerJson({
    value: [
      ...Object.values(world.machines,),
      ...(world.extraListRows ?? []),
    ],
  },);
}

/**
 Runs the stand-in's `vm rm`.

 @param args - words after `vm rm`
 
 @param world - the world to update
 */
async function vmRemove({
  args,
  world,
}: {
  readonly args: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  if (world.rmFails === true) {
    process.stderr
      .write('Error: deleting the machine was refused\n',);
    process.exitCode = 1;
    return;
  }
  if (world.rmLeaves === true) {
    process.stdout
      .write('Removing VM...\n✓ VM removed\n',);
    return;
  }
  if (world.rmHeld === true)
    await heldUntilReleased(stateDirectory,);
  await editWorld(function removeMachines(current,) {
    /**
     Machines left after this remove.
     */
    const machines: Record<string, StandInMachine> = { ...current.machines, };
    for (const name of args) {
      Reflect.deleteProperty(
        machines,
        name,
      );
    }
    return {
      ...current,
      machines,
    };
  },);
  process.stdout
    .write('Removing VM...\n✓ VM removed\n',);
}

/**
 The machine name and guest command words parsed from `vm exec`.

 @param args - words after `vm exec`
 
 @returns the machine's full name and the command words
 */
function execWordsOf(args: readonly string[],): {
  readonly name: string;
  readonly command: readonly string[];
} {
  return (function parse(): {
    readonly name: string;
    readonly command: readonly string[];
  } {
    /**
     Where the option scan stands.
     */
    let index = 0;
    /**
     The machine's full name.
     */
    let name = '';
    while (index < args.length) {
      /**
       Current word.
       */
      const word = args[index] ?? '';
      if ((word === '--cwd') || (word === '--timeout')) {
        index += 2;
        continue;
      }
      if (word === '--') {
        index += 1;
        break;
      }
      if (word.startsWith('--',)) {
        index += 1;
        continue;
      }
      name = word;
      index += 1;
      if (args[index] === '--') {
        index += 1;
      }
      break;
    }
    return {
      command: args.slice(index,),
      name,
    };
  })();
}

/**
 Whether a scenario scripted this setup phase's answer.

 @param script - guest phase script text

 @param world - scenario's world

 @returns whether one scripted reply answers this setup phase
 */
function setupReplyScripted({
  script,
  world,
}: {
  readonly script: string;
  readonly world: StandInWorld;
},): boolean {
  if (world.execContainsReplies === undefined)
    return false;
  return world.execContainsReplies
    .some(function matchesSetup(entry,) {
      return script.includes(entry.contains,);
    },);
}

/**
 Reads the claim file path a phase script names, when it carries a start claim.

 @param script - guest phase script body

 @returns the claim path, or {@link NO_CLAIM_PATH} for a script without one
 */
function claimPathFromScript(script: string,): string | typeof NO_CLAIM_PATH {
  /**
   Prefix before the claim path inside a phase script.
   */
  const prefix = "mvm_run_commit_claim_file='";
  /**
   Where the prefix stands in the script.
   */
  const start = script.indexOf(prefix,);
  if (start === (-1))
    return NO_CLAIM_PATH;
  /**
   Where the claim path starts.
   */
  const pathStart = start + prefix.length;
  /**
   Where the closing quote of the claim path stands.
   */
  const end = script.indexOf(
    "'",
    pathStart,
  );
  if (end === (-1))
    return NO_CLAIM_PATH;
  return script.slice(
    pathStart,
    end,
  );
}

/**
 Reads the sending token a phase script exports, or the script's fallback word.

 @param script - guest phase script body

 @returns the token text
 */
function claimTokenFromScript(script: string,): string {
  /**
   Prefix before the exported token inside a phase script.
   */
  const prefix = "export MVM_RUN_COMMIT_CLAIM_TOKEN='";
  /**
   Where the prefix stands in the script.
   */
  const start = script.indexOf(prefix,);
  if (start === (-1))
    return 'claimed';
  /**
   Where the token starts.
   */
  const tokenStart = start + prefix.length;
  /**
   Where the closing quote of the token stands.
   */
  const end = script.indexOf(
    "'",
    tokenStart,
  );
  if (end === (-1))
    return 'claimed';
  return script.slice(
    tokenStart,
    end,
  );
}

/**
 Counts one `test -e` question and answers the count before it.

 @returns zero-based index of this question among those asked
 */
async function nextQuestionIndex(): Promise<number> {
  return await changeWorld(function countQuestion(current,) {
    /**
     Questions already asked.
     */
    const count = current.questionCount ?? 0;
    return [
      {
        ...current,
        questionCount: count + 1,
      },
      count,
    ] as const;
  },);
}

/**
 Counts one claim-token `cat` question and answers the count before it.

 @returns zero-based index of this claim question among those asked
 */
async function nextClaimQuestionIndex(): Promise<number> {
  return await changeWorld(function countClaimQuestion(current,) {
    /**
     Claim questions already asked.
     */
    const count = current.claimQuestionCount ?? 0;
    return [
      {
        ...current,
        claimQuestionCount: count + 1,
      },
      count,
    ] as const;
  },);
}

/**
 Counts one phase sending of a scenario text and answers the count before it.

 @param contains - scenario text matching the phase script

 @returns zero-based index of this sending among matching ones
 */
async function nextPhaseSendIndex(contains: string,): Promise<number> {
  return await changeWorld(function countSending(current,) {
    /**
     Matching sendings already counted.
     */
    const count = current.phaseSendCounts?.[contains] ?? 0;
    return [
      {
        ...current,
        phaseSendCounts: {
          ...current.phaseSendCounts,
          [contains]: count + 1,
        },
      },
      count,
    ] as const;
  },);
}

/**
 Creates one phase script's claim file exclusively, or says another sending
 already holds it or the script carries no claim.

 @param claimPath - guest claim file path, absent when the script has no claim

 @param name - full machine name

 @param token - sending token written into the claim file

 @returns whether this sending claimed the phase, found it taken, or had no claim
 */
async function claimPhaseStart({
  claimPath,
  name,
  token,
}: {
  readonly claimPath: string | typeof NO_CLAIM_PATH;
  readonly name: string;
  readonly token: string;
},): Promise<'claimed' | 'no-claim' | 'taken'> {
  if ((typeof claimPath) === 'symbol')
    return 'no-claim';
  /**
   Host-side path of the guest claim file.
   */
  const path = guestFilePathOf({
    guestPath: claimPath,
    name,
  },);
  try {
    await mkdir(
      dirname(path,),
      { recursive: true, },
    );
    /**
     Exclusively opened claim file, closed after its token is written.
     */
    const handle = await open(
      path,
      'wx',
    );
    await handle.writeFile(`${token}\n`,);
    await handle.close();
    return 'claimed';
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'EEXIST'))
      return 'taken';
    throw error;
  }
}

/**
 Notes that one sending has arrived and does not claim its phase yet, so a start
 question may call its claim absent.

 @param claimPath - guest claim file path, absent when the script has no claim
 */
async function noteClaimHeldBack(claimPath: string | typeof NO_CLAIM_PATH,): Promise<void> {
  if ((typeof claimPath) === 'symbol')
    return;
  await editWorld(function addHeldBack(current,) {
    return {
      ...current,
      claimsHeldBack: [
        ...(current.claimsHeldBack ?? []),
        claimPath,
      ],
    };
  },);
}

/**
 Reads one claim file for a start question, waiting while its sending is still
 being started: mvm asks after a short wait, and on a slow machine the program of
 the sending itself may not run yet.

 @param guestPath - guest claim file path the question names

 @param name - full machine name

 @returns the claim, or {@link NO_SAVED_FILE} once its sending is known to be held back
 */
async function claimOnceItsSendingRuns({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<Buffer | typeof NO_SAVED_FILE> {
  /**
   When this bounded wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    /**
     World as it stands now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    const world = await readWorld();
    /**
     Claim as it stands now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    const saved = await readGuestFile({
      guestPath,
      name,
      world,
    },);
    if ((saved !== NO_SAVED_FILE) || (world.claimsHeldBack ?? []).includes(guestPath,))
      return saved;
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks
    await delay(PHASE_LOOK_MS,);
  }
  return NO_SAVED_FILE;
}

/**
 Records that one phase command actually ran in the stand-in's state.

 @param contains - scenario text naming the phase

 @param token - sending token that ran it
 */
async function recordPhaseRun({
  contains,
  token,
}: {
  readonly contains: string;
  readonly token: string;
},): Promise<void> {
  await mkdir(
    stateDirectory,
    { recursive: true, },
  );
  await appendFile(
    join(
      stateDirectory,
      PHASE_RUNS_FILE,
    ),
    `${contains} ${token}\n`,
  );
}

/**
 Waits until a scenario phase has been sent at least the given number of times.

 @param contains - scenario text matching the phase script

 @param atLeast - number of sendings to see
 */
async function waitForPhaseSends({
  atLeast,
  contains,
}: {
  readonly atLeast: number;
  readonly contains: string;
},): Promise<void> {
  /**
   When this bounded wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    /**
     World as it stands now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    const world = await readWorld();
    if ((world.phaseSendCounts?.[contains] ?? 0) >= atLeast)
      return;
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    await delay(PHASE_LOOK_MS,);
  }
}

/**
 Waits a bounded time for a late sending's claim file to appear.

 @param claimPath - guest claim file path

 @param name - full machine name
 */
async function waitForClaimFile({
  claimPath,
  name,
}: {
  readonly claimPath: string;
  readonly name: string;
},): Promise<void> {
  /**
   When this bounded wait gives up.
   */
  const deadline = Date.now() + PHASE_CLAIM_WAIT_MS;
  /**
   Host-side path of the guest claim file.
   */
  const path = guestFilePathOf({
    guestPath: claimPath,
    name,
  },);
  while (Date.now() < deadline) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one look at a time
      await access(path,);
      return;
    }
    catch (error: unknown) {
      /**
       Whether this look failed only because the claim file is absent yet.
       */
      const absent = Error.isError(error,) && ('code' in error)
        && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'));
      if (!absent)
        throw error;
    }
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks
    await delay(PHASE_LOOK_MS,);
  }
}

/**
 Answers one duplicate sending quietly with the claim-taken status.

 @param asJson - whether the call asked for JSON answers
 */
function answerClaimTaken(asJson: boolean,): void {
  if (!asJson) {
    process.exitCode = PHASE_CLAIM_TAKEN_EXIT_STATUS;
    return;
  }
  answerJson({
    status: PHASE_CLAIM_TAKEN_EXIT_STATUS,
    value: {
      exit_code: PHASE_CLAIM_TAKEN_EXIT_STATUS,
      stderr: '',
      stdout: '',
    },
  },);
}

/**
 Answers one phase sending whose claim won, as a JSON record or as a plain
 streamed answer the way the real command's mode does.

 @param asJson - whether the call asked for JSON answers

 @param reply - status and both streams of the winning sending
 */
function answerPhaseReply({
  asJson,
  reply,
}: {
  readonly asJson: boolean;
  readonly reply: {
    readonly exit_code: number;
    readonly stderr: string;
    readonly stdout: string;
  };
},): void {
  if (!asJson) {
    process.stdout
      .write(reply.stdout,);
    process.stderr
      .write(`${reply.stderr}${BEAM_STREAM_END_MARKER}`,);
    process.exitCode = reply.exit_code;
    return;
  }
  answerJson({
    status: reply.exit_code,
    value: reply,
  },);
}

/**
 Runs the stand-in's `vm exec`.

 @param args - words after `vm exec`
 
 @param asJson - whether the call asked for JSON answers, as the real command's JSON mode does
 */
async function vmExec({
  args,
  asJson,
}: {
  readonly args: readonly string[];
  readonly asJson: boolean;
},): Promise<void> {
  /**
   Machine name and guest command words.
   */
  const {
    command,
    name,
  } = execWordsOf(args,);
  /**
   The world as it stood.
   */
  const world = await readWorld();
  /**
   Whatever this command wrote on standard input.
   */
  const input = await readStdin();
  /**
   Guest path a script-writing command writes, empty when this is no such command.
   */
  const scriptWritePath = ((command[0] === 'sh')
    && (command[1] === '-c')
    && (command[2] === 'umask 077; cat > "$1"')
    && (command[3] === 'sh')
    && ((typeof command[4]) === 'string'))
    ? (command[4] as string)
    : '';
  if (scriptWritePath !== '') {
    await writeGuestFile({
      bytes: input,
      guestPath: scriptWritePath,
      name,
    },);
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: '',
      },
    },);
    return;
  }
  if ((command[0] === 'rm')
    && (command[1] === '--force')
    && (command[2] === '--')
    && ((typeof command[3]) === 'string')) {
    await removeGuestFile({
      guestPath: command[3],
      name,
    },);
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: '',
      },
    },);
    return;
  }
  /**
   Claim token an `env` prefix word hands this command, empty when none does.
   */
  const envTokenWord = claimTokenWordOf(command,);
  /**
   Words after the `env` prefix, or all words when none stands.
   */
  const scriptWords = scriptWordsOf(command,);
  /**
   Script this command runs through a shell.
   */
  const script = await scriptTextOfCommand({
    command,
    name,
    scriptWords,
    world,
  },);
  /**
   The scripted client-gone scenario, when its command matches.
   */
  const clientGone = world.clientEndsWithGoneWords;
  /**
   Command words and the script read from its file, as one line for matching scenarios.
   */
  const commandText = [
    command.join(' ',),
    script,
  ].join(' ',);
  if ((clientGone !== undefined)
    && ((clientGone.whenCommandIncludes === undefined)
      || commandText.includes(clientGone.whenCommandIncludes,))) {
    /**
     The machine change the scenario makes after the client failure.
     */
    const { machineAfter, } = clientGone;
    /**
     Whether the scenario removes the machine from Beam's listing.
     */
    const removes = machineAfter?.remove === true;
    /**
     Status the scenario leaves the machine with.
     */
    const statusAfter = machineAfter?.status;
    /**
     Reason the scenario leaves on the machine record.
     */
    const errorAfter = machineAfter?.error;
    /**
     Stop reason the scenario leaves on the machine record.
     */
    const stopReasonAfter = machineAfter?.stopReason;
    if (machineAfter !== undefined) {
      await editWorld(function changeMachineAfterClientGone(current,) {
        /**
         Machine record the scenario changes, when the world holds it.
         */
        const held = current.machines[name];
        /**
         Machines after this change.
         */
        const machines = { ...current.machines, };
        if (removes) {
          Reflect.deleteProperty(
            machines,
            name,
          );
        }
        else if (held !== undefined) {
          machines[name] = {
            ...held,
            ...((statusAfter === undefined) ? {} : { status: statusAfter, }),
            ...((errorAfter === undefined) ? {} : { error: errorAfter, }),
            ...((stopReasonAfter === undefined) ? {} : { stop_reason: stopReasonAfter, }),
          };
        }
        return {
          ...current,
          machines,
        };
      },);
    }
    if (!asJson) {
      process.stderr
        .write(`${clientGone.outputStderr ?? ''}${BEAM_STREAM_END_MARKER}`,);
    }
    process.stderr
      .write('! Unable to cancel process 1076: <_InactiveRpcError of RPC that terminated with:\n        status = StatusCode.DEADLINE_EXCEEDED\n        details = "Deadline Exceeded"\n>\n✗ sandbox process manager address unavailable\n',);
    process.exitCode = 1;
    return;
  }
  /**
   Scenario whose command phase leaves this machine gone just after answering.
   */
  const machineEnds = world.machineEndsAfterCommand;
  /**
   Whether this very exec is the command that ends the machine.
   */
  const endsThisCommand = (machineEnds !== undefined)
    && ((machineEnds.whenCommandIncludes === undefined)
      || commandText.includes(machineEnds.whenCommandIncludes,));
  if ((machineEnds !== undefined) && endsThisCommand) {
    /**
     The machine change this scenario makes.
     */
    const { machineAfter, } = machineEnds;
    /**
     Whether the scenario removes the machine from Beam's listing.
     */
    const removes = machineAfter.remove === true;
    /**
     Status the scenario leaves the machine with.
     */
    const statusAfter = machineAfter.status;
    /**
     Reason the scenario leaves on the machine record.
     */
    const errorAfter = machineAfter.error;
    /**
     Stop reason the scenario leaves on the machine record.
     */
    const stopReasonAfter = machineAfter.stopReason;
    await editWorld(function changeMachineAfterCommand(current,) {
      /**
       Machine record the scenario changes, when the world holds it.
       */
      const held = current.machines[name];
      /**
       Machines after this change.
       */
      const machines = { ...current.machines, };
      if (removes) {
        Reflect.deleteProperty(
          machines,
          name,
        );
      }
      else if (held !== undefined) {
        machines[name] = {
          ...held,
          ...((statusAfter === undefined) ? {} : { status: statusAfter, }),
          ...((errorAfter === undefined) ? {} : { error: errorAfter, }),
          ...((stopReasonAfter === undefined) ? {} : { stop_reason: stopReasonAfter, }),
        };
      }
      /**
       World after this machine change, without the scenario when it answers once.
       */
      const next: StandInWorld = {
        ...current,
        machines,
      };
      if (machineEnds.once === true) {
        Reflect.deleteProperty(
          next,
          'machineEndsAfterCommand',
        );
      }
      return next;
    },);
    await mkdir(
      join(
        stateDirectory,
        'ended-machines',
      ),
      { recursive: true, },
    );
    await writeFile(
      join(
        stateDirectory,
        'ended-machines',
        name,
      ),
      '',
    );
  }
  if (!endsThisCommand) {
    /**
     Whether an earlier command ended this machine before this exec.
     */
    let ended = true;
    try {
      await access(join(
        stateDirectory,
        'ended-machines',
        name,
      ),);
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT')))
        throw error;
      ended = false;
    }
    if (ended) {
      // Stand-in failure for an exec on a machine Beam no longer names; the
      // words are made up for this stand-in.
      answerJson({
        status: 1,
        value: {
          exit_code: 1,
          stderr: `Error: machine ${name} was not found\n`,
          stdout: '',
        },
      },);
      return;
    }
  }
  /**
   Whether the scripted refusal names no command or names this one.
   */
  const refusalMatches = (world.execRefusalContains === undefined)
    ? true
    : [
      ...command,
      script,
    ]
      .join(' ',)
      .includes(world.execRefusalContains,);
  /**
   Whether this exec is the scenario's refused long-output command.
   */
  const refusalApplies = (world.execRefusal !== undefined)
    && refusalMatches;
  if (refusalApplies) {
    if (world.execRefusalStdout !== undefined) {
      process.stdout
        .write(world.execRefusalStdout,);
    }
    if (world.execRefusalStderr !== undefined) {
      process.stderr
        .write(world.execRefusalStderr,);
    }
    process.stderr
      .write(world.execRefusal,);
    process.exitCode = 1;
    return;
  }
  /**
   The machine this command targets, when the world holds one under that name.
   */
  const target = world.machines[name];
  if ((target !== undefined) && ((target.status === 'paused') || (target.status === 'stopped'))) {
    if (!target.spec
      .auto_resume) {
      // Copied from the installed beam-client 0.2.245:
      // beta9/abstractions/vm/__init__.py:843, raised when auto_resume is off.
      process.stderr
        .write(`VM is not running. Start it with: beam vm start ${name}\n`,);
      process.exitCode = 1;
      return;
    }
    await editWorld(function resumeMachine(current,) {
      /**
       Current record of the machine this exec wakes.
       */
      const held = current.machines[name];
      if (held === undefined)
        return current;
      return {
        ...current,
        machines: {
          ...current.machines,
          [name]: {
            ...held,
            status: 'running',
          },
        },
      };
    },);
  }
  /**
   Whether the case itself says how this phase starts.
   */
  const startIsScripted = (world.phaseSends ?? []).some(function namesPhase(entry,) {
    return script.includes(entry.contains,);
  },);
  if ((!startIsScripted) && ((await claimPhaseStart({
    claimPath: claimPathFromScript(script,),
    name,
    token: (envTokenWord === '')
      ? claimTokenFromScript(script,)
      : envTokenWord.slice('MVM_RUN_COMMIT_CLAIM_TOKEN='.length,),
  },)) === 'taken')) {
    answerClaimTaken(asJson,);
    return;
  }
  if (world.execContainsReplies !== undefined) {
    /**
     Reply matching this command body, when one is scripted.
     */
    const entry = world.execContainsReplies
      .find(function matches(reply,) {
        return script.includes(reply.contains,);
      },);
    if (entry !== undefined) {
      if (!asJson) {
        process.stdout
          .write(entry.stdout,);
        process.stderr
          .write(`${entry.stderr}${BEAM_STREAM_END_MARKER}`,);
      }
      process.exitCode = entry.exit_code;
      if (asJson) {
        answerJson({
          status: entry.exit_code,
          value: {
            exit_code: entry.exit_code,
            stderr: entry.stderr,
            stdout: entry.stdout,
          },
        },);
      }
      return;
    }
  }
  /**
   Spam scenario the case wrote, when its command matched.
   */
  const { execLineSpam, } = world;
  if ((!asJson)
    && (execLineSpam !== undefined)
    && ((execLineSpam.contains === undefined)
      || commandText.includes(execLineSpam.contains,))) {
    /**
     Whether the case released this stand-in's hold.
     */
    let released = false;
    while (!released) {
      process.stdout
        .write(execLineSpam.line,);
      try {
        // oxlint-disable-next-line no-await-in-loop -- one look for the release between lines
        await access(join(
          stateDirectory,
          'holds-released',
        ),);
        released = true;
      }
      catch (error: unknown) {
        if (!(Error.isError(error,) && ('code' in error)
          && (error.code === 'ENOENT')))
          throw error;
      }
      if (!released) {
        // oxlint-disable-next-line no-await-in-loop -- one pause between spam lines
        await delay(execLineSpam.delayMs,);
      }
    }
    process.stderr
      .write(BEAM_STREAM_END_MARKER,);
    return;
  }
  /**
   Repeated output scenario the case wrote, when its command matched.
   */
  const { execRepeatedOutput, } = world;
  if ((!asJson)
    && (execRepeatedOutput !== undefined)
    && ((execRepeatedOutput.contains === undefined)
      || commandText.includes(execRepeatedOutput.contains,))) {
    for (let index = 0; index < execRepeatedOutput.repeats; index += 1) {
      process.stdout
        .write(execRepeatedOutput.chunk,);
      process.stderr
        .write(execRepeatedOutput.chunk,);
    }
    await delay(500,);
    await writeFile(
      join(
        stateDirectory,
        'stream-written',
      ),
      '',
    );
    await heldUntilReleased(stateDirectory,);
    process.stderr
      .write(BEAM_STREAM_END_MARKER,);
    return;
  }
  /**
   Streaming byte scenario the case wrote, when it matched no earlier scenario.
   */
  const { execBytes, } = world;
  if ((execBytes !== undefined)
    && ((execBytes.contains === undefined)
      || commandText.includes(execBytes.contains,))) {
    /**
     Bytes this scenario answers on both streams.
     */
    const out = Buffer.from(
      execBytes.stdoutBase64,
      'base64',
    );
    /**
     Error bytes this scenario answers.
     */
    const errorOut = Buffer.from(
      execBytes.stderrBase64,
      'base64',
    );
    if (asJson) {
      answerJson({
        status: execBytes.exit_code,
        value: {
          exit_code: execBytes.exit_code,
          stderr: errorOut.toString('utf8',),
          stdout: out.toString('utf8',),
        },
      },);
      return;
    }
    if (execBytes.holdAfterFirstStdoutLine === true) {
      /**
       End of the first line, newline included, or the whole output when there is none.
       */
      const newline = out.indexOf(10,);
      /**
       First line, sent before the hold.
       */
      const first = ((newline) === (-1))
        ? out
        : out.subarray(
          0,
          newline + 1,
        );
      process.stdout
        .write(first,);
      await heldUntilReleased(stateDirectory,);
      /**
       Output after the first line, sent after the hold releases.
       */
      const rest = ((newline) === (-1))
        ? Buffer.alloc(0,)
        : out.subarray(newline + 1,);
      process.stdout
        .write(rest,);
      process.stderr
        .write(errorOut,);
    }
    else if (execBytes.holdAfterFirstStderrLine === true) {
      process.stdout
        .write(out,);
      /**
       End of the first stderr line, newline included, or the whole error when there is none.
       */
      const newline = errorOut.indexOf(10,);
      /**
       First stderr line, sent before the hold.
       */
      const first = ((newline) === (-1))
        ? errorOut
        : errorOut.subarray(
          0,
          newline + 1,
        );
      process.stderr
        .write(first,);
      await heldUntilReleased(stateDirectory,);
      /**
       Error after the first line, sent after the hold releases.
       */
      const rest = ((newline) === (-1))
        ? Buffer.alloc(0,)
        : errorOut.subarray(newline + 1,);
      process.stderr
        .write(rest,);
    }
    else {
      process.stdout
        .write(out,);
      process.stderr
        .write(errorOut,);
    }
    process.stderr
      .write(BEAM_STREAM_END_MARKER,);
    process.exitCode = execBytes.exit_code;
    return;
  }
  /**
   Whether a scenario scripted this setup phase's answer.
   */
  const setupReplyAlreadyScripted = setupReplyScripted({
    script,
    world,
  },);
  if ((script.includes('mvm-run-commit-setup-phase',)) && (!setupReplyAlreadyScripted)) {
    if (asJson)
      answerJson({
        status: 0,
        value: {
          exit_code: 0,
          stderr: '',
          stdout: '',
        },
      },);
    return;
  }
  /**
   Words of a command read through a shell: the shell, its option and the line.
   */
  const [
    shell,
    option,
    shellLine = '',
  ] = command;
  /**
   Prefix a claim-exists `test -e` command starts with.
   */
  const testPrefix = "test -e '";
  if ((shell === 'sh')
    && (option === '-c')
    && shellLine.startsWith(testPrefix,)
    && shellLine.endsWith("'",)) {
    /**
     Zero-based index of this start question.
     */
    const questionIndex = await nextQuestionIndex();
    if ((world.questionHangsTimes !== undefined)
      && (questionIndex < world.questionHangsTimes)) {
      await heldUntilReleased(stateDirectory,);
      return;
    }
    /**
     Guest path the test names, without its quotes.
     */
    const guestPath = shellLine.slice(
      testPrefix.length,
      -1,
    );
    /**
     Saved claim file, or the absent sentinel.
     */
    const saved = await claimOnceItsSendingRuns({
      guestPath,
      name,
    },);
    if (saved === NO_SAVED_FILE) {
      answerJson({
        status: 1,
        value: {
          exit_code: 1,
          stderr: '',
          stdout: '',
        },
      },);
      return;
    }
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: '',
      },
    },);
    return;
  }
  /**
   Prefix a status-read `cat` command starts with.
   */
  const catPrefix = "cat -- '";
  if ((shell === 'sh')
    && (option === '-c')
    && shellLine.startsWith(catPrefix,)
    && shellLine.endsWith("'",)) {
    /**
     Path the command reads, without its closing quote.
     */
    const guestPath = shellLine.slice(
      catPrefix.length,
      -1,
    );
    if (guestPath.length > 0) {
      if (world.claimQuestionHangsTimes !== undefined) {
        /**
         Zero-based index of this claim-token question.
         */
        const claimQuestionIndex = await nextClaimQuestionIndex();
        if (claimQuestionIndex < world.claimQuestionHangsTimes) {
          await heldUntilReleased(stateDirectory,);
          return;
        }
      }
      /**
       Content saved by a push or a scenario.
       */
      const saved = await readGuestFile({ 
        guestPath,
        name,
        world,
      },);
      if (saved === NO_SAVED_FILE) {
        answerJson({
          status: 1,
          value: {
            exit_code: 1,
            stderr: `cat: ${guestPath}: No such file or directory\n`,
            stdout: '',
          },
        },);
        return;
      }
      answerJson({
        value: {
          exit_code: 0,
          stderr: '',
          stdout: saved.toString('utf8',),
        },
      },);
      return;
    }
  }
  if ((world.execFailsOn !== undefined)
    && ((command[2] === world.execFailsOn) || (script === world.execFailsOn))) {
    answerJson({
      status: 1,
      value: {
        exit_code: 1,
        stderr: 'guest command failed\n',
        stdout: '',
      },
    },);
    return;
  }
  if ((command[0] === 'sh')
    && ((command[1] === '-c')
      && ((command[2] === 'cat > "$1"')
        && ((command[3] === 'sh') && ((typeof command[4]) === 'string'))))) {
    /**
     Guest path the push writes.
     */
    const guestPath = (command[4] as string);
    await writeGuestFile({
      bytes: input,
      guestPath,
      name,
    },);
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: '',
      },
    },);
    return;
  }
  if ((command[0] === 'sh')
    && ((command[1] === '-c')
      && ((command[2] === 'exec gzip -dc > "$1"')
        && ((command[3] === 'sh') && ((typeof command[4]) === 'string'))))) {
    /**
     Guest path the compressed push writes after decompression.
     */
    const guestPath = (command[4] as string);
    /**
     Decompressed host range.
     */
    const decompressed = await gunzipBuffer(input,);
    await writeGuestFile({
      bytes: decompressed,
      guestPath,
      name,
    },);
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: '',
      },
    },);
    return;
  }
  if ((command[0] === 'sh')
    && ((command[1] === '-c')
      && ((command[2] === 'dest=$1; shift; cat -- "$@" > "$dest" && rm --force -- "$@"')
        && ((command[3] === 'mvm-push-join') && ((typeof command[4]) === 'string'))))) {
    /**
     Destination path the join writes.
     */
    const guestPath = (command[4] as string);
    /**
     Range paths to join and remove.
     */
    const partPaths = command.slice(5,);
    /**
     Joined bytes, built as ranges are read.
     */
    const parts: Buffer[] = [];
    /**
     Whether every range existed and was joined.
     */
    let joined = true;
    for (const partPath of partPaths) {
      /**
       Saved range content.
       */
      // oxlint-disable-next-line no-await-in-loop -- one range file per part, read in order
      const saved = await readGuestFile({
        guestPath: partPath,
        name,
        world,
      },);
      if (saved === NO_SAVED_FILE) {
        joined = false;
        break;
      }
      parts.push(saved,);
    }
    if (!joined) {
      answerJson({
        status: 1,
        value: {
          exit_code: 1,
          stderr: 'join: a pushed range was missing\n',
          stdout: '',
        },
      },);
      return;
    }
    await writeGuestFile({
      bytes: Buffer.concat(parts,),
      guestPath,
      name,
    },);
    for (const partPath of partPaths) {
      // oxlint-disable-next-line no-await-in-loop -- one range file removed after the join
      await removeGuestFile({
        guestPath: partPath,
        name,
      },);
    }
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: '',
      },
    },);
    return;
  }
  if ((command[0] === 'sh')
    && ((command[1] === '-c')
      && ((command[2] === 'rm --force -- "$@"')
        && (command[3] === 'mvm-push-ranges')))) {
    for (const partPath of command.slice(4,)) {
      // oxlint-disable-next-line no-await-in-loop -- one temporary range removed after a failed push
      await removeGuestFile({
        guestPath: partPath,
        name,
      },);
    }
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: '',
      },
    },);
    return;
  }
  /**
   First word, second word and third word of the command.
   */
  const [firstWord, secondWord,] = command;
  if ((firstWord === 'stat')
    && (secondWord === '--format=%s')
    && (command[2] === '--')
    && ((typeof command[3]) === 'string')) {
    /**
     Guest path the pull measures.
     */
    const [guestPath,] = command.slice(3,);
    if (guestPath === undefined)
      throw new Error('the stand-in stat command named no path');
    /**
     Content saved by an earlier push.
     */
    const saved = await readGuestFile({
      guestPath,
      name,
      world,
    },);
    if (saved === NO_SAVED_FILE) {
      answerJson({
        status: 1,
        value: {
          exit_code: 1,
          stderr: `stat: cannot statx '${guestPath}': No such file or directory\n`,
          stdout: '',
        },
      },);
      return;
    }
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: `${String(world.sizeReadBeforeTheFileGrew ?? saved.length,)}\n`,
      },
    },);
    return;
  }
  if ((command[0] === 'sh')
    && (command[1] === '-c')
    && (command[2] === `dd if="$1" bs=${String(GUEST_PULL_CHUNK_BYTES,)} skip="$2" count=1 iflag=fullblock status=none | gzip -c | base64`)
    && (command[3] === 'sh')
    && ((typeof command[4]) === 'string')
    && ((typeof command[5]) === 'string')) {
    /**
     Guest path the pull reads and block index it asks for.
     */
    const [guestPath, blockWord,] = command.slice(4,);
    if ((guestPath === undefined) || (blockWord === undefined))
      throw new Error('the stand-in dd command named no path or block');
    /**
     Block index the pull reads.
     */
    const block = Math.trunc(Number(blockWord,),);
    /**
     Content saved by an earlier push.
     */
    const saved = await readGuestFile({
      guestPath,
      name,
      world,
    },);
    if (saved === NO_SAVED_FILE) {
      answerJson({
        status: 1,
        value: {
          exit_code: 1,
          stderr: `dd: failed to open '${guestPath}': No such file or directory\n`,
          stdout: '',
        },
      },);
      return;
    }
    /**
     The saved bytes.
     */
    const bytes = saved;
    /**
     Where one chunk begins.
     */
    const start = block * GUEST_PULL_CHUNK_BYTES;
    /**
     Where one chunk ends.
     */
    const end = start + GUEST_PULL_CHUNK_BYTES;
    /**
     One chunk of them.
     */
    const chunk = bytes.subarray(
      start,
      end,
    );
    /**
     Piece the case lets come back empty, as when `dd` failed inside its pipeline.
     */
    const emptyPiece = world.pieceThatComesEmpty;
    if ((emptyPiece !== undefined) && (emptyPiece.piece === block)
      && ((await pieceReadsSoFar({
        blockWord,
        guestPath,
      },)) <= emptyPiece.times)) {
      answerJson({
        value: {
          exit_code: 0,
          stderr: `dd: error reading '${guestPath}': Input/output error\n`,
          stdout: `${(await gzipBuffer(Buffer.alloc(0,),))
            .toString('base64',)}\n`,
        },
      },);
      return;
    }
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: `${(await gzipBuffer(chunk,))
          .toString('base64',)}\n`,
      },
    },);
    return;
  }
  /**
   Scenario entry that models the first or later sendings of this phase.
   */
  const phaseEntry = world.phaseSends
    ?.find(function matchesPhase(entry,) {
      return script.includes(entry.contains,);
    },);
  if (phaseEntry !== undefined) {
    /**
     Zero-based index of this sending among matching ones.
     */
    const sendIndex = await nextPhaseSendIndex(phaseEntry.contains,);
    /**
     Claim file path the script carries, when it carries one.
     */
    const claimPath = claimPathFromScript(script,);
    /**
     Sending token the script exports or its environment word carries.
     */
    const token = (envTokenWord === '')
      ? claimTokenFromScript(script,)
      : envTokenWord.slice('MVM_RUN_COMMIT_CLAIM_TOKEN='.length,);
    /**
     Reply the winning sending answers with.
     */
    const reply = phaseEntry.reply ?? {
      exit_code: 0,
      stderr: '',
      stdout: '',
    };
    if (((phaseEntry.behavior === 'never-starts') && (sendIndex === 0))
      || (phaseEntry.behavior === 'never-starts-always')) {
      await noteClaimHeldBack(claimPath,);
      await heldUntilReleased(stateDirectory,);
      return;
    }
    if ((phaseEntry.behavior === 'silent-started') && (sendIndex === 0)) {
      /**
       Result of this sending's claim.
       */
      const claim = await claimPhaseStart({
        claimPath,
        name,
        token,
      },);
      if (claim === 'taken') {
        answerClaimTaken(asJson,);
        return;
      }
      await heldUntilReleased(stateDirectory,);
      await recordPhaseRun({
        contains: phaseEntry.contains,
        token,
      },);
      answerPhaseReply({
        asJson,
        reply,
      },);
      return;
    }
    if (phaseEntry.behavior === 'first-holds-second-fails') {
      if (sendIndex === 0) {
        await noteClaimHeldBack(claimPath,);
        await waitForPhaseSends({
          atLeast: 2,
          contains: phaseEntry.contains,
        },);
        /**
         Result of the long first sending's claim.
         */
        const claim = await claimPhaseStart({
          claimPath,
          name,
          token,
        },);
        if (claim === 'taken') {
          answerClaimTaken(asJson,);
          return;
        }
        await heldUntilReleased(stateDirectory,);
        await recordPhaseRun({
          contains: phaseEntry.contains,
          token,
        },);
        answerPhaseReply({
          asJson,
          reply,
        },);
        return;
      }
      if ((typeof claimPath) === 'string')
        await waitForClaimFile({
          claimPath,
          name,
        },);
      if (asJson) {
        answerJson({
          status: 1,
          value: {
            exit_code: 1,
            stderr: '',
            stdout: '',
          },
        },);
        return;
      }
      process.exitCode = 1;
      return;
    }
    if (phaseEntry.behavior === 'starts-late') {
      if (sendIndex === 0) {
        await noteClaimHeldBack(claimPath,);
        await waitForPhaseSends({
          atLeast: 2,
          contains: phaseEntry.contains,
        },);
        /**
         Result of the late first sending's claim.
         */
        const claim = await claimPhaseStart({
          claimPath,
          name,
          token,
        },);
        if (claim === 'taken') {
          answerClaimTaken(asJson,);
          return;
        }
        await recordPhaseRun({
          contains: phaseEntry.contains,
          token,
        },);
        answerPhaseReply({
          asJson,
          reply,
        },);
        return;
      }
      if ((typeof claimPath) === 'string')
        await waitForClaimFile({
          claimPath,
          name,
        },);
      /**
       Result of the second sending's claim after the first started.
       */
      const claim = await claimPhaseStart({
        claimPath,
        name,
        token,
      },);
      if (claim === 'taken') {
        answerClaimTaken(asJson,);
        return;
      }
      await recordPhaseRun({
        contains: phaseEntry.contains,
        token,
      },);
      answerPhaseReply({
        asJson,
        reply,
      },);
      return;
    }
    /**
     Result of a later or ordinary sending's claim.
     */
    const claim = await claimPhaseStart({
      claimPath,
      name,
      token,
    },);
    if (claim === 'taken') {
      answerClaimTaken(asJson,);
      return;
    }
    await recordPhaseRun({
      contains: phaseEntry.contains,
      token,
    },);
    answerPhaseReply({
      asJson,
      reply,
    },);
    return;
  }
  if (world.execHeld === true)
    await heldUntilReleased(stateDirectory,);
  /**
   Reply scenario for a general command.
   */
  const reply = world.execReply ?? {
    exit_code: 0,
    stderr: '',
    stdout: '',
  };
  if (!asJson) {
    process.stdout
      .write(reply.stdout,);
    process.stderr
      .write(`${reply.stderr}${BEAM_STREAM_END_MARKER}`,);
    if (world.execLeavesChildHoldingPipes === true) {
      /**
       Script that holds the inherited pipes until the case writes its release file.
       */
      const holdingChildScript = "const fs=require('node:fs');const timer=setInterval(()=>{if(fs.existsSync(process.argv[1])){clearInterval(timer);fs.writeFileSync(process.argv[2],'');}},50);";
      spawn(
        process.execPath,
        [
          '-e',
          holdingChildScript,
          join(
            stateDirectory,
            'holds-released',
          ),
          join(
            stateDirectory,
            'holding-child-done',
          ),
        ],
        {
          stdio: [
            'ignore',
            'inherit',
            'inherit',
          ],
        },
      )
        .unref();
    }
    process.exitCode = reply.exit_code;
    return;
  }
  answerJson({
    status: reply.exit_code,
    value: {
      exit_code: reply.exit_code,
      stderr: reply.stderr,
      stdout: reply.stdout,
    },
  },);
}

/**
 Runs the stand-in's `vm fork`.

 @param args - words after `vm fork`
 */
async function vmFork(args: readonly string[],): Promise<void> {
  /**
   The world as it stood.
   */
  const world = await readWorld();
  /**
   Source and destination names.
   */
  const [source, destination,] = args;
  if ((source === undefined) || (destination === undefined)) {
    process.stderr
      .write('Error: vm fork needs a source and a destination\n',);
    process.exitCode = 1;
    return;
  }
  /**
   Source record, which the fork copies.
   */
  const original = world.machines[source];
  if (original === undefined) {
    process.stderr
      .write('Error: no such VM\n',);
    process.exitCode = 1;
    return;
  }
  /**
   Forked record.
   */
  const forked: StandInMachine = {
    ...original,
    id: 'vm-standin-forked-0123456789ab',
    name: destination,
  };
  await editWorld(function addFork(current,) {
    return {
      ...current,
      machines: {
        ...current.machines,
        [destination]: forked,
      },
    };
  },);
  answerJson({ value: forked, },);
}

/**
 Reads the sandbox identifier of `container exec`.

 @param args - words after `container exec`

 @returns the sandbox identifier
 */
function containerExecIdOf(args: readonly string[],): string {
  for (let index = 0; index < args.length; index += 1) {
    /**
     Current word.
     */
    const word = args[index] ?? '';
    if ((word === '--cwd') || (word === '--timeout')) {
      index += 1;
      continue;
    }
    if (word === '--')
      continue;
    if (word.startsWith('--',))
      continue;
    return word;
  }
  return '';
}

/**
 Runs the stand-in's `container exec`.

 @param args - words after `container exec`
 */
async function containerExec(args: readonly string[],): Promise<void> {
  /**
   Sandbox identifier the command runs in.
   */
  const containerId = containerExecIdOf(args,);
  /**
   The world as it stood.
   */
  const world = await readWorld();
  if (world.containers?.[containerId] === undefined) {
    process.stderr
      .write(`Error: no such container ${containerId}\n`,);
    process.exitCode = 1;
    return;
  }
  if (world.containerExecHeld === true)
    await heldUntilReleased(stateDirectory,);
  /**
   Reply scenario for a general command.
   */
  const reply = world.containerExecReply ?? {
    exit_code: 0,
    stderr: '',
    stdout: '',
  };
  // The stand-in's own words: it runs no shell, and the command is recorded in
  // the call log above so a case can see what mvm sent.
  process.stdout
    .write(reply.stdout,);
  process.stderr
    .write(reply.stderr,);
  process.exitCode = reply.exit_code;
}

/**
 Runs the stand-in's `container list`.

 @param world - the world to print
 */
function containerList(world: StandInWorld,): void {
  answerJson({ value: Object.values(world.containers ?? {},), },);
}

/**
 Runs the stand-in's `container stop`.

 @param args - words after `container stop`

 @param world - the world to update
 */
async function containerStop({
  args,
  world,
}: {
  readonly args: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Container identifiers the world refuses to stop.
   */
  const refusedIds = new Set(world.containerStopFailsFor,);
  /**
   Whether this stop is one the world refuses.
   */
  const refusing = (world.containerStopFails === true)
    || args.some(function refused(id,) {
      return refusedIds.has(id,);
    },);
  if (refusing) {
    process.stderr
      .write('Error: stopping the container was refused\n',);
    process.exitCode = 1;
    return;
  }
  await editWorld(function stopContainers(current,) {
    /**
     Containers left after this stop.
     */
    const containers: Record<string, StandInContainer> = { ...current.containers, };
    for (const id of args) {
      Reflect.deleteProperty(
        containers,
        id,
      );
    }
    return {
      ...current,
      containers,
    };
  },);
}

/**
 Runs the stand-in's `container cp` for a download.

 @param args - words after `container cp`

 @param world - the world holding scenario file contents
 */
async function containerCopy({
  args,
  world,
}: {
  readonly args: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Source and destination words.
   */
  const [source, destination,] = args;
  if ((source === undefined) || (destination === undefined)
    || (!source.includes(':',))) {
    process.stderr
      .write('Error: the stand-in copies only out of a container\n',);
    process.exitCode = 1;
    return;
  }
  /**
   Guest path after the container identifier.
   */
  const guestPath = source.slice(source.indexOf(':',) + 1,);
  /**
   Scenario content of that guest path, empty when the case set none.
   */
  const content = world.containerFileContents?.[guestPath] ?? '';
  await mkdir(
    dirname(destination,),
    { recursive: true, },
  );
  await writeFile(
    destination,
    content,
  );
}

//endregion Commands

/**
 What a real build of the CachyOS image answered when nothing switched Beam's
 Python step off, cut to the lines that say why. Captured from a
 `beam image build --dockerfile` against Beam on 2026-12-23.
 */
const PYTHON_STEP_FAILURE = '/bin/sh: line 1: apt-get: command not found\nError: while running runtime: exit status 127\nBuild failed: build container exited with code 1';

/**
 Finds the Containerfile and the Python switch of one `image build`, from
 either way the real command takes: `--dockerfile`, which has no switch, or a
 handler `file.py:name` read from the folder the command runs in. The stand-in
 runs no Python: it reads the handler's two lines.

 @param args - words after `image build`

 @returns the Containerfile's path, the handler's text (empty with
 `--dockerfile`) and whether Python is left out
 */
async function imageBuildSource(args: readonly string[],): Promise<{
  readonly dockerfile: string;
  readonly handler: string;
  readonly ignoresPython: boolean;
}> {
  /**
   Where `--dockerfile` stands.
   */
  const flagAt = args.indexOf('--dockerfile',);
  if (flagAt !== (-1)) {
    return {
      dockerfile: args[flagAt + 1] ?? '',
      handler: '',
      ignoresPython: false,
    };
  }
  /**
   File part of the handler word, relative to the folder the command runs in.
   */
  const [handlerFile,] = (args[0] ?? '').split(':',);
  /**
   The handler's text.
   */
  const handler = await readFile(
    resolve(handlerFile ?? '',),
    'utf8',
  );
  /**
   Path the handler gives `Image.from_dockerfile`.
   */
  const [, named,] = handler.split('"',);
  return {
    dockerfile: resolve(named ?? '',),
    handler,
    ignoresPython: handler.split('\n',)
      .includes('image.ignore_python = True',),
  };
}

/**
 File name of the handler mvm asks for a container sandbox through.
 */
const CONTAINER_HANDLER = 'mvm_beam_container.py';

/**
 Whether a parsed ask file holds the fields mvm's handler reads.

 @param value - parsed JSON

 @returns whether it is an ask for a container sandbox

 @example
 ```ts
 isContainerAsk(JSON.parse(text));
 ```
 */
function isContainerAsk(value: unknown,): value is StandInContainerAsk {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('name' in value)
    && ('tier' in value)
    && ('image_id' in value)
    && ('ttl_seconds' in value);
}

/**
 Stands in for the handler that makes a container sandbox when `image build`
 imports it. The stand-in runs no Python: it reads the ask file the handler reads
 and writes the answer file the handler writes, as real asks of 2026-12-25 did.
 */
async function containerThroughTheHandler(): Promise<void> {
  /**
   What the handler was asked to make.
   */
  const ask: unknown = JSON.parse(await readFile(
    resolve('ask.json',),
    'utf8',
  ),);
  if (!isContainerAsk(ask,))
    throw new Error('the ask file holds no ask for a container sandbox',);
  /**
   The world as it stood.
   */
  const world = await readWorld();
  /**
   Identifier of the sandbox this ask makes.
   */
  const containerId = `container-${ask.name}`;
  /**
   What the ask is refused with, or undefined.
   */
  const refusal = world.containerCreateFails
    ?? ((world.containerTiersWithoutRoom ?? []).includes(ask.tier,)
      ? 'no_spare_capacity: the container did not start in time'
      : undefined);
  await editWorld(function recordContainerAsk(current,) {
    return {
      ...current,
      containerAsks: [
        ...current.containerAsks ?? [],
        ask,
      ],
      ...((refusal === undefined)
        ? {
          containers: {
            ...current.containers,
            [containerId]: {
              container_id: containerId,
              name: ask.name,
              status: 'RUNNING',
            },
          },
        }
        : {}),
    };
  },);
  await writeFile(
    resolve('answer.json',),
    JSON.stringify((refusal === undefined) ? { container_id: containerId, } : { error: refusal, },),
  );
  answerJson({ value: {
    error: '',
    image_id: 'image-standin-default',
    success: true,
  }, },);
}

/**
 Runs the stand-in's `image build`. The answer's fields are those the installed
 `beam-client` 0.2.245 prints at `beta9/cli/image.py:43-46`, and a failure's
 title is `image.py:42`; the values are the stand-in's own unless said
 otherwise. The image ID follows from the Containerfile's text, as a stand-in
 for Beam answering the image it already holds.

 @param args - words after `image build`
 */
async function imageBuild(args: readonly string[],): Promise<void> {
  if ((args[0] ?? '').startsWith(`${CONTAINER_HANDLER}:`,)) {
    await containerThroughTheHandler();
    return;
  }
  /**
   What the command was asked to build.
   */
  const {
    dockerfile,
    handler,
    ignoresPython,
  } = await imageBuildSource(args,);
  /**
   Its text, read the way the real client reads it.
   */
  const text = await readFile(
    dockerfile,
    'utf8',
  );
  /**
   Permission bits of the file, which the real client tells images apart by.
   */
  const { mode, } = await stat(dockerfile,);
  /**
   The world as it stood.
   */
  const world = await readWorld();
  /**
   Names beside the Containerfile, read once for this build.
   */
  const contextNames = await readdir(dirname(dockerfile,),);
  await editWorld(function recordImageBuild(current,) {
    return {
      ...current,
      imageBuilds: [
        ...current.imageBuilds ?? [],
        {
          contextNames,
          dockerfile,
          handler,
          mode: mode & 0o777,
          text,
        },
      ],
    };
  },);
  /**
   Why the build fails: Beam's Python step when nothing switched it off, or
   what the case says.
   */
  const failure = ignoresPython ? world.imageBuildFails : PYTHON_STEP_FAILURE;
  if (failure !== undefined) {
    process.stderr
      .write(`Image build failed:\n${failure}\n`,);
    answerJson({
      status: 1,
      value: {
        error: failure,
        image_id: '',
        success: false,
      },
    },);
    return;
  }
  if (world.imageBuildAnswers !== undefined) {
    process.stdout
      .write(world.imageBuildAnswers,);
    return;
  }
  /**
   Hashing function, loaded only by an image build.
   */
  const { createHash, } = await import('node:crypto');
  /**
   The stand-in's image ID, another for every other text.
   */
  const textDigest = createHash('sha256',)
    .update(text,)
    .digest('hex',)
    .slice(
    0,
    12,
    );
  answerJson({ value: {
    error: '',
    image_id: `image-standin-${textDigest}`,
    success: true,
  }, },);
}

//region Main

/**
 Every word after the script path.
 */
const argv = process.argv
  .slice(2,);
await pauseStandIn();
await record(argv,);
/**
 Where the `container` subcommand stands.
 */
const containerAt = argv.indexOf('container',);
/**
 Where the `vm` subcommand stands.
 */
const at = argv.indexOf('vm',);
if ((containerAt !== (-1)) && ((at === (-1)) || (containerAt < at))) {
  /**
   The container subcommand word.
   */
  const subcommand = argv[containerAt + 1] ?? '';
  /**
   Words after the subcommand.
   */
  const rest = argv.slice(containerAt + 2,);
  /**
   The world the case wrote.
   */
  const world = await readWorld();
  if (subcommand === 'exec') {
    await containerExec(rest,);
  }
  else if (subcommand === 'list') {
    containerList(world,);
  }
  else if (subcommand === 'stop') {
    await containerStop({
      args: rest,
      world,
    },);
  }
  else if (subcommand === 'cp') {
    await containerCopy({
      args: rest,
      world,
    },);
  }
  else {
    process.stderr
      .write(`Error: the stand-in does not answer container ${subcommand}\n`,);
    process.exitCode = 1;
  }
}
else if ((at === (-1)) && argv.includes('image',)) {
  await imageBuild(argv.slice(argv.indexOf('image',) + 2,),);
}
else if (at === (-1)) {
  process.stderr
    .write('Error: the stand-in answers only vm and container commands\n',);
  process.exitCode = 1;
}
else {
  /**
   The subcommand word.
   */
  const subcommand = argv[at + 1] ?? '';
  /**
   Words after the subcommand.
   */
  const rest = argv.slice(at + 2,);
  /**
   The world the case wrote.
   */
  const world = await readWorld();
  if (subcommand === 'list') {
    await vmList(world,);
  }
  else if (subcommand === 'new') {
    await vmNew(rest,);
  }
  else if (subcommand === 'rm') {
    await vmRemove({
      args: rest,
      world,
    },);
  }
  else if (subcommand === 'exec') {
    await vmExec({
      args: rest,
      asJson: argv.includes('--json',),
    },);
  }
  else if (subcommand === 'fork') {
    await vmFork(rest,);
  }
  else if (subcommand === 'template') {
    await vmTemplate({
      args: rest,
      world,
    },);
  }
  else {
    process.stderr
      .write(`Error: the stand-in does not answer vm ${subcommand}\n`,);
    process.exitCode = 1;
  }
}

//endregion Main
