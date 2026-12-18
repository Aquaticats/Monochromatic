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
 Sentinel returned when no planned step or event matches the label.
 A unique symbol; callers narrow with `=== NO_STEP_EVENT`.
 */
export const NO_STEP_EVENT: unique symbol = Symbol('ide-app.server-watch.no-step-event');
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
}): ServerEvent | typeof NO_STEP_EVENT {
  /**
   The position value.
   */
  const position = steps.findIndex(function findIndexStep(step) {
    return step.label === label; 
  });
  if (position === (-1)) return NO_STEP_EVENT;
  return events.find(function findEvent(event) {
    return event.step === position;
  }) ?? NO_STEP_EVENT;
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
  /**
   The step event.
   */
  const event = stepEvent({
    events,
    steps,
    label
  });
  return event === NO_STEP_EVENT ? undefined : event.result;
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
  /**
   The ready event.
   */
  const event = stepEvent({
    events,
    steps,
    label: 'ready'
  });
  return (event !== NO_STEP_EVENT) && (event.result
    ?.ready
    === true);
}
