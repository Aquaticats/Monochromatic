/**
 Element-flow effect propagation for read-only view receivers.
 
 @module
 */

import {
  parameterCarriesSlot,
  provenanceOfParameter,
} from './effect-slot-projection.ts';
import { retentionProvenance, } from './effect-retention-provenance.ts';
import {
  addEffectSlot,
  type MutableEffectSummary,
} from './effect-summary-model.ts';
import { addUncertaintyProvenance, } from './effect-uncertainty-provenance.ts';

/**
 Propagates observer effects from read-only view elements to their receiver.
 
 Runs per summary rather than per call edge, because the member handing state
 to the observer belongs to the default library and therefore never has a
 summary of its own for an edge to point at.
 
 An observer that mutates receiver-reachable state marks the receiver mutated,
 matching how the same mutation surfaces when it reaches the observer through
 an owned callee instead. One that leaves such state unresolved marks the
 receiver opaque and carries the provenance, so the diagnostic still names the
 call that could not be derived.
 
 @param summaries - Owned callable summaries by declaration key.
 
 @param summary - Caller summary receiving observer effects.
 
 @returns whether caller summary changed.
 
 @mutates summary - Adds receiver mutation and uncertainty effects.
 
 @example
 ```ts
 propagateElementApplications({ summaries, summary });
 ```
 */
export function propagateElementApplications({
  summaries,
  summary,
}: {
  readonly summaries: ReadonlyMap<string, MutableEffectSummary>;
  readonly summary: MutableEffectSummary;
},): boolean {
  /**
   Whether any observer effect changed caller summary.
   */
  let changed = false;
  for (const application of summary.elementApplications) {
    /**
     Summary for the owned observer passed to the read-only view member.
     */
    const observerSummary = summaries.get(application.callbackKey,);
    if (observerSummary === undefined)
      continue;
    /**
     Retention fact naming the collection call whose result keeps receiver state.
     */
    const observerReturnRetention = retentionProvenance({
      target: `the result of ${application.memberName}`,
      location: application.callSiteLocation,
    },);
    for (const parameterIndex of application.observerParameterIndexes) {
      /* Positions here name observer parameters, not observer slots. An observer that
       * destructures its element records writes against property slots, so its slot sets
       * are projected before being asked, exactly as callback relations are. */
      /**
       Whether observer mutates receiver-reachable state at this position.
       */
      const observerMutated = parameterCarriesSlot({
        ownership: observerSummary.slots,
        slots: observerSummary.mutated,
        parameterIndex,
      },);
      /**
       Whether observer leaves receiver-reachable state unresolved here.
       */
      const observerOpaque = parameterCarriesSlot({
        ownership: observerSummary.slots,
        slots: observerSummary.opaque,
        parameterIndex,
      },);
      /**
       Whether mutation propagation changed caller summary.
       */
      const mutationChanged = observerMutated
        && addEffectSlot({
          target: summary.mutated,
          value: application.receiverSlot,
        },);
      /**
       Whether opaque propagation changed caller summary.
       */
      const opaqueChanged = observerOpaque
        && addEffectSlot({
          target: summary.opaque,
          value: application.receiverSlot,
        },);
      /* An observer that hands its element back puts receiver state into the member's
       * result. `rows.map(row => row)` and `rows.map(row => ({ row }))` both build a
       * container the caller can write through, and neither the mutation nor the opacity
       * dimension sees it: the observer performs no write and resolves everything it
       * touches. Only its returned set names it.
       *
       * The slot stays in `opaque` because preference withholding and propagation read that
       * set, but its provenance is a retention fact naming the member and call site rather
       * than an unresolved call. A pure identity observer therefore withholds silently,
       * while an observer that also performs an unresolved operation keeps that call's fact
       * and still reports it. The fresh-object projection issue #414 reports remains clean.
       *
       * The distinction between a proven-empty returned set and an unresolved one is
       * carried by the opacity dimension rather than by a second representation of
       * absence. Measured: `row => unknownClone(row)` records an empty returned set and
       * `opaque: [0]`, so the unresolved case is refused by the branch above rather than
       * discharged by this one. */
      /**
       Whether observer hands receiver-reachable state back through its result.
       */
      const observerReturned = parameterCarriesSlot({
        ownership: observerSummary.slots,
        slots: observerSummary.returned,
        parameterIndex,
      },);
      /**
       Whether returned-state propagation changed caller summary.
       */
      const returnedChanged = observerReturned
        && addEffectSlot({
          target: summary.opaque,
          value: application.receiverSlot,
        },);
      /**
       Observer opacity provenance copied from the observer summary.
       */
      const propagatedFacts = (observerOpaque || observerReturned)
        ? provenanceOfParameter({
          ownership: observerSummary.slots,
          provenanceBySlot: observerSummary.opaqueProvenanceBySlot,
          parameterIndex,
        },)
        : undefined;
      /**
       Provenance facts to record against the receiver slot, including observer retention.
       */
      const receiverFacts = new Set(propagatedFacts ?? [],);
      if (observerReturned)
        receiverFacts.add(observerReturnRetention,);
      /**
       Whether observer uncertainty provenance changed caller summary.
       */
      const provenanceChanged = (receiverFacts.size > 0)
        && addUncertaintyProvenance({
          target: summary.opaqueProvenanceBySlot,
          affectedSlot: application.receiverSlot,
          provenanceFacts: receiverFacts,
        },);
      changed = mutationChanged
        || opaqueChanged
        || returnedChanged
        || provenanceChanged
        || changed;
    }
  }
  return changed;
}
