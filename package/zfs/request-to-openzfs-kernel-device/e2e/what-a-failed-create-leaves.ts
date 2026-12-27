// The machine a failed create leaves: the destroy it asks for, and the listing it reads until the name is gone.
//
// What:  asks `mvm destroy` for the name a failed create asked its provider for, on the backend the run resolved, reads
//        the listing until that name is gone or the budget runs out, and throws the create's own failure carrying what
//        became of the machine.
// Why its own module: the step that creates the machine and the removal that ends it are two things a reader needs
//        apart, and the bounds the removal runs under are three of the four the create names, so this module needs no
//        part of the create's own code.
// Why once: a second destroy ask would need a state a listing alone does not prove, and a machine a provider is still
//        building can refuse a delete it would take a minute later.

import type { GuestBackend, } from './guest-backend.ts';
import { removeRunOwnedNote, } from './the-note-a-suite-leaves-about-its-machine.ts';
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
 What a create's failure says when no listing shows the machine, though the destroy did not exit 0.
 */
export const NOTHING_IS_LEFT_WORDS = 'nothing of that name is left on backend';

/**
 What a create's failure says when a machine is left, before the backend it is left on.
 */
export const LEFT_ON_WORDS = 'is left on backend';

/**
 What a create's failure says before the one command that removes a machine it could not.
 */
export const REMOVE_IT_WITH_WORDS = 'remove it with:';

/**
 What a create's failure says before the one command that reads a listing, where the machine's fate is unknown.
 */
export const CHECK_THE_LISTING_WORDS = 'check with:';

/**
 What a create's failure says when a listing could not be read, so whether the machine is left is unknown.
 */
export const LISTING_UNREADABLE_WORDS = 'the listing could not be read';

/**
 The bounds the removal runs under, which are three of the four a create names.
 */
export type RemovalBounds = {
  /**
   Milliseconds the removal's own `mvm destroy` may take before the step reads the listing instead.
   */
  readonly removalMs: number;
  /**
   Milliseconds the removal keeps reading the listing for the name it asked to be destroyed.
   */
  readonly listingMs: number;
  /**
   Milliseconds between two reads of that listing.
   */
  readonly pollMs: number;
};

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
  readonly bounds: RemovalBounds;
  /**
   The environment every command of the removal is started with, or `undefined` for this process's own.

   A check names one, so the home the removal's `mvm` may write to is the check's own
   (`the-home-a-check-writes-under.ts`); the recipe names none.
   */
  readonly environment?: Readonly<Record<string, string>>;
};

/**
 The one fact about a listed machine this removal compares: the name the run gave it.
 */
type MachineName = {
  /**
   The name the run gave the machine.
   */
  readonly name: string;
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

//endregion Constants

//region The removal

/**
 What one read of the listing showed.
 */
type Reading = { readonly answer: 'gone' } | {
  readonly answer: 'listed';
  /**
   The state that read gave the machine.
   */
  readonly state: string;
} | {
  readonly answer: 'unreadable';
  /**
   What the read failed with, in its own words and including the log it wrote.
   */
  readonly words: string;
};

/**
 What the reads of the listing ended with: no machine of that name, one still there, or a listing that could not be
 read, which leaves whether the machine is there unknown.
 */
type ListingEnd = { readonly answer: 'gone' } | {
  readonly answer: 'listed';
  /**
   The state the last read that showed the machine gave it.
   */
  readonly state: string;
  /**
   How long the listing was read for, in whole seconds.
   */
  readonly seconds: number;
} | {
  readonly answer: 'unreadable';
  /**
   What the last read that failed said, or why no read finished in the time the bounds allowed.
   */
  readonly words: string;
};

/**
 Remove the machine a failed create asked its provider for, and say what became of it.

 The removal asks `mvm` to destroy the name this create asked for, on the backend this run resolved, and then reads
 the listing until it no longer shows that name, each read bounded by what is left of {@link CreateBounds.listingMs}.
 It throws whatever the create's failure was, with what became of the machine beside it: that it was destroyed and no
 listing shows it, that no listing shows it though the destroy said otherwise, that the listing could not be read, or
 exactly which name is left on which backend, in which state, and the one command that removes it.

 A create killed while its request to the provider is still in flight can leave a machine that appears after the first
 listing: the reads continue for {@link CreateBounds.listingMs}, so such a machine is named rather than missed, and a
 request the provider had not listed when the reads ended is named as unknown rather than as absent.
 The destroy is asked once, because a second ask would need a state this step cannot read from a listing alone, and a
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
export async function removeWhatAFailedCreateLeft({
  logDir,
  backend,
  name,
  cause,
  bounds,
  environment,
}: FailedCreate,): Promise<never> {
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
    ...((environment === undefined) ? {} : { environment, }),
  },);
  if (destroy.answer === 'destroyed')
    await removeRunOwnedNote({ name, },);
  /**
   What the listing showed after that: no machine of that name, the one still there, or nothing it could read.
   */
  const listing = listingAfterRemoval({
    logDir,
    backend,
    name,
    bounds,
    ...((environment === undefined) ? {} : { environment, }),
  },);
  if (listing.answer === 'unreadable') {
    throw new Error(
      [
        createFailureText({
          backend,
          cause,
          name,
        },),
        `${LISTING_UNREADABLE_WORDS} (${listing.words}), so whether '${name}' is left on backend '${backend.kind}' is unknown, and ${
          (destroy.answer === 'destroyed')
            ? `mvm's destroy exited 0`
            : `mvm's destroy failed (${destroy.words})`
        }.`,
        `A create refuses a name a listing still shows, and a billed backend bills a machine until it is deleted; ${CHECK_THE_LISTING_WORDS}`,
        `  mvm --backend ${backend.kind} list`,
      ].join('\n',),
    );
  }
  if (listing.answer === 'gone') {
    throw new Error(
      `${createFailureText({
        backend,
        cause,
        name,
      },)}${
        (destroy.answer === 'destroyed')
          ? ` mvm destroyed '${name}' on backend '${backend.kind}', ${REMOVED_WORDS}.`
          : ` mvm's destroy did not exit 0 (${destroy.words}), and no listing shows '${name}' on backend '${backend.kind}', so ${NOTHING_IS_LEFT_WORDS} '${backend.kind}'. A request a provider took but had not listed yet can appear later; ${CHECK_THE_LISTING_WORDS}\n  mvm --backend ${backend.kind} list`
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
  environment,
}: {
  readonly logDir: string;
  readonly backend: GuestBackend;
  readonly name: string;
  readonly bounds: RemovalBounds;
  readonly environment?: Readonly<Record<string, string>>;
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
      ...((environment === undefined) ? {} : { environment, }),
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
 Read the listing once, under the bound one host command gets.

 @param logDir - the run's log directory

 @param backend - the backend the run resolved

 @param name - the name the run asked the provider for

 @returns whether the name is gone, the state it showed, or what the read failed with
 */
function readTheListing({
  logDir,
  backend,
  name,
  environment,
}: {
  readonly logDir: string;
  readonly backend: GuestBackend;
  readonly name: string;
  readonly environment?: Readonly<Record<string, string>>;
},): Reading {
  try {
    /**
     The machine of that name this read showed, or nothing when it showed none.
     */
    const listed = machinesListedIn(
      hostCapture({
        options: { logDir, },
        command: 'mvm',
        args: [
          ...backend.mvmArgumentWords,
          'list',
        ],
        log: LISTING_AFTER_A_FAILED_CREATE_LOG,
        ...((environment === undefined) ? {} : { environment, }),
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
    return {
      answer: 'listed',
      state: listed.state,
    };
  }
  catch (caught) {
    return {
      answer: 'unreadable',
      words: String(caught,),
    };
  }
}

/**
 Read the listing again every {@link RemovalBounds.pollMs} until it no longer shows the name, waiting at most
 {@link RemovalBounds.listingMs} between the first read and the last.

 Each read is one host command under the bound those get, so a listing that is merely slow is read rather than killed by
 the removal's own budget: the budget bounds the waiting, not one read.

 @param logDir - the run's log directory

 @param backend - the backend the run resolved

 @param name - the name the run asked the provider for

 @param bounds - the bounds the removal runs under

 @returns that the name is gone, the state the last read gave it and how long that took
 */
function listingAfterRemoval({
  logDir,
  backend,
  name,
  bounds,
  environment,
}: {
  readonly logDir: string;
  readonly backend: GuestBackend;
  readonly name: string;
  readonly bounds: RemovalBounds;
  readonly environment?: Readonly<Record<string, string>>;
},): ListingEnd {
  /**
   The clock the reads are measured against.
   */
  const startedAt = Date.now();
  /**
   When the waiting stops, whatever the last read showed.
   */
  const deadline = startedAt + bounds.listingMs;
  // A block of its own, so the state the loop carries is not a `let` at the function's root.
  {
    /**
     The state the last read that showed the machine gave it, empty when no read showed one.
     */
    let lastState = '';
    for (;;) {
      /**
       What this read of the listing showed.
       */
      const reading = readTheListing({
        logDir,
        backend,
        name,
        ...((environment === undefined) ? {} : { environment, }),
      },);
      if (reading.answer === 'gone') {
        return {
          answer: 'gone',
        };
      }
      if (reading.answer === 'unreadable') {
        return {
          answer: 'unreadable',
          words: reading.words,
        };
      }
      lastState = reading.state;
      /**
       What is left of the waiting after this read.
       */
      const remaining = deadline - Date.now();
      if (remaining <= 0) {
        return {
          answer: 'listed',
          state: lastState,
          seconds: Math.ceil((Date.now() - startedAt) / MILLISECONDS_PER_SECOND,),
        };
      }
      Atomics.wait(
        new Int32Array(
          new SharedArrayBuffer(Int32Array.BYTES_PER_ELEMENT,),
        ),
        0,
        0,
        Math.min(
          bounds.pollMs,
          remaining,
        ),
      );
    }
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

//endregion The removal
