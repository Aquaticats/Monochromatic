/**
 The lines the slot-state arm prints, one per class and per arm plan step 12 runs, in the place the driver and the
 control that holds the driver to the arm both read them from.

 What:
  The markers a run must find in the guest's arm log, and the driver's whole expectation of that log.
 Why:
  The arm is a Rust file of the guest's build and the driver is TypeScript, so the two languages share no constant. The
  list sits here rather than in the driver, because the driver runs its step as it is imported and no control can
  import it; `slot-state-arm-marker-lines.unit.test.ts` imports this module and holds it to the arm's own source, so a
  line the arm stops printing and a marker nobody prints are both a failing control instead of a guest round
  (`e2e/README.md`, "The slot-state arm": one run ended 1 because a marker kept a word the arm no longer printed).

  The removal of the known unmounted clone is two markers, because the arm proves both answers: an unforced removal of a
  clone unmounted from its slot refuses and names the one force that passes it, and that one force removes it.
 */
export const SLOT_STATE_ARM_MARKERS = [
  'SLOT-STATE mounted class=mounted managed clone dataset=',
  'SLOT-STATE record-behind-mount class=cannot be proved',
  'SLOT-STATE unmounted class=known unmounted clone intent=mount-requested',
  'SLOT-STATE scene slot=removal class=known unmounted clone',
  'SLOT-STATE scene slot=aliased-removal class=known unmounted clone',
  'SLOT-STATE pending-add class=pending add',
  'SLOT-STATE pending-removal class=pending removal',
  'MOVE-REFUSAL mounted cause=bound',
  'MOVE-REFUSAL mounted git=refused-busy',
  'MOVE-REFUSAL wrapper-mounted cause=bound status=refused',
  'MOVE-REFUSAL unmounted cause=bound',
  'MOVE-REFUSAL wrapper-unmounted cause=bound status=refused',
  'MOVE-REFUSAL unmounted git=succeeded',
  'REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands',
  'REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone',
  'REMOVAL wrapper-through-a-shell-alias class=known-unmounted-clone status=removed clone=gone records=gone',
  'PRUNE-POINTER intact registration=kept',
  'PRUNE-POINTER restored registration=kept',
  'REPAIR damaged registration=stands',
  'REPAIR pruned registration=gone',
  'SLOT-STATE done',
] as const;
