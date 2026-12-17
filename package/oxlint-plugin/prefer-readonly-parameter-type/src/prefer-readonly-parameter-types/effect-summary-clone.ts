/**
 Clones of cached direct effect summaries that fixed-point propagation may mutate.
 
 Kept apart from the cache module so the process layer, the persistent layer, and
 the cache's readers share one definition of what an independent summary seed is.
 
 @module
 */

import type { EffectSlot, } from './effect-slot-identity.ts';
import type { MutableEffectSummary, } from './effect-summary-model.ts';

/**
 Clones direct summary before fixed-point propagation mutates it.
 
 @param summary - Cached or newly scanned direct summary.
 
 @returns independent mutable fixed-point seed.
 */
function cloneSummary(summary: MutableEffectSummary,): MutableEffectSummary {
  return {
    /* Shared rather than copied. Ownership is derived from the declaration and never
     * mutated, so every clone can point at the same table. */
    slots: summary.slots,
    /* Deep, matching `opaqueProvenanceBySlot` below. A shallow copy would share
     * each origin set with the cached summary, so any later write through one would
     * be visible through the other, which is exactly what cloning exists to prevent. */
    bindingOriginBySymbolId: new Map(
      [...summary.bindingOriginBySymbolId
        .entries(),]
        .map(function cloneOrigins([symbolId, origins,],): [
          number,
          Set<EffectSlot>,
        ] {
          return [
            symbolId,
            new Set(origins,),
          ];
        },),
    ),
    directMutated: new Set(summary.directMutated,),
    directInvoked: new Set(summary.directInvoked,),
    directOpaque: new Set(summary.directOpaque,),
    opaqueProvenanceBySlot: new Map(
      [...summary.opaqueProvenanceBySlot
        .entries(),]
        .map(function cloneProvenance([slot, facts,],): [
          EffectSlot,
          Set<string>,
        ] {
          return [
            slot,
            new Set(facts,),
          ];
        },),
    ),
    mutated: new Set(summary.mutated,),
    invoked: new Set(summary.invoked,),
    opaque: new Set(summary.opaque,),
    directForeignBorrowed: new Set(summary.directForeignBorrowed,),
    directReturned: new Set(summary.directReturned,),
    returned: new Set(summary.returned,),
    relations: [...summary.relations,],
    elementApplications: [...summary.elementApplications,],
    resultApplications: [...summary.resultApplications,],
    calls: [...summary.calls,],
  };
}

/**
 Clones every summary in one map.
 
 @param summaries - Cached or created summaries.
 
 @returns independent mutable clones keyed identically.
 
 @example
 ```ts
 const copies = cloneSummaries(summaries);
 ```
 */
export function cloneSummaries(
  summaries: ReadonlyMap<string, MutableEffectSummary>,
): ReadonlyMap<string, MutableEffectSummary> {
  return new Map(
    [...summaries.entries(),]
      .map(function cloneEntry([key, summary,],): [
        string,
        MutableEffectSummary,
      ] {
        return [
          key,
          cloneSummary(summary,),
        ];
      },),
  );
}
