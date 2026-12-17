import type { ParsedLogKey, } from './local-storage-key.ts';

/**
 One adopted prior-run entry: its parsed identity plus the value length it
 occupies, captured once at adoption so eviction needs no re-read.
 */
export type PriorLogEntry = ParsedLogKey & { readonly chars: number; };

/**
 Mutable bookkeeping owned by a web storage engine and advanced by the shared
 eviction walk: the oldest still-present own slot, the next own slot to write,
 and the accounted footprint tally.
 */
export type WebStorageEvictionState = {
  lineCounter: number;
  oldestIndex: number;
  usedChars: number;
};

/**
 Adopted prior-run entries sorted oldest-first, with a cursor marking how far
 eviction has consumed them; entries before the cursor are already removed.
 */
export type AdoptedPriorLogEntries = {
  entries: readonly PriorLogEntry[];
  cursor: number;
};

/**
 Builds the oldest-first eviction walk shared by the localStorage and
 sessionStorage engines: adopted prior-run entries evict first (they predate
 everything this run wrote), then this run's own oldest still-present entry.
 Parameterised by the storage object and the engine's own-key function so each
 engine keeps its own parsing, quota, and reporting policy while the eviction
 walk and its footprint accounting live in one owner.
 
 @param ownKey - Builds this run's key for one batch slot.
 
 @param prior - Adopted prior-run entries and consumption cursor, mutated by eviction.
 
 @param state - Engine bookkeeping whose oldest index and footprint tally the walk advances.
 
 @param storage - Resolves the live web storage object, reading it lazily so a
 flagless Node process never touches the property at construction.
 
 @returns Walk exposing `hasEvictable` and `evictOldest`.
 
 @example
 ```ts
 const walk = createWebStorageEvictionWalk({
   ownKey: function ownKey(index: number): string { return `key.${String(index)}`; },
   prior: { entries: [], cursor: 0 },
   state: { lineCounter: 0, oldestIndex: 0, usedChars: 0 },
   storage: function getStorage(): Storage { return globalThis.sessionStorage; },
 });
 ```
 */
export function createWebStorageEvictionWalk({
  ownKey,
  prior,
  state,
  storage,
}: {
  readonly ownKey: (index: number,) => string;
  readonly prior: AdoptedPriorLogEntries;
  readonly state: WebStorageEvictionState;
  readonly storage: () => Pick<Storage, 'getItem' | 'removeItem'>;
},): {
  readonly evictOldest: () => void;
  readonly hasEvictable: () => boolean;
} {
  /**
   Reports whether anything remains this run's engine may evict: an adopted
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
    storage()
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
     Live storage object holding this run's entries.
     */
    const liveStorage = storage();
    /**
     Value being evicted, read back so its length can leave the footprint tally.
     */
    const evicted = liveStorage
      .getItem(key,);
    liveStorage
      .removeItem(key,);
    state.oldestIndex++;
    if (evicted !== null)
      state.usedChars = Math.max(
        0,
        state.usedChars - evicted.length,
      );
  }

  /**
   Evicts the single oldest thing this run's engine still owns: adopted
   prior-run entries first (they predate everything this run wrote), then this
   run's own oldest. Callers guard with {@link hasEvictable}.
   */
  function evictOldest(): void {
    if (evictOldestPrior())
      return;
    if (state.oldestIndex < state.lineCounter)
      evictOldestOwn();
  }

  return {
    evictOldest,
    hasEvictable,
  };
}
