import { reportLoggerInternalError, } from '../error-format.ts';
import {
  buildLogKey,
  compareLogKeys,
  LOG_KEY_PREFIX,
  parseLogKey,
  type ParsedLogKey,
} from './local-storage-key.ts';
import { detectSessionStorageQuotaChars, } from './session-storage-quota.ts';
import { isQuotaExceededError, } from './web-storage-quota-error.ts';

/**
 Radix for the run nonce so `Number.prototype.toString` yields compact
 alphanumerics.
 */
const NONCE_RADIX = 36;

/**
 Length of the run nonce; four base-36 characters make a same-millisecond
 collision between two sinks vanishingly unlikely while keeping keys short.
 */
const NONCE_LENGTH = 4;

/**
 Run stamp assigned to legacy flat keys (`monochromatic.log.{n}`), which
 predate run identities and therefore evict before every run-scoped entry.
 */
const LEGACY_RUN_STAMP = 0;

/**
 Run nonce assigned to legacy flat keys, sorting them stably by batch index.
 */
const LEGACY_RUN_NONCE = '';

/**
 One adopted prior-run entry: its parsed identity plus the value length it
 occupies, captured once at adoption so eviction needs no re-read.
 */
type PriorEntry = ParsedLogKey & { readonly chars: number; };

/**
 Parses a legacy flat sessionStorage log key (`monochromatic.log.{n}`), or
 reports it foreign by leaving `parsed` absent. Only the sessionStorage
 engine recognizes this shape, because earlier releases wrote it there;
 localStorage treats it as foreign host data.
 
 @param key - Candidate sessionStorage key.
 
 @returns Wrapper whose `parsed` property is present only for a legacy key.
 */
function parseLegacyFlatKey(key: string,): { readonly parsed?: ParsedLogKey; } {
  /**
   Prefix and its trailing dot every logger web storage key starts with.
   */
  const prefix = `${LOG_KEY_PREFIX}.`;
  if (!key.startsWith(prefix,))
    return {};
  /**
   Candidate batch index after the prefix.
   */
  const rest = key.slice(prefix.length,);
  if (rest.length === 0)
    return {};
  for (const character of rest) {
    if ((character < '0') || (character > '9'))
      return {};
  }
  return {
    parsed: {
      key,
      stamp: LEGACY_RUN_STAMP,
      nonce: LEGACY_RUN_NONCE,
      index: Math.trunc(Number(rest,),),
    },
  };
}

/**
 Parses a sessionStorage log key into the identity eviction may adopt:
 run-scoped keys first, then legacy flat keys from earlier releases.
 
 @param key - Candidate sessionStorage key.
 
 @returns Wrapper whose `parsed` property is present only for an adoptable key.
 */
function parseAdoptableKey(key: string,): { readonly parsed?: ParsedLogKey; } {
  /**
   Run-scoped identity of a current-shape key.
   */
  const runScoped = parseLogKey(key,);
  if (runScoped.parsed !== undefined)
    return runScoped;
  return parseLegacyFlatKey(key,);
}

/**
 Builds the persistence engine behind the sessionStorage sink: each `persist`
 lands one already-serialized batch under a run-scoped counter-incremented
 key, with proactive and reactive quota eviction. Run identity and counters
 live in this instance's closure (no module-global state), so independent
 sinks in one tab never collide on a counter and tests need no reset hook.
 
 sessionStorage survives reloads and tab restores, so a new sink instance
 faces leftover batches from the previous run in the same tab. On its first
 persist the engine adopts every strictly-parsed run-scoped entry left by
 other runs, plus legacy flat `monochromatic.log.{n}` entries from earlier
 releases, into its footprint tally and evicts those oldest-first before its
 own entries; without that, leftovers would fill the store until no run could
 write again, and a flat first key would be overwritten. Adoption is deferred
 to first persist so building the default sink set touches no storage on
 runtimes where the sink never verifies. Foreign keys, including probe keys
 and malformed names, are never counted and never evicted.
 
 The engine caps its own footprint (adopted entries included) at half the
 runtime's sessionStorage quota, proactively dropping oldest-first, and
 reactively drops again if the real store still overflows; see
 {@link createSessionStorageStore.persist}.
 
 @returns Engine exposing `persist` for one batch value per call.
 
 @example
 ```ts
 const store = createSessionStorageStore();
 store.persist('{"level":"info","message":"hi","timestamp":0}');
 ```
 */
export function createSessionStorageStore(): { readonly persist: (batch: string,) => void; } {
  /**
   Identity of this run, embedded in every key this engine writes: the stamp
   orders runs for cross-run eviction and the nonce keeps two sinks started
   in the same millisecond apart.
   */
  const runIdentity = {
    stamp: Date.now(),
    nonce: Math.random()
      .toString(NONCE_RADIX,)
      .slice(
      2,
      2 + NONCE_LENGTH,
      )
      .padEnd(
      NONCE_LENGTH,
      '0',
      ),
  };

  /**
   Instance-local write cursor, eviction watermark, and footprint tally:
   this run's own entries occupy the contiguous index range
   `[oldestIndex, lineCounter)` and `usedChars` tracks the code units the
   engine accounts for (adopted prior-run entries included) so the half-quota
   cap needs no re-summing. `reportedFailure` gates the give-up diagnostic to
   once per failure episode, re-armed by the next landed write.
   `adoptedPrior` defers the prior-run scan to the first persist, which only
   happens after verification.
   */
  const state: {
    lineCounter: number;
    oldestIndex: number;
    usedChars: number;
    reportedFailure: boolean;
    adoptedPrior: boolean;
  } = {
    lineCounter: 0,
    oldestIndex: 0,
    usedChars: 0,
    reportedFailure: false,
    adoptedPrior: false,
  };

  /**
   Prior-run entries adopted at first persist, sorted oldest-first, with a
   cursor marking how far eviction has consumed them; entries before the
   cursor are already removed. Prior entries always evict before this run's
   own, since they predate everything this run writes.
   */
  const prior: {
    entries: readonly PriorEntry[];
    cursor: number;
  } = {
    entries: [],
    cursor: 0,
  };

  /**
   Half the detected runtime sessionStorage quota, in UTF-16 code units, or
   `Number.POSITIVE_INFINITY` on an unrecognized runtime. The engine keeps
   its accounted footprint at or below this so the logger never claims more
   than half the store, leaving the rest for the host application. An
   infinite cap disables the proactive check, leaving only reactive
   quota-error eviction.
   */
  const capChars = detectSessionStorageQuotaChars() / 2;

  /**
   Builds this run's key for a batch slot.
   
   @param index - Zero-based batch slot within this run.
   
   @returns Run-scoped namespaced key.
   */
  function ownKey(index: number,): string {
    return buildLogKey({
      stamp: runIdentity.stamp,
      nonce: runIdentity.nonce,
      index,
    },);
  }

  /**
   Scans sessionStorage once for run-scoped entries left by other runs and
   legacy flat entries from earlier releases, sorts them oldest-first for
   eviction, and adds their lengths to the footprint tally. Entries another
   sink writes after this scan are invisible to the tally; the reactive quota
   loop covers that staleness.
   */
  function adoptPriorEntries(): void {
    /**
     Entry count at scan time; enumeration is by index because `Storage`
     exposes no iterator.
     */
    const total = globalThis.sessionStorage
      .length;
    /**
     Owned foreign-run entries found by the scan, unsorted.
     */
    const found: PriorEntry[] = [];
    for (let slot = 0; slot < total; slot++) {
      /**
       Key at this enumeration slot; `null` past the end under concurrent removal.
       */
      const key = globalThis.sessionStorage
        .key(slot,);
      if (key === null)
        continue;
      /**
       Parsed identity: run-scoped first, then the legacy flat shape.
       */
      const { parsed: identity, } = parseAdoptableKey(key,);
      if (identity === undefined)
        continue;
      if ((identity.stamp === runIdentity.stamp) && (identity.nonce === runIdentity.nonce))
        continue;
      /**
       Stored batch, read so its length enters the footprint tally.
       */
      const value = globalThis.sessionStorage
        .getItem(key,);
      if (value === null)
        continue;
      found.push({
        ...identity,
        chars: value.length,
      },);
    }
    prior.entries = found.toSorted(function byOldestFirst(
      first,
      second,
    ) {
      return compareLogKeys({
        first,
        second,
      },);
    },);
    state.usedChars += found.reduce(
      function sumChars(
        sum,
        entry,
      ) {
        return sum + entry.chars;
      },
      0,
    );
  }

  /**
   Reports whether anything remains this engine may evict: an adopted
   prior-run entry past the cursor, or one of this run's own entries.
   
   @returns Whether an eviction call would reclaim something.
   */
  function hasEvictable(): boolean {
    /**
     Count of adopted prior-run entries; those before the cursor are gone.
     */
    const priorCount = prior.entries
      .length;
    return (prior.cursor < priorCount)
      || (state.oldestIndex < state.lineCounter);
  }

  /**
   Removes the oldest not-yet-evicted adopted prior-run entry, if one
   remains. Its length leaves the tally from the adoption snapshot: prior
   keys are never rewritten (counters only advance), so a re-read could only
   observe the same value or a concurrent removal, and in both cases the
   snapshot is what the tally counted.
   
   @returns Whether a prior-run entry was evicted.
   */
  function evictOldestPrior(): boolean {
    /**
     Oldest remaining adopted entry, or `undefined` when all are consumed.
     */
    const entry = prior.entries[prior.cursor];
    if (entry === undefined)
      return false;
    prior.cursor++;
    globalThis.sessionStorage
      .removeItem(entry.key,);
    state.usedChars = Math.max(
      0,
      state.usedChars - entry.chars,
    );
    return true;
  }

  /**
   Removes this run's oldest still-present entry, advancing the watermark
   and subtracting the reclaimed entry's code units from the running
   footprint. Reading the value back before removal keeps `usedChars` honest
   even if the entry drifted from what was written.
   */
  function evictOldestOwn(): void {
    /**
     Key of the oldest owned entry, removed to reclaim its slot and its space.
     */
    const key = ownKey(state.oldestIndex,);
    /**
     Value being evicted, read back so its length can leave the footprint tally.
     */
    const evicted = globalThis.sessionStorage
      .getItem(key,);
    globalThis.sessionStorage
      .removeItem(key,);
    state.oldestIndex++;
    if (evicted !== null)
      state.usedChars = Math.max(
        0,
        state.usedChars - evicted.length,
      );
  }

  /**
   Evicts the single oldest thing the engine still owns: adopted prior-run
   entries first (they predate everything this run wrote), then this run's
   own oldest. Callers guard with {@link hasEvictable}.
   */
  function evictOldest(): void {
    if (evictOldestPrior())
      return;
    if (state.oldestIndex < state.lineCounter)
      evictOldestOwn();
  }

  /**
   Persists one serialized batch to sessionStorage under this run's next
   counter-incremented key.
   
   The first call adopts prior-run entries into the footprint tally. Each
   call then proactively evicts oldest-first (prior runs before this run's
   own) until the accounted footprint fits under half the runtime's
   sessionStorage quota, writes, and on a quota overflow (the store being
   fuller than the tally accounts for) evicts and retries until the batch
   fits or nothing owned remains to drop. A batch larger than the whole quota
   therefore evicts everything owned, then reports and gives up rather than
   looping forever. A non-quota failure is reported without any eviction. The
   sink only persists after verification, so no availability guard is needed
   here.
   
   @param batch - Serialized JSONL batch to persist.
   */
  function persist(batch: string,): void {
    if (!state.adoptedPrior) {
      state.adoptedPrior = true;
      adoptPriorEntries();
    }

    /**
     Code units this batch adds; the key's length is left out as a negligible near-constant.
     */
    const batchChars = batch.length;

    // Proactively reclaim space so the accounted footprint stays under the
    // half-quota cap, dropping oldest-first while anything owned remains. An
    // infinite cap (unrecognized runtime) makes the guard always false.
    while (hasEvictable() && ((state.usedChars + batchChars) > capChars)) {
      evictOldest();
    }

    /**
     Write-attempt bound: one try for each entry still available to evict,
     followed by one final try after every owned entry has been removed.
     */
    const maxWriteAttempts = (prior
      .entries
      .length
      - prior.cursor)
      + (state.lineCounter - state.oldestIndex)
      + 1;
    for (let writeAttempt = 0; writeAttempt < maxWriteAttempts; writeAttempt++) {
      try {
        globalThis.sessionStorage
          .setItem(
          ownKey(state.lineCounter,),
          batch,
          );
        state.lineCounter++;
        state.usedChars += batchChars;
        // A landed write re-arms a single give-up report for the next episode.
        state.reportedFailure = false;
        return;
      }
      catch (error: unknown) {
        if (isQuotaExceededError(error,) && hasEvictable()) {
          evictOldest();
          continue;
        }
        // Report once per failure episode, not once per unwritable batch, so a
        // persistently full store does not flood the console every flush.
        if (!state.reportedFailure) {
          reportLoggerInternalError({
            context: 'sessionStorage sink record write failed (repeats suppressed until a write next succeeds)',
            error,
          },);
          state.reportedFailure = true;
        }
        return;
      }
    }
  }

  return { persist, };
}
