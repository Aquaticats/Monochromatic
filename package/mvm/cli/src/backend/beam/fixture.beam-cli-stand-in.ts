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

import {
  access,
  appendFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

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
 File holding the guest files the push and pull commands write and read.
 */
const guestFilesPath = join(
  stateDirectory,
  'guest-files.json',
);

/**
 File holding the files the volume commands write and read.
 */
const volumeFilesPath = join(
  stateDirectory,
  'volume-files.json',
);

/**
 Bytes one `mvm pull` chunk command returns, matching `PULL_CHUNK_BYTES`.
 */
const GUEST_PULL_CHUNK_BYTES = 6_291_456;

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
 One scenario a case writes into the world.
 */
type StandInWorld = {
  readonly machines: Readonly<Record<string, StandInMachine>>;
  readonly volumes?: Readonly<Record<string, boolean>>;
  readonly unavailableTiers?: readonly string[];
  readonly tierFailures?: Readonly<Record<string, string>>;
  readonly newHangs?: boolean;
  readonly rmFails?: boolean;
  readonly rmLeaves?: boolean;
  readonly execReply?: {
    readonly exit_code: number;
    readonly stdout: string;
    readonly stderr: string;
  };
  readonly execDelayMs?: number;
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
 Writes the world back.

 @param world - the world to write
 */
async function writeWorld(world: StandInWorld,): Promise<void> {
  await writeFile(
    worldPath,
    JSON.stringify(world,),
  );
}

/**
 Whether a parsed value is a map of path maps.

 @param value - parsed JSON value
 
 @returns whether the value is a map of records of strings
 */
function isGuestFileMap(value: unknown,): value is Record<string, Record<string, string>> {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (Array.isArray(value,))
    return false;
  for (const entry of Object.values(value,)) {
    if ((typeof entry) !== 'object')
      return false;
    if (entry === null)
      return false;
    if (Array.isArray(entry,))
      return false;
  }
  return true;
}

/**
 Reads the guest files the push and pull commands share.

 @returns full machine name mapped to guest path mapped to base64 content
 */
async function readGuestFiles(): Promise<Record<string, Record<string, string>>> {
  try {
    /**
     Parsed value of the guest files file, before its shape is checked.
     */
    const parsed: unknown = JSON.parse(await readFile(
      guestFilesPath,
      'utf8',
    ),);
    if (!isGuestFileMap(parsed,))
      throw new Error('the stand-in guest files file holds no path map',);
    return parsed;
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return {};
    throw error;
  }
}

/**
 Writes the guest files back.

 @param files - files to write
 */
async function writeGuestFiles(files: Record<string, Record<string, string>>,): Promise<void> {
  await writeFile(
    guestFilesPath,
    JSON.stringify(files,),
  );
}

/**
 Reads the files the volume copy command shares.

 @returns volume name mapped to path mapped to base64 content
 */
async function readVolumeFiles(): Promise<Record<string, Record<string, string>>> {
  try {
    /**
     Parsed value of the volume files file, before its shape is checked.
     */
    const parsed: unknown = JSON.parse(await readFile(
      volumeFilesPath,
      'utf8',
    ),);
    if (!isGuestFileMap(parsed,))
      throw new Error('the stand-in volume files file holds no path map',);
    return parsed;
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return {};
    throw error;
  }
}

/**
 Writes the files the volume copy command shares back.

 @param files - files to write
 */
async function writeVolumeFiles(files: Record<string, Record<string, string>>,): Promise<void> {
  await writeFile(
    volumeFilesPath,
    JSON.stringify(files,),
  );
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
  await appendFile(
    callsPath,
    `${JSON.stringify({ args, },)}\n`,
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
  idleAction,
  memory,
  name,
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
    status: 'running',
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
      if ((word === '--image') || (word === '--volume')) {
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
  if (world.unavailableTiers
    ?.includes(words.tier,)
    === true) {
    process.stderr
      .write(`Error: no spare capacity for the ${words.tier} tier\n`,);
    process.exitCode = 1;
    return;
  }
  /**
   The machine this create makes.
   */
  const machine = recordOf({
    autoResume: words.autoResume,
    cpu: words.cpu,
    idleAction: words.idleAction,
    memory: words.memory,
    name: words.name,
    tier: words.tier,
    ttl: words.ttl,
  },);
  await writeWorld({
    ...world,
    machines: {
      ...world.machines,
      [words.name]: machine,
    },
  },);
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
 Runs the stand-in's `vm list`.

 @param world - the world to print
 */
function vmList(world: StandInWorld,): void {
  answerJson({ value: Object.values(world.machines,), },);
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
  /**
   Machines left after this remove.
   */
  const machines: Record<string, StandInMachine> = { ...world.machines, };
  for (const name of args) {
    Reflect.deleteProperty(
      machines,
      name,
    );
  }
  await writeWorld({
    ...world,
    machines,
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
    await writeWorld({
      ...world,
      machines: {
        ...world.machines,
        [name]: {
          ...target,
          status: 'running',
        },
      },
    },);
  }
  /**
   Whatever this command wrote on standard input.
   */
  const input = await readStdin();
  /**
   The guest files shared by push and pull.
   */
  const files = await readGuestFiles();
  if ((command[0] === 'sh')
    && ((command[1] === '-c')
      && ((command[2] === 'cat > "$1"')
        && ((command[3] === 'sh') && ((typeof command[4]) === 'string'))))) {
    /**
     Guest path the push writes.
     */
    const guestPath = (command[4] as string);
    /**
     This machine's file map.
     */
    const forMachine = files[name] ?? {};
    forMachine[guestPath] = input.toString('base64',);
    files[name] = forMachine;
    await writeGuestFiles(files,);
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
    const saved = files[name]?.[guestPath];
    if (saved === undefined) {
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
    /**
     The saved bytes, whose length answers the size command.
     */
    const savedBytes = Buffer.from(
      saved,
      'base64',
    );
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: `${String(savedBytes.length,)}\n`,
      },
    },);
    return;
  }
  if ((command[0] === 'sh')
    && (command[1] === '-c')
    && (command[2] === 'dd if="$1" bs=6291456 skip="$2" count=1 2>/dev/null | base64')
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
    const saved = files[name]?.[guestPath];
    if (saved === undefined) {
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
    const bytes = Buffer.from(
      saved,
      'base64',
    );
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
    answerJson({
      value: {
        exit_code: 0,
        stderr: '',
        stdout: `${chunk.toString('base64',)}\n`,
      },
    },);
    return;
  }
  if (world.execDelayMs !== undefined)
    await wait(world.execDelayMs,);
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
      .write(reply.stderr,);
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
  await writeWorld({
    ...world,
    machines: {
      ...world.machines,
      [destination]: forked,
    },
  },);
  answerJson({ value: forked, },);
}

/**
 Runs the stand-in's `volume` command.

 @param args - words after `volume`
 */
async function volumeCommandOf(args: readonly string[],): Promise<void> {
  /**
   The subcommand word.
   */
  const subcommand = args[0] ?? '';
  /**
   The world as it stood.
   */
  const world = await readWorld();
  if (subcommand === 'create') {
    /**
     Volume name requested.
     */
    const name = args[1] ?? '';
    if (name === '') {
      process.stderr
        .write('Error: volume create needs a name\n',);
      process.exitCode = 1;
      return;
    }
    await writeWorld({
      ...world,
      volumes: {
        ...world.volumes,
        [name]: true,
      },
    },);
    answerJson({ value: { name, }, },);
    return;
  }
  if (subcommand === 'list') {
    answerJson({ value: Object.keys(world.volumes ?? {},), },);
    return;
  }
  process.stderr
    .write(`Error: the stand-in does not answer volume ${subcommand}\n`,);
  process.exitCode = 1;
}

/**
 One remote volume path split into its volume and path.
 */
type RemoteVolumePath = {
  readonly path: string;
  readonly volume: string;
};

/**
 Sentinel saying a word is not a `beam://volume/path` remote path.
 */
const NOT_REMOTE_VOLUME: unique symbol = Symbol('NOT_REMOTE_VOLUME: word is not a beam://volume/path',);

/**
 Splits a remote `beam://volume/path` word into its volume and path.

 @param word - word to read

 @returns the volume and path, or {@link NOT_REMOTE_VOLUME}
 */
function remotePartsOf(word: string,): RemoteVolumePath | typeof NOT_REMOTE_VOLUME {
  if (!word.startsWith('beam://',))
    return NOT_REMOTE_VOLUME;
  /**
   Remote without its scheme.
   */
  const rest = word.slice('beam://'.length,);
  /**
   Where the volume name ends.
   */
  const slash = rest.indexOf('/',);
  if (slash <= 0) {
    return {
      path: '',
      volume: rest,
    };
  }
  /**
   Path below the volume name.
   */
  const path = rest.slice(slash + 1,);
  /**
   Volume name before the slash.
   */
  const volume = rest.slice(
    0,
    slash,
  );
  return {
    path,
    volume,
  };
}

/**
 Runs the stand-in's top-level `cp` command between the host and a volume.

 @param args - words after `cp`
 */
async function copyCommandOf(args: readonly string[],): Promise<void> {
  /**
   Source word.
   */
  const source = args[0] ?? '';
  /**
   Destination word.
   */
  const destination = args[1] ?? '';
  /**
   Files stored in the stand-in's volumes.
   */
  const files = await readVolumeFiles();
  /**
   Remote source, when the copy downloads.
   */
  const remoteSource = remotePartsOf(source,);
  /**
   Remote destination, when the copy uploads.
   */
  const remoteDestination = remotePartsOf(destination,);
  if ((remoteSource !== NOT_REMOTE_VOLUME) && (remoteDestination === NOT_REMOTE_VOLUME)) {
    /**
     Base64 content stored under the source path.
     */
    const saved = files[remoteSource.volume]?.[remoteSource.path];
    if (saved === undefined) {
      process.stderr
        .write(`Error: no such file in volume: ${remoteSource.path}\n`,);
      process.exitCode = 1;
      return;
    }
    await writeFile(
      destination,
      Buffer.from(
        saved,
        'base64',
      ),
    );
    answerJson({ value: { path: destination, }, },);
    return;
  }
  if ((remoteDestination !== NOT_REMOTE_VOLUME) && (remoteSource === NOT_REMOTE_VOLUME)) {
    /**
     Local file bytes.
     */
    const bytes = await readFile(source,);
    /**
     This volume's path map.
     */
    const forVolume = files[remoteDestination.volume] ?? {};
    /**
     Base64 content of the local file.
     */
    const encoded = bytes.toString('base64',);
    forVolume[remoteDestination.path] = encoded;
    files[remoteDestination.volume] = forVolume;
    await writeVolumeFiles(files,);
    answerJson({ value: { path: `${remoteDestination.volume}/${remoteDestination.path}`, }, },);
    return;
  }
  process.stderr
    .write('Error: cp needs one local path and one beam://volume/path\n',);
  process.exitCode = 1;
}

//endregion Commands

//region Main

/**
 Every word after the script path.
 */
const argv = process.argv
  .slice(2,);
await record(argv,);
/**
 Where the `volume` subcommand stands.
 */
const volumeAt = argv.indexOf('volume',);
/**
 Where the top-level `cp` subcommand stands.
 */
const copyAt = argv.indexOf('cp',);
/**
 Where the `vm` subcommand stands.
 */
const at = argv.indexOf('vm',);
/**
 The earliest top-level command word, ignoring a later word that is a guest
 argument.
 */
/**
 The top-level command positions present in the argument vector.
 */
const commandPositions = [
  at,
  volumeAt,
  copyAt,
].filter(function present(index: number,): boolean {
  return index !== (-1);
},);
/**
 The earliest top-level command word, or -1 when none is present.
 */
const commandAt = (commandPositions.length === 0) ? (-1) : Math.min(...commandPositions,);
if (commandAt === volumeAt) {
  await volumeCommandOf(argv.slice(volumeAt + 1,),);
}
else if (commandAt === copyAt) {
  await copyCommandOf(argv.slice(copyAt + 1,),);
}
else if (commandAt === (-1)) {
  process.stderr
    .write('Error: the stand-in answers only vm, volume and cp commands\n',);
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
    vmList(world,);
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
  else {
    process.stderr
      .write(`Error: the stand-in does not answer vm ${subcommand}\n`,);
    process.exitCode = 1;
  }
}

//endregion Main
