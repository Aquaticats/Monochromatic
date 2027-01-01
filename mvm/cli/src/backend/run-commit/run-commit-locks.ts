/**
 Holding the locks a `run-commit` needs: the template name the chosen place
 creates or labels its machine under, and yesterday's legacy template name,
 so a sweep sees either name held.

 @module
 */

import {
  acquireRunCommitLock,
  type RunCommitMachineLock,
} from './run-commit-lock.ts';

/**
 Sentinel standing for a holder with no lock currently held.
 */
const NO_HELD_LOCK: unique symbol = Symbol('run-commit template GUARD currently ABSENT',);

/**
 Holds the first and optional second distinct lock name, letting both go on
 dispose and rolling the first back when the second is busy.

 @param names - one or two lock names to hold in order

 @returns the held locks as one async disposable

 @throws Error when more than two lock names are given

 @throws RunCommitMachineBusyError when one name is already held

 @example
 ```ts
 await using _locks = await acquireRunCommitLocks({ names: ['fix-lint', 'wt-0123456789ab'] });
 ```
 */
export async function acquireRunCommitLocks({
  names,
}: {
  readonly names: readonly string[];
},): Promise<AsyncDisposable> {
  /**
   First distinct lock name to hold, or undefined when none was given.
   */
  const [first, second, extra,] = new Set(names,);
  if (extra !== undefined)
    throw new Error('run-commit holds at most two template locks at once',);
  if (first === undefined) {
    return {
      async [Symbol.asyncDispose](): Promise<void> {
        // Nothing to release.
      },
    };
  }
  /**
   First held lock, released when the second cannot be held.
   */
  const firstLock: RunCommitMachineLock = await acquireRunCommitLock({ name: first, },);
  if (second === undefined)
    return firstLock;
  try {
    /**
     Second held lock, released before the first.
     */
    const secondLock: RunCommitMachineLock = await acquireRunCommitLock({ name: second, },);
    return {
      async [Symbol.asyncDispose](): Promise<void> {
        await secondLock[Symbol.asyncDispose]();
        await firstLock[Symbol.asyncDispose]();
      },
    };
  }
  catch (error: unknown) {
    await firstLock[Symbol.asyncDispose]();
    throw error;
  }
}

/**
 One mutable lock holder a run uses as it moves from its provisional names to
 the chosen place's template name.
 */
export type RunCommitLockHolder = {
  /**
   Replaces the held names with this template name and its optional legacy name.
   */
  readonly hold: (request: {
    readonly provider: string;
    readonly templateName: string;
    readonly legacyTemplateName?: string;
  },) => Promise<void>;
  /**
   Releases every held lock.
   */
  readonly release: () => Promise<void>;
};

/**
 Creates one run's lock holder.

 @param planTemplateName - plan's template name, which Google Cloud labels use as the lock key

 @returns holder whose `hold` replaces the held names and whose `release` lets them go

 @example
 ```ts
 const holder = createRunCommitLockHolder('memory-rented-01234567');
 await holder.hold({ provider: 'beam', templateName: 'memory-rented-e0123' });
 await holder.release();
 ```
 */
export function createRunCommitLockHolder(
  planTemplateName: string,
): RunCommitLockHolder {
  /**
   Current held disposable and the key of its names.
   */
  const state: {
    held: AsyncDisposable | typeof NO_HELD_LOCK;
    key: string;
  } = {
    held: NO_HELD_LOCK,
    key: '',
  };
  return {
    async hold({
      legacyTemplateName,
      provider,
      templateName,
    },): Promise<void> {
      /**
       Name Google Cloud labels name, so its lock key is the plan's template name.
       */
      const lockTemplateName = (provider === 'gcloud') ? planTemplateName : templateName;
      /**
       Distinct names this hold asks for.
       */
      const names = [
        lockTemplateName,
        ...((legacyTemplateName === undefined) ? [] : [legacyTemplateName,]),
      ];
      /**
       Sorted key telling whether the held names already match.
       */
      const key = [...new Set(names,),].toSorted()
        .join('|',);
      if ((state.held !== NO_HELD_LOCK) && (state.key === key))
        return;
      /**
       Previous held disposable, let go before the new names are held.
       */
      const previous = state.held;
      state.held = NO_HELD_LOCK;
      state.key = '';
      if (previous !== NO_HELD_LOCK)
        await previous[Symbol.asyncDispose]();
      /**
       Locks newly held for these names.
       */
      const held = await acquireRunCommitLocks({ names, },);
      state.held = held;
      state.key = key;
    },
    async release(): Promise<void> {
      /**
       Held disposable being let go.
       */
      const previous = state.held;
      state.held = NO_HELD_LOCK;
      state.key = '';
      if (previous !== NO_HELD_LOCK)
        await previous[Symbol.asyncDispose]();
    },
  };
}

/**
 Holds a run's initial template names and returns the holder as one async
 disposable that also lets them go when the run ends.

 @param plan - names of the run's plan, new template name and optional legacy name

 @returns lock holder disposable, held for the initial names

 @throws RunCommitMachineBusyError when one name is already held

 @example
 ```ts
 await using locks = await startRunCommitLocks({ templateName: 'memory-rented-01234567' });
 ```
 */
export async function startRunCommitLocks(
  plan: {
    readonly legacyTemplateName?: string;
    readonly templateName: string;
  },
): Promise<RunCommitLockHolder & AsyncDisposable> {
  /**
   Holder whose locks this function starts and returns.
   */
  const holder = createRunCommitLockHolder(plan.templateName,);
  await holder.hold({
    ...((plan.legacyTemplateName === undefined) ? {} : { legacyTemplateName: plan.legacyTemplateName, }),
    provider: 'gcloud',
    templateName: plan.templateName,
  },);
  return {
    ...holder,
    async [Symbol.asyncDispose](): Promise<void> {
      await holder.release();
    },
  };
}
