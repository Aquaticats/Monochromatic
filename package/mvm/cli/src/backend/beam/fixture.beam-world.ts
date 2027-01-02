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
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { DEFAULT_TTL_SECONDS, } from '../../../dist/final/node/index.mjs';
import type { Sandbox, } from '../../fixture.cli-harness.ts';
import {
  changeJsonStateFile,
  writeJsonStateFile,
} from '../../fixture.json-state-file.ts';
import { standInPauseEnvironment, } from '../../fixture.stand-in-pause.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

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
  readonly error?: string;
  readonly template?: string;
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
 One Beam template the stand-in's world holds.
 */
export type WorldTemplate = {
  readonly description?: string;
  readonly createdAtMs?: number;
  readonly created_at?: string | number;
};

/**
 One Beam container sandbox the stand-in's world holds.
 */
export type WorldContainer = {
  readonly container_id: string;
  readonly name: string;
  readonly status: string;
};

/**
 The scenario and machines a case writes for the stand-in.
 */
export type BeamWorld = {
  readonly machines: Readonly<Record<string, WorldMachine>>;
  /**
   Container sandboxes the stand-in's world holds.
   */
  readonly containers?: Readonly<Record<string, WorldContainer>>;
  /**
   The output and exit status `beam container exec` answers with.
   */
  readonly containerExecReply?: {
    readonly exit_code: number;
    readonly stdout: string;
    readonly stderr: string;
  };
  /**
   Whether `beam container exec` answers only once the case releases the
   stand-in, so a case can interrupt a run while its command is running.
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
   What each ask for a container sandbox held, oldest first, written by the
   stand-in.
   */
  readonly containerAsks?: readonly {
    readonly cpu: number;
    readonly image_id: string;
    readonly memory_mib: number;
    readonly name: string;
    readonly tier: string;
    readonly ttl_seconds: number;
  }[];
  /**
   Words of a failed `beam image build`; absent for a build that succeeds.
   */
  readonly imageBuildFails?: string;
  /**
   What a `beam image build` that exits 0 prints instead of its usual answer.
   */
  readonly imageBuildAnswers?: string;
  /**
   What each `beam image build` was given, oldest first, written by the stand-in.
   */
  readonly imageBuilds?: readonly {
    readonly dockerfile: string;
    readonly handler: string;
    readonly text: string;
    readonly mode: number;
    readonly contextNames: readonly string[];
  }[];
  /**
   Whether `beam container stop` refuses with exit 1.
   */
  readonly containerStopFails?: boolean;
  /**
   Container identifiers whose `beam container stop` refuses with exit 1.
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
  readonly templates?: Readonly<Record<string, boolean | WorldTemplate>>;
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
   Whether `beam vm template rm` waits until the case releases the stand-ins
   before it removes anything.
   */
  readonly templateRmHeld?: boolean;
  /**
   Templates `beam vm new --template` refuses as not found.
   */
  readonly refuseTemplates?: readonly string[];
  /**
   Text `beam vm template create` writes on standard error before exiting 1.
   */
  readonly templateCreateFails?: string;
  readonly fileContents?: Readonly<Record<string, string>>;
  readonly unavailableTiers?: readonly string[];
  readonly tierFailures?: Readonly<Record<string, string>>;
  /**
   Number of `vm new` calls the scenario refuses for the account processor
   quota before answering with room; absent or zero makes the first attempt.
   */
  readonly quotaRefusalsBeforeRoom?: number;
  /**
   Scenario whose `vm new` records an error-state machine before answering.
   The message is the stand-in's own words; `exitStatus` 0 answers the record
   as JSON and any other status prints the CLI's error line and exits nonzero.
   */
  readonly newEndsInError?: {
    readonly message: string;
    readonly exitStatus?: number;
  };
  /**
   Scenario whose `vm new` records a machine and then answers output that is
   not JSON, so the caller cannot read the create answer.
   */
  readonly newUnreadableAnswer?: boolean;
  readonly newHangs?: boolean;
  readonly rmFails?: boolean;
  readonly rmLeaves?: boolean;
  /**
   Whether `beam vm rm` waits until the case releases the stand-ins before it removes anything.
   */
  readonly rmHeld?: boolean;
  readonly execReply?: {
    readonly exit_code: number;
    readonly stdout: string;
    readonly stderr: string;
  };
  /**
   Byte answer for a streaming exec, optionally held after its first stdout or stderr line.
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
   Guest command body the stand-in refuses with exit 1.
   */
  readonly execFailsOn?: string;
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
    /**
     Words the command must contain for this scenario to answer it; absent
     answers every exec.
     */
    readonly whenCommandIncludes?: string;
    /**
     Command standard error written before the client's own lines.
     */
    readonly outputStderr?: string;
    /**
     What the machine is after the client failure, absent leaves it running.
     */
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
  /**
   Whether a general `beam vm exec` answers only once the case releases the
   stand-in.
   */
  readonly execHeld?: boolean;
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
   How many `test -e` questions the stand-in holds without answering before it
   answers normally.
   */
  readonly questionHangsTimes?: number;
  /**
   How many claim-token `cat` questions the stand-in holds without answering
   before it answers normally.
   */
  readonly claimQuestionHangsTimes?: number;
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
  await writeJsonStateFile({
    path: join(
      state,
      'world.json',
    ),
    value: {
      machines,
      ...scenario,
    },
  },);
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
  readonly MVM_BEAM_DESTROY_POLL_MS: string;
  readonly MVM_BEAM_QUOTA_RETRY_MS: string;
  readonly MVM_FAKE_BEAM_DIR: string;
  readonly MVM_FAKE_VIRSH_DIR: string;
} {
  return {
    MVM_BEAM_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      BEAM_STAND_IN_PATH,
    ],),
    MVM_BEAM_DESTROY_POLL_MS: '1',
    MVM_BEAM_QUOTA_RETRY_MS: '1',
    MVM_FAKE_BEAM_DIR: state,
    MVM_FAKE_VIRSH_DIR: dirname(state,),
    ...standInPauseEnvironment(),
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
 Applies one change to the world a case's stand-in holds, under its lock.

 @param state - state directory of the case

 @param change - the world the change leaves

 @example
 ```ts
 await updateBeamWorld({ state, change: world => ({ ...world, machines: {} }) });
 ```
 */
export async function updateBeamWorld({
  state,
  change,
}: {
  readonly state: string;
  readonly change: (current: BeamWorld,) => BeamWorld;
},): Promise<void> {
  await changeJsonStateFile({
    change: function applyChange(current,) {
      return [
        change(current,),
        undefined,
      ] as const;
    },
    path: join(
      state,
      'world.json',
    ),
    read: async function readWorld(): Promise<BeamWorld> {
      return await readBeamWorld({ state, },);
    },
  },);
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
    /**
     Text of the call record as it stands now.
     */
    const recorded = await readFile(
      join(
        state,
        'calls.jsonl',
      ),
      'utf8',
    );
    /**
     Where the last finished line ends. What follows is still being written, or its writer was killed: it is no call yet.
     */
    const finished = recorded.lastIndexOf('\n',) + 1;
    return recorded.slice(
      0,
      finished,
    )
      .split('\n',)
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
