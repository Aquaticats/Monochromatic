/**
 Uncertain effect provenance propagation across owned calls.
 
 @module
 */

import type { EffectSlot, } from './effect-slot-identity.ts';
import { calleeSlotOrigins, } from './effect-slot-projection.ts';
import {
  addEffectSlot,
  type CallEdge,
  type MutableEffectSummary,
  EFFECT_SLOT_UNAVAILABLE,
} from './effect-summary-model.ts';

/**
 Adds uncertainty provenance facts for one caller parameter.
 
 @param target - Caller provenance map receiving facts.
 
 @param affectedSlot - Caller slot affected by uncertain boundary.
 
 @param provenanceFacts - Callee provenance facts to propagate.
 
 @returns whether target changed.
 
 @mutates target - Adds previously unseen uncertainty provenance facts.
 
 @example
 ```ts
 addUncertaintyProvenance({ target, affectedSlot, provenanceFacts });
 ```
 */
export function addUncertaintyProvenance({
  target,
  affectedSlot,
  provenanceFacts,
}: {
  readonly target: Map<EffectSlot, Set<string>>;
  readonly affectedSlot: EffectSlot | typeof EFFECT_SLOT_UNAVAILABLE;
  readonly provenanceFacts: ReadonlySet<string>;
},): boolean {
  if (affectedSlot === EFFECT_SLOT_UNAVAILABLE)
    return false;
  /**
   Existing caller provenance or new accumulator.
   */
  const callerFacts = target.get(affectedSlot,) ?? new Set<string>();
  /**
   Size before union detects fixed-point progress.
   */
  const priorSize = callerFacts.size;
  provenanceFacts.forEach(function add(provenance,): void {
    callerFacts.add(provenance,);
  },);
  target.set(
    affectedSlot,
    callerFacts,
  );
  return callerFacts.size !== priorSize;
}

/**
 Marks one captured caller origin opaque with its provenance facts.
 
 The slot step is shared, while provenance source stays the caller's argument
 because two channels deliberately differ: a kept capture copies the callee's own
 uncertainty facts, and a retained result adds its own retention fact. Progress
 counts fact growth as well as slot growth, because a later fixed-point pass reads
 the facts to carry a cause across an edge.
 
 @param summary - Caller summary receiving opacity and provenance.
 
 @param affectedSlot - Caller origin marked opaque.
 
 @param provenanceFacts - Facts explaining why the origin is opaque.
 
 @returns whether the opaque slot set or provenance facts grew.
 
 @mutates summary - Adds opaque slot and provenance facts.
 
 @example
 ```ts
 markOpaqueWithProvenance({ summary, affectedSlot: origin, provenanceFacts });
 ```
 */
export function markOpaqueWithProvenance({
  summary,
  affectedSlot,
  provenanceFacts,
}: {
  readonly summary: MutableEffectSummary;
  readonly affectedSlot: EffectSlot | typeof EFFECT_SLOT_UNAVAILABLE;
  readonly provenanceFacts: ReadonlySet<string>;
},): boolean {
  /**
   Whether the opaque slot set gained this origin.
   */
  const slotChanged = addEffectSlot({
    target: summary.opaque,
    value: affectedSlot,
  },);
  /**
   Whether provenance facts gained an unseen cause.
   */
  const provenanceChanged = addUncertaintyProvenance({
    target: summary.opaqueProvenanceBySlot,
    affectedSlot,
    provenanceFacts,
  },);
  return slotChanged || provenanceChanged;
}

/**
 Maps opaque or documented uncertainty provenance through one owned call edge.
 
 @param summary - Caller summary receiving provenance.
 
 @param calleeSummary - Callee summary providing provenance facts.
 
 @param edge - Caller-to-callee argument mapping.
 
 @param calleeIndexes - Callee parameters carrying uncertain effects.
 
 @returns whether caller provenance changed.
 
 @mutates summary - Adds caller uncertainty provenance inherited from callee.
 
 @example
 ```ts
 propagateUncertaintyProvenance({ summary, calleeSummary, edge, calleeIndexes });
 ```
 */
export function propagateUncertaintyProvenance({
  summary,
  calleeSummary,
  edge,
  calleeIndexes,
}: {
  readonly summary: MutableEffectSummary;
  readonly calleeSummary: MutableEffectSummary;
  readonly edge: CallEdge;
  readonly calleeIndexes: ReadonlySet<EffectSlot>;
},): boolean {
  /**
   Whether any caller provenance fact was added.
   */
  let changed = false;
  for (const calleeIndex of calleeIndexes) {
    /**
     Caller parameters packaged into uncertain callee parameter.
     */
    const callerIndexes = calleeSlotOrigins({
      edge,
      ownership: calleeSummary.slots,
      slot: calleeIndex,
    },);
    /**
     Provenance facts attached to uncertain callee parameter.
     */
    const provenanceFacts = calleeSummary.opaqueProvenanceBySlot
      .get(calleeIndex,)
      ?? new Set<string>();
    for (const callerIndex of callerIndexes) {
      changed = addUncertaintyProvenance({
        target: summary.opaqueProvenanceBySlot,
        affectedSlot: callerIndex,
        provenanceFacts,
      },) || changed;
    }
  }
  return changed;
}
