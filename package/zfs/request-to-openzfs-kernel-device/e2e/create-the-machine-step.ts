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

import type { GuestBackend, } from './guest-backend.ts';
import {
  host,
  hostCapture,
  machinesListedIn,
} from './host-commands.ts';

//region Constants

/**
 Milliseconds in a second, so a measured wait is reported in seconds rather than in the unit of the clock.
 */
const MILLISECONDS_PER_SECOND = 1_000;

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

/**
 The log the removal's own `mvm destroy` writes.
 */
const DESTROY_LOG = 'mvm-destroy-after-a-failed-create.log';

/**
 The log the removal's reads of the listing write.
 */
const LISTING_AFTER_A_FAILED_CREATE_LOG = 'mvm-list-after-a-failed-create.log';

/**
 What a create's failure says when its machine was destroyed and no listing shows it.
 */
export const REMOVED_WORDS = 'and the listing no longer shows it';

/**
 What a create's failure says when the create had asked the provider for no machine at all.
 */
export const NO_MACHINE_WAS_ASKED_FOR_WORDS = 'nothing is left on backend';

/**
 What a create's failure says when a machine is left, before the backend it is left on.
 */
export const LEFT_ON_WORDS = 'is left on backend';

/**
 What a create's failure says before the one command that removes a machine it could not.
 */
export const REMOVE_IT_WITH_WORDS = 'remove it with:';

//endregion Constants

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
   The bounds this step and its removal run under.
   */
  readonly bounds: CreateBounds;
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

 @param machine - the run's log directory and name, its backend, the image word and the bounds

 @throws Error naming the name a listing already holds, or the create's own failure beside what became of its machine

 @example
 ```ts
 createTheMachine({ logDir, name: 'gb-r1', backend: GUEST_BACKENDS.ovh, bounds: CREATE_BOUNDS, });
 ```
 */
export function createTheMachine(machine: MachineToCreate,): void {
  /**
   The run's log directory, the name this run asks for and the backend it resolved.
   */
  const {
    logDir,
    name,
    backend,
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
   What became of the create: the machine it made, or the failure that stopped it.
   */
  const attempt = attemptTheCreate(machine,);
  if (attempt.answer === 'made')
    return;
  removeWhatAFailedCreateLeft({
    logDir,
    name,
    backend,
    cause: attempt.cause,
    bounds: machine.bounds,
  },);
}

/**
 Ask `mvm` for the machine, then make the folder a cloud guest's pushed files land in.

 @param machine - the run's log directory and name, its backend, the image word and the bounds

 @returns the machine this create made, or the failure that stopped it
 */
function attemptTheCreate(machine: MachineToCreate,): CreateAttempt {
  /**
   The run's log directory, the name it asks for, the backend it resolved, the image word and the bounds.
   */
  const {
    logDir,
    name,
    backend,
    imageWord,
    bounds,
  } = machine;
  try {
    host({
      options: { logDir, },
      command: 'mvm',
      args: [
        ...backend.mvmArgumentWords,
        'create',
        ...((imageWord === undefined) ? [] : [
          '--image',
          imageWord,
        ]),
        name,
      ],
      log: CREATE_LOG,
      timeoutMs: bounds.createMs,
    },);
    makeThePushedFolder({
      logDir,
      name,
      backend,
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
}: {
  readonly logDir: string;
  readonly name: string;
  readonly backend: GuestBackend;
},): void {
  /**
   The command that makes the folder, or nothing on a backend that mounts it at create time.
   */
  const command = backend.makesThePushedFolder;
  if (command === undefined)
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
  },);
}

//endregion The step

//region What a failed create left

/**
 One create that failed, and what the removal needs to find the machine it may have asked for.
 */
export type FailedCreate = {
  /**
   The run's log directory, which every command of the removal writes its own log into.
   */
  readonly logDir: string;
  /**
   The backend the run resolved, whose word every command of the removal names.
   */
  readonly backend: GuestBackend;
  /**
   The name the run asked the provider for.
   */
  readonly name: string;
  /**
   What ended the create, which the failure reports in its own words.
   */
  readonly cause: unknown;
  /**
   The bounds the removal runs under.
   */
  readonly bounds: CreateBounds;
};

/**
 What the removal's own `mvm destroy` did.
 */
type DestroyAttempt = { readonly answer: 'destroyed' } | {
  readonly answer: 'refused';
  /**
   What the destroy failed with, in its own words and including the log it wrote.
   */
  readonly words: string;
};

/**
 What the listing showed after the removal: no machine of that name, or the one that is still there.
 */
type ListingEnd = { readonly answer: 'gone' } | {
  readonly answer: 'listed';
  /**
   The state the last listing gave the machine.
   */
  readonly state: string;
  /**
   How long the listing was read for, in whole seconds.
   */
  readonly seconds: number;
};

/**
 Remove the machine a failed create asked its provider for, and say what became of it.

 The removal asks `mvm` to destroy the name this create asked for, on the backend this run resolved, and then reads
 the listing until it no longer shows that name or {@link CreateBounds.listingMs} has passed. It throws whatever the
 create's failure was, with what became of the machine beside it: that it was destroyed and no listing shows it, that
 the create had asked for nothing, or exactly which name is left on which backend, in which state, and the one command
 that removes it.

 A create killed while its request to the provider is still in flight can leave a machine that appears after the first
 listing: the reads continue for {@link CreateBounds.listingMs}, so such a machine is named rather than missed. The
 destroy is asked once, because a second ask would need a state this step cannot read from a listing alone, and a
 machine the provider is still building can refuse a delete it will take once the build ends.

 @param logDir - the run's log directory

 @param backend - the backend the run resolved

 @param name - the name the run asked the provider for

 @param cause - what ended the create

 @param bounds - the bounds the removal runs under

 @throws Error carrying the create's own failure and what became of the machine

 @example
 ```ts
 removeWhatAFailedCreateLeft({ logDir, backend: GUEST_BACKENDS.ovh, name: 'gb-r1', cause, bounds: CREATE_BOUNDS, });
 ```
 */
export function removeWhatAFailedCreateLeft({
  logDir,
  backend,
  name,
  cause,
  bounds,
}: FailedCreate,): never {
  console.log(
    `zfs fixture: the create of '${name}' failed; asking mvm to destroy '${name}' on backend '${backend.kind}'`,
  );
  /**
   Whether the destroy the removal asked for worked, and what it said when it did not.
   */
  const destroy = attemptDestroy({
    logDir,
    backend,
    name,
    bounds,
  },);
  /**
   What the listing showed after that: no machine of that name, or the one still there.
   */
  const listing = listingAfterRemoval({
    logDir,
    backend,
    name,
    bounds,
  },);
  if (listing.answer === 'gone') {
    throw new Error(
      `${createFailureText({
        backend,
        cause,
        name,
      },)}${
        (destroy.answer === 'destroyed')
          ? ` mvm destroyed '${name}' on backend '${backend.kind}', ${REMOVED_WORDS}.`
          : ` mvm could not destroy '${name}' (${destroy.words}), and the listing shows no machine of that name, so the create had asked the provider for none; ${NO_MACHINE_WAS_ASKED_FOR_WORDS} '${backend.kind}'.`
      }`,
    );
  }
  throw new Error(
    [
      createFailureText({
        backend,
        cause,
        name,
      },),
      `The machine '${name}' ${LEFT_ON_WORDS} '${backend.kind}': the listing still showed it as '${listing.state}' ${String(listing.seconds,)} s after the removal began, and ${
        (destroy.answer === 'destroyed')
          ? `mvm's destroy exited 0 without the listing letting it go`
          : `mvm's destroy failed (${destroy.words})`
      }.`,
      `A billed backend bills it until it is deleted, and a create refuses a name a listing still shows; ${REMOVE_IT_WITH_WORDS}`,
      `  mvm --backend ${backend.kind} destroy ${name}`,
    ].join('\n',),
  );
}

/**
 Ask `mvm` to destroy the machine, keeping its own words when it fails.

 @param logDir - the run's log directory

 @param backend - the backend the run resolved

 @param name - the name the run asked the provider for

 @param bounds - the bounds the removal runs under

 @returns whether the destroy exited 0, and what it said when it did not
 */
function attemptDestroy({
  logDir,
  backend,
  name,
  bounds,
}: {
  readonly logDir: string;
  readonly backend: GuestBackend;
  readonly name: string;
  readonly bounds: CreateBounds;
},): DestroyAttempt {
  try {
    host({
      options: { logDir, },
      command: 'mvm',
      args: [
        ...backend.mvmArgumentWords,
        'destroy',
        name,
      ],
      log: DESTROY_LOG,
      timeoutMs: bounds.removalMs,
    },);
    return {
      answer: 'destroyed',
    };
  }
  catch (caught) {
    return {
      answer: 'refused',
      words: String(caught,),
    };
  }
}

/**
 Read the listing until it no longer shows the name, or the wait runs out.

 @param logDir - the run's log directory

 @param backend - the backend the run resolved

 @param name - the name the run asked the provider for

 @param bounds - the bounds the removal runs under

 @returns that the name is gone, or the state the last listing gave it and how long it was read for
 */
function listingAfterRemoval({
  logDir,
  backend,
  name,
  bounds,
}: {
  readonly logDir: string;
  readonly backend: GuestBackend;
  readonly name: string;
  readonly bounds: CreateBounds;
},): ListingEnd {
  /**
   The clock the reads are measured against, so a wait that ran out says how long it ran.
   */
  const startedAt = Date.now();
  for (;;) {
    const listed = machinesListedIn(
      hostCapture({
        options: { logDir, },
        command: 'mvm',
        args: [
          ...backend.mvmArgumentWords,
          'list',
        ],
        log: LISTING_AFTER_A_FAILED_CREATE_LOG,
      },),
    )
      .find(function sameName(machine: MachineName,): boolean {
        return machine.name === name;
      },);
    if (listed === undefined) {
      return {
        answer: 'gone',
      };
    }
    if (Date.now() > (startedAt + bounds.listingMs)) {
      return {
        answer: 'listed',
        state: listed.state,
        seconds: Math.round((Date.now() - startedAt) / MILLISECONDS_PER_SECOND,),
      };
    }
    Atomics.wait(
      new Int32Array(
        new SharedArrayBuffer(Int32Array.BYTES_PER_ELEMENT,),
      ),
      0,
      0,
      bounds.pollMs,
    );
  }
}

/**
 The create's own failure, in the words a person needs before what became of the machine.

 @param backend - the backend the run resolved

 @param cause - what ended the create

 @param name - the name the run asked the provider for

 @returns one sentence naming the name, the backend and the create's own words
 */
function createFailureText({
  backend,
  cause,
  name,
}: {
  readonly backend: GuestBackend;
  readonly cause: unknown;
  readonly name: string;
},): string {
  return `creating '${name}' on backend '${backend.kind}' failed: ${String(cause,)}.`;
}

//endregion What a failed create left
