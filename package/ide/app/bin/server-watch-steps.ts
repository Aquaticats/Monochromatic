// The labelled plan steps of the server-watch inspection and the events each step returned.
// What: finds a plan step by its label, returns the event that names the step's position, and reads the `ready`
//       figure from the step labelled `ready`.
// Why: every other figure of a server-watch case record is read by its step's label; reading `ready` by position
//      would mark a server that did start as not ready once a plan gains a step before `ready`.
// Tested in server-watch-steps.test.ts.

/**
 One plan step, identified by its label.
 */
export type PlanStep = {
  readonly label: string;
};

/**
 One record of the inspection binary's event stream, with the fields read here.
 */
export type ServerEvent = {
  readonly step?: number;
  readonly ms: number;
  readonly result?: {
    readonly ready?: boolean;
    readonly within?: boolean;
    readonly folders?: unknown;
  };
};

/**
 The event a labelled plan step recorded.
 
 
 @returns the event for the step's position, or undefined when no step has that label or no event names it
 
 @param events - the events, the plan steps, and the step's label
 
 @param steps - The steps field of the options.
 
 @param label - The label field of the options.
 
 @internal
 */
export function stepEvent({
  events,
  steps,
  label
}: {
  readonly events: readonly ServerEvent[];
  readonly steps: readonly PlanStep[];
  readonly label: string
}): ServerEvent | undefined {
  /**
   The position value.
   */
  const position = steps.findIndex(function findIndexStep(step) {
     return step.label === label; 
  });
  return position === (-1) ? undefined : events.find(function findEvent(event) {
     return event.step === position; 
  });
}

/**
 What a labelled plan step returned.
 
 
 @returns the result of the step's event, or undefined when the step or its event is absent
 
 @param events - the events, the plan steps, and the step's label
 
 @param steps - The steps field of the options.
 
 @param label - The label field of the options.
 
 @internal
 */
export function stepOutcome({
  events,
  steps,
  label
}: {
  readonly events: readonly ServerEvent[];
  readonly steps: readonly PlanStep[];
  readonly label: string
}): ServerEvent['result'] {
  return stepEvent({
    events,
    steps,
    label
  })
    ?.result;
}

/**
 Whether the server started, read from the step labelled `ready`.
 
 
 @returns true only when the `ready` step's event carries `ready: true`
 
 @param events - the events and the plan steps
 
 @param steps - The steps field of the options.
 
 @internal
 */
export function readyFromEvents({
  events,
  steps
}: {
  readonly events: readonly ServerEvent[];
  readonly steps: readonly PlanStep[]
}): boolean {
  return stepEvent({
    events,
    steps,
    label: 'ready'
  })
    ?.result
    ?.ready
    === true;
}
