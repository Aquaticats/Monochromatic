// The create step: the machine it asks a provider for, the bounds it runs under, and the removal when it fails.
//
// What:  lists the machines `mvm` already knows and refuses a name one of them holds, asks `mvm create` for the name
//        under a bound of its own, makes the folder a cloud guest's pushed files land in, and on any failure of those
//        two asks `mvm destroy` for the name the run asked for, on the backend the run resolved, then reads the
//        listing (bounded) until that name is gone.
// Why:   a create asks a provider for a whole billed machine, and a kill after the provider took the request used to
//        leave a machine no run owned (issue 6701). The project's standing bounds say each machine is deleted by the
//        run that made it, and at most six are alive at once
//        (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`, "A standing yes for billed runs").
//        `mvm`'s own create deletes what it made when it fails; a create this recipe kills never reaches that code, so
//        the recipe does here what `mvm` would have done, by the same name and on the same backend.
// Why the bounds are one record: a check cannot wait the shipped bounds, so it names shorter ones and drives this same
//        step; nothing in the recipe names any but the shipped record.

import {
  mountsTheHostsFolder,
  type GuestBackend,
} from './guest-backend.ts';
import {
  host,
  hostCapture,
  machinesListedIn,
} from './host-commands.ts';
import { removeWhatAFailedCreateLeft, } from './what-a-failed-create-leaves.ts';
import {
  suiteOwnerPid,
} from './the-suite-ends-its-machines-when-stopped.ts';

//region Constants

/**
 The listing `mvm` gives before this step creates anything, so a name another run holds is refused.
 */
const LISTING_BEFORE_CREATE_LOG = 'mvm-list-before-create.log';

/**
 The log `mvm create` writes, which holds what it did before its bound killed it.
 */
const CREATE_LOG = 'mvm-create.log';

/**
 The log the folder a cloud guest's pushed files land in is made in.
 */
const PUSHED_FOLDER_LOG = 'mvm-shared-folder.log';

//endregion Constants

//region The name a run asks for

/**

 The characters a machine name may hold, which are the ones `mvm` gives a domain or an instance.

 */
const NAME_CHARACTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.';

/**
 Refuse a name this recipe cannot pass to `mvm` safely.

 A name that is empty, or that begins with `-`, is read by `mvm` as an option rather than as a name:
 `mvm --backend ovh destroy --all` deletes every machine `mvm` owns on that backend
 (`package/mvm/cli/src/index-parsers-cmds.ts`, `destroyAllParser`, and `cli.ts`, which calls `destroyAll`),
 and the removal a failed create runs is one such command.
 So a name this recipe cannot vouch for is refused before any command is started.

 @param name - the name the run asked for

 @throws Error naming the name and what a name may hold

 @example
 ```ts
 refuseANameThatIsNoName({ name: 'gb-r1' }); // returns
 refuseANameThatIsNoName({ name: '--all' }); // throws
 ```
 */
export function refuseANameThatIsNoName({ name, }: { readonly name: string },): void {
  if (name.startsWith('-',) || (name.length === 0)) {
    throw new Error(
      `'${name}' is no machine name: a name is not empty and does not begin with '-', because mvm reads such a word as an option`,
    );
  }
  for (const character of name) {
    if (!NAME_CHARACTERS.includes(character,)) {
      throw new Error(
        `'${name}' is no machine name: a name holds only letters, digits, '-', '_' and '.', and this one holds '${character}'`,
      );
    }
  }
}

//endregion The name a run asks for

//region Bounds

/**
 The bounds this step and its removal run under, every one of them sized from measurements this repository holds.

 A check names shorter ones, so a removal that waits on the shipped bounds is held on the host; the recipe names
 none and takes {@link CREATE_BOUNDS}.
 */
export type CreateBounds = {
  /**
   Milliseconds `mvm create` may take before this step kills it.
   */
  readonly createMs: number;
  /**
   Milliseconds the removal's own `mvm destroy` may take before the step reads the listing instead.
   */
  readonly removalMs: number;
  /**
   Milliseconds the step keeps reading the listing for the name it asked to be destroyed.
   */
  readonly listingMs: number;
  /**
   Milliseconds between two reads of that listing.
   */
  readonly pollMs: number;
};

/**
 The bounds a create and its removal run under in every run of this recipe.
 */
export const CREATE_BOUNDS: CreateBounds = {
  /**
   Three times the slowest create this repository recorded, 88,129 ms on `ovh`
   (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-i2-inside-lock-steps.txt`, a `b3-8-flex`
   machine), and above every other recorded one:
   83,028 ms (`gb-o1-outside-lock-steps.txt`, `d2-4`),
   81,493 ms (`gb-o7-outside-lock-steps.txt`, `b3-8-flex`),
   75 s and 68 s of the `b3-16` machines (`package/git-policy/cli/e2e/README.md`, "The recipe's first OVHcloud run"),
   64,016 ms (`gb-r1-overlapped-steps.txt`, `b3-8-flex`),
   and 9,825 ms on `libvirt` (`gb-i1-inside-lock-steps-2026-11-28T12-15Z.txt`).
   Half of it (150 s) is still above every create recorded.
   Twice (600 s) sits above `mvm`'s own worst case, 300 s for a machine to run and 120 s for SSH to answer
   (`RUNNING_TIMEOUT_MS` and `SSH_READY_TIMEOUT_MS` in `package/mvm/cli/src/backend/ovh/`), where `mvm` deletes the
   instance itself and says so, so a 600 s bound would act only on a create stalled in a call `mvm` does not bound,
   after ten minutes of a rented machine's life.
   */
  createMs: 300_000,
  /**
   Above `mvm`'s own wait for a delete it accepted to leave the project's listing: `DELETE_TIMEOUT_MS` is 300 s
   (`package/mvm/cli/src/backend/ovh/instances.ts`), the drops that comment records took 11.7 s, 15.9 s and 19.8 s,
   and the slowest destroy this repository recorded took 64,839 ms
   (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-o1-outside-lock-steps.txt`).
   A bound below `mvm`'s own would kill the destroy inside its own wait and report a removal that was still running.
   */
  removalMs: 360_000,
  /**
   Three times the slowest disappearance those measurements record after OVHcloud accepted a delete, 19.8 s
   (`DELETE_TIMEOUT_MS` in `package/mvm/cli/src/backend/ovh/instances.ts`).
   */
  listingMs: 60_000,
  /**
   `mvm`'s own interval between two reads of a listing while it waits for a delete (`POLL_INTERVAL_MS`).
   */
  pollMs: 3_000,
};

/**
 Milliseconds a create may take while the combined backend looks for a machine with room.

 That backend asks one offer after another, and an offer that is full costs it 20 to 60 s before it asks the next one
 (measured on 2026-12-22 with six machines of one kind running). Its list of offers ends, so this bound only acts on a
 create stalled in a call `mvm` does not bound.
 */
const SEARCHING_CREATE_MS = 1_800_000;

/**
 The bounds a create and its removal run under on one backend.

 @param backend - the backend the run resolved

 @returns {@link CREATE_BOUNDS}, with a longer create on the backend that tries many offers

 @example
 ```ts
 createBoundsOf({ backend: GUEST_BACKENDS.ovh }); // CREATE_BOUNDS
 ```
 */
export function createBoundsOf({ backend, }: { readonly backend: GuestBackend; },): CreateBounds {
  if (backend.kind !== 'auto')
    return CREATE_BOUNDS;
  return {
    ...CREATE_BOUNDS,
    createMs: SEARCHING_CREATE_MS,
  };
}

//endregion Bounds

//region The step

/**
 The machine one run asks a provider for.
 */
export type MachineToCreate = {
  /**
   The run's log directory, which every command of this step writes its own log into.
   */
  readonly logDir: string;
  /**
   The name the run asks the provider for, which is also the name a removal asks for.
   */
  readonly name: string;
  /**
   The backend the run resolved, whose word every command of this step names.
   */
  readonly backend: GuestBackend;
  /**
   The image word `mvm create` is given, or absent for the backend's own default.
   */
  readonly imageWord?: string;
  /**
   The size words `mvm create` is given after its image word, such as `--vcpus 8 --memory 16`, or absent when the
   backend's own size rule picks the machine.
   */
  readonly sizeWords?: readonly string[];
  /**
   The bounds this step and its removal run under.
   */
  readonly bounds: CreateBounds;
  /**
   The environment every command of this step and of its removal is started with, or `undefined` for this process's
   own.

   A check names one, so the home the `mvm` this step reaches may write to is the check's own and never the account's
   (`the-home-a-check-writes-under.ts`, which is why issue 6716's folders are not made there); the recipe names none, so
   a real run's `mvm` reads the account's own home.
   */
  readonly environment?: Readonly<Record<string, string>>;
  /**
   Every backend this create may try, in order: the first is {@link backend}, and a later one is tried at once when an
   earlier answers that a quota or its room is full.
   */
  readonly backends?: readonly GuestBackend[];
};

/**
 The one fact about a listed machine this step compares: the name the run gave it.
 */
type MachineName = {
  /**
   The name the run gave the machine.
   */
  readonly name: string;
};

/**
 What ended a create: the machine it asked for, or the failure that stopped it.
 */
type CreateAttempt = { readonly answer: 'made' } | {
  readonly answer: 'failed';
  /**
   What the create threw, kept so the failure can report it in its own words.
   */
  readonly cause: unknown;
};

/**
 Create the guest under the bound this step ships, refusing a name another run already holds.

 A create the bound kills, and a create that fails after its provider was asked for a machine (the folder a cloud
 guest's pushes land in is made here, once that machine exists), both end in
 {@link removeWhatAFailedCreateLeft}: the machine is destroyed by the name this run asked for, on the backend it
 resolved, and the failure says what became of it.

 @param machine - the run's log directory and name, its backend, the image word, the bounds and the environment

 @throws Error naming the name a listing already holds, or the create's own failure beside what became of its machine

 @example
 ```ts
 createTheMachine({ logDir, name: 'gb-r1', backend: GUEST_BACKENDS.ovh, bounds: CREATE_BOUNDS, });
 ```
 */
export function createTheMachine(machine: MachineToCreate,): void {
  refuseANameThatIsNoName({ name: machine.name, },);
  /**
   The run's log directory, the name this run asks for and the backend it resolved.
   */
  const {
    logDir,
    name,
    backend,
    environment,
  } = machine;
  /**
   The machines `mvm` already knows, so a name one of them holds is refused rather than taken over.
   */
  const held = machinesListedIn(
    hostCapture({
      options: { logDir, },
      command: 'mvm',
      args: [
        ...backend.mvmArgumentWords,
        'list',
      ],
      log: LISTING_BEFORE_CREATE_LOG,
      ...((environment === undefined) ? {} : { environment, }),
    },),
  );
  if (held.some(function sameName(listed: MachineName,): boolean {
    return listed.name === name;
  },)) {
    throw new Error(
      `guest '${name}' already exists; pass another --name so this run destroys only the guest it creates`,
    );
  }
  /**
   Every backend this create may try, in order, without repeats.
   */
  const candidates = (machine.backends ?? [backend,]).filter(function firstOfKind(
    each: GuestBackend,
    index: number,
    all: readonly GuestBackend[],
  ): boolean {
    return (index === 0) || (all.findIndex(function sameKind(other: GuestBackend,): boolean {
      return other.kind === each.kind;
    },) === index);
  },);
  /**
   Refusals of backends that answered that a quota or their room is full, in the order tried.
   */
  const fullRefusals: string[] = [];
  for (const candidate of candidates) {
    /**
     What this backend's create answered.
     */
    const attempt = attemptTheCreate({
      backend: candidate,
      machine,
    },);
    if (attempt.answer === 'made')
      return;
    /**
     What this backend's refusal said.
     */
    const causeText = String(attempt.cause,);
    /**
     Whether another named backend may take the machine after this refusal.
     */
    const anotherMayTake = (candidate !== candidates.at(-1,)) && quotaOrRoomFull(causeText);
    if (anotherMayTake) {
      fullRefusals.push(`'${candidate.kind}' refused for a full quota or room: ${causeText}`,);
      continue;
    }
    if (fullRefusals.length > 0)
      throw new Error(`creating '${name}' failed: ${fullRefusals.join('; ',)}; and on '${candidate.kind}': ${causeText}`,);
    removeWhatAFailedCreateLeft({
      logDir,
      name,
      backend: candidate,
      cause: attempt.cause,
      bounds: machine.bounds,
      ...((environment === undefined) ? {} : { environment, }),
    },);
  }
  throw new Error(`creating '${name}' failed: every backend refused for a full quota or room: ${fullRefusals.join('; ',)}`,);
}

/**
 Whether a backend's refusal says a quota or its room is full, so another named backend may take the machine.

 @param text - what the create said

 @returns whether the refusal is about full quota or room

 @example
 ```ts
 quotaOrRoomFull("Quota 'CPUS_ALL_REGIONS' is full"); // true
 ```
 */
export function quotaOrRoomFull(text: string,): boolean {
  /**
   Lower-cased refusal text, without the provider's own casing.
   */
  const lower = text.toLowerCase();
  return [
    'quota',
    'cpus_all_regions',
    'not enough resources',
    'does not have enough resources',
    'insufficient capacity',
    'insufficientcapacity',
    'zone_resource_pool_exhausted',
    'outofcapacity',
    'is full',
    'capacity is',
    'no room',
  ].some(function namesFullQuotaOrRoom(phrase: string,): boolean {
    return lower.includes(phrase,);
  },);
}

/**
 Ask `mvm` for the machine, then make the folder a cloud guest's pushed files land in.

 @param machine - the run's log directory and name, its backend, the image word and the bounds

 @returns the machine this create made, or the failure that stopped it
 */
function attemptTheCreate({
  backend,
  machine,
}: {
  readonly backend: GuestBackend;
  readonly machine: MachineToCreate;
},): CreateAttempt {
  /**
   The run's log directory, the name it asks for, the image word and the bounds.
   */
  const {
    logDir,
    name,
    imageWord,
    sizeWords,
    bounds,
    environment,
  } = machine;
  try {
    host({
      options: { logDir, },
      command: 'mvm',
      args: [
        ...backend.mvmArgumentWords,
        'create',
        ...backend.createMachineKindWords,
        '--end-with-process',
        String(suiteOwnerPid(),),
        ...((imageWord === undefined) ? [] : [
          '--image',
          imageWord,
        ]),
        ...(sizeWords ?? []),
        name,
      ],
      log: CREATE_LOG,
      timeoutMs: bounds.createMs,
      ...((environment === undefined) ? {} : { environment, }),
    },);
    makeThePushedFolder({
      logDir,
      name,
      backend,
      ...((environment === undefined) ? {} : { environment, }),
    },);
    return {
      answer: 'made',
    };
  }
  catch (caught) {
    return {
      answer: 'failed',
      cause: caught,
    };
  }
}

/**
 Make the folder the host's pushed files land in, on a backend that mounts none there.

 A libvirt guest's folder is the virtiofs share `mvm create` mounts, so this runs nothing there. A guest `mvm` reaches
 over `ssh` has no share and its account cannot write outside its own home, so the folder is made once as root, owned by
 that account, and every script the recipe pushes names the same folder on either backend.

 @param logDir - the run's log directory

 @param name - the name the machine answers under

 @param backend - the backend the folder is made on

 @throws Error naming the command and its status when the folder could not be made
 */
function makeThePushedFolder({
  logDir,
  name,
  backend,
  environment,
}: {
  readonly logDir: string;
  readonly name: string;
  readonly backend: GuestBackend;
  readonly environment?: Readonly<Record<string, string>>;
},): void {
  /**
   The command that makes the folder, or nothing on a backend that mounts it at create time.
   */
  const command = backend.makesThePushedFolder;
  if ((command === undefined) || mountsTheHostsFolder({
    backend,
    name,
  },))
    return;
  host({
    options: { logDir, },
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'exec',
      name,
      '--',
      ...backend.rootWords,
      ...command,
    ],
    log: PUSHED_FOLDER_LOG,
    ...((environment === undefined) ? {} : { environment, }),
  },);
}

//endregion The step
