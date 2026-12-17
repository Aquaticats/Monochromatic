/**
 Test helpers for the Beam backend's stand-in: the state directory, the world it
 answers from, and the calls it recorded.

 The stand-in is `fixture.beam-cli-stand-in.ts`, run as the `MVM_BEAM_COMMAND`
 JSON array. Each case gets its own sandbox and state directory, so cases touch
 neither the real `beam` command nor one another.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { DEFAULT_TTL_SECONDS, } from '../../../dist/final/node/index.mjs';
import type { Sandbox, } from '../../fixture.cli-harness.ts';

/**
 Absolute path of the stand-in command.
 */
export const BEAM_STAND_IN_PATH: string = join(
  import.meta.dirname,
  'fixture.beam-cli-stand-in.ts',
);

/**
 One machine the stand-in's world holds.
 */
export type WorldMachine = {
  readonly name: string;
  readonly status: string;
  readonly spec: {
    readonly cpu: number;
    readonly memory: number;
    readonly cpu_tier: string;
    readonly ssh?: boolean;
    readonly desktop?: boolean;
    readonly idle_timeout?: number;
    readonly idle_action?: string;
    readonly auto_resume?: boolean;
    readonly disk_size?: string;
  };
};

/**
 The scenario and machines a case writes for the stand-in.
 */
export type BeamWorld = {
  readonly machines: Readonly<Record<string, WorldMachine>>;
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

/**
 Creates a machine record the stand-in's world holds.

 @param name - full machine name, with mvm's prefix
 
 @param vcpus - virtual CPUs the machine has
 
 @param memoryGiB - memory the machine has, in gibibytes
 
 @param tier - CPU tier word
 
 @param autoResume - whether SDK access wakes the machine, defaulting to true
 
 @param idleAction - idle action Beam records for the machine, defaulting to pause
 
 @param idleTimeoutSeconds - idle seconds Beam records for the machine, defaulting to the backend's own limit
 
 @param status - state Beam reports, defaulting to running
 
 @returns the record

 @example
 ```ts
 const machine = standInMachine({ memoryGiB: 8, name: 'mvm-dev', tier: 'spot', vcpus: 4 });
 ```
 */
export function standInMachine({
  autoResume = true,
  idleAction = 'pause',
  idleTimeoutSeconds = DEFAULT_TTL_SECONDS,
  memoryGiB,
  name,
  status = 'running',
  tier,
  vcpus,
}: {
  readonly name: string;
  readonly vcpus: number;
  readonly memoryGiB: number;
  readonly tier: string;
  readonly status?: string;
  readonly idleTimeoutSeconds?: number;
  readonly idleAction?: string;
  readonly autoResume?: boolean;
},): WorldMachine {
  return {
    name,
    spec: {
      auto_resume: autoResume,
      cpu: vcpus * 1_000,
      cpu_tier: tier,
      desktop: false,
      disk_size: '53687091200',
      idle_action: idleAction,
      idle_timeout: idleTimeoutSeconds,
      memory: memoryGiB * 1_024,
      ssh: false,
    },
    status,
  };
}

/**
 Writes the world for one case and answers the directory its state lives in.

 @param machines - machines the world holds
 
 @param scenario - the rest of the world's scenario
 
 @param sandbox - sandbox whose state directory holds the world
 
 @returns the state directory

 @example
 ```ts
 const state = await prepareBeamWorld({ machines: {}, sandbox });
 ```
 */
export async function prepareBeamWorld({
  machines,
  scenario = {},
  sandbox,
}: {
  readonly machines: Readonly<Record<string, WorldMachine>>;
  readonly scenario?: Omit<BeamWorld, 'machines'>;
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   State directory this case's stand-in reads and writes.
   */
  const state = join(
    sandbox.state,
    'beam',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'world.json',
    ),
    JSON.stringify({
      machines,
      ...scenario,
    },),
  );
  return state;
}

/**
 The environment a case's `mvm` needs to reach the stand-in.

 @param state - state directory the case wrote its world in
 
 @returns variables naming the stand-in and its state

 @example
 ```ts
 const env = beamEnv({ state });
 ```
 */
export function beamEnv({ state, }: { readonly state: string; },): {
  readonly MVM_BEAM_COMMAND: string;
  readonly MVM_FAKE_BEAM_DIR: string;
} {
  return {
    MVM_BEAM_COMMAND: JSON.stringify([
      process.execPath,
      BEAM_STAND_IN_PATH,
    ],),
    MVM_FAKE_BEAM_DIR: state,
  };
}

/**
 Whether a parsed value carries a machines object.

 @param value - parsed JSON value

 @returns whether the value has the world's machines shape
 */
function isBeamWorld(value: unknown,): value is BeamWorld {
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
 Reads the world the stand-in has written.

 @param state - state directory of the case
 
 @returns the world as it stands now

 @example
 ```ts
 const world = await readBeamWorld({ state });
 ```
 */
export async function readBeamWorld({ state, }: { readonly state: string; },): Promise<BeamWorld> {
  /**
   Parsed value of the world file, before its shape is checked.
   */
  const parsed: unknown = JSON.parse(await readFile(
    join(
      state,
      'world.json',
    ),
    'utf8',
  ),);
  if (!isBeamWorld(parsed,))
    throw new Error('the stand-in world file holds no machines object',);
  return parsed;
}

/**
 Whether a parsed value is a plain record.

 @param value - parsed JSON value

 @returns whether it is an object and not an array
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether a parsed value is a volume name mapped to path mapped to text.

 @param value - parsed JSON value

 @returns whether it has the volume file map shape
 */
function isVolumeFileMap(value: unknown,): value is Record<string, Record<string, string>> {
  if (!isRecord(value,))
    return false;
  for (const entry of Object.values(value,)) {
    if (!isRecord(entry,))
      return false;
    for (const saved of Object.values(entry,)) {
      if ((typeof saved) !== 'string')
        return false;
    }
  }
  return true;
}

/**
 Reads a volume file map, or an empty map when the file is absent.

 @param filesPath - file holding the map

 @returns the map

 @throws Error when the file exists but does not hold the map shape
 */
async function readVolumeFileMap(filesPath: string,): Promise<Record<string, Record<string, string>>> {
  try {
    /**
     Parsed value of the file, before its shape is checked.
     */
    const parsed: unknown = JSON.parse(await readFile(
      filesPath,
      'utf8',
    ),);
    if (!isVolumeFileMap(parsed,))
      throw new Error('the stand-in volume files file holds no path map',);
    return parsed;
  }
  catch (error) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    )
      return {};
    throw error;
  }
}

/**
 Writes one file into a stand-in volume so a `cp` download can copy it out.

 @param content - file bytes

 @param path - path inside the volume

 @param state - Beam stand-in state directory

 @param volume - volume name

 @example
 ```ts
 await writeBeamVolumeFile({ content: 'report\n', path: '.mvm/results/0', state, volume: 'wt-a' });
 ```
 */
export async function writeBeamVolumeFile({
  content,
  path,
  state,
  volume,
}: {
  readonly content: string;
  readonly path: string;
  readonly state: string;
  readonly volume: string;
},): Promise<void> {
  /**
   Path of the stand-in's volume file map.
   */
  const filesPath = join(
    state,
    'volume-files.json',
  );
  /**
   Existing map, or an empty one when the file does not exist yet.
   */
  const files = await readVolumeFileMap(filesPath,);
  /**
   This volume's path map.
   */
  const forVolume = files[volume] ?? {};
  forVolume[path] = Buffer.from(
    content,
    'utf8',
  )
    .toString(
    'base64',
    );
  files[volume] = forVolume;
  await writeFile(
    filesPath,
    JSON.stringify(files,),
  );
}

/**
 Every invocation the stand-in recorded, oldest first.

 @param state - state directory of the case
 
 @returns one argument vector per invocation

 @example
 ```ts
 const calls = await beamCalls({ state });
 ```
 */
export async function beamCalls({ state, }: { readonly state: string; },): Promise<readonly (readonly string[])[]> {
  try {
    return (await readFile(
      join(
        state,
        'calls.jsonl',
      ),
      'utf8',
    )).split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },)
      .map(function parseCall(line,) {
        /**
         Parsed call record.
         */
        const parsed: unknown = JSON.parse(line,);
        if (((typeof parsed) === 'object') && (parsed !== null)
          && ('args' in parsed)
          && Array.isArray(parsed.args,)) {
          return parsed.args
            .filter(function isText(word: unknown,): word is string {
              return (typeof word) === 'string';
            },);
        }
        throw new Error(`the stand-in wrote a call record this helper cannot read: ${line}`,);
      },);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}
