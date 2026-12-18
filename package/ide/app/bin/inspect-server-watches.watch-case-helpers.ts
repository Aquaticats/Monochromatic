// Helpers that label and read server-watch step records for inspect-server-watches.
import { isJsonObject } from './json-boundary.ts';
import {
  stepOutcome,
  type ServerEvent
} from './server-watch-steps.ts';
import type { PlanStepWithAction } from './inspect-server-watches.cases-and-watched-inodes.ts';

/**
 What one labelled step returned.

 @param label - The step label.

 @param events - The event stream.

 @param steps - The recorded steps.

 @returns The step result.

 @internal
 */
export function outcome({
  label,
  events,
  steps
}: {
  readonly label: string;
  readonly events: readonly ServerEvent[];
  readonly steps: readonly PlanStepWithAction[]
}): ServerEvent['result'] {
  return stepOutcome({
    events,
    steps,
    label
  });
}

/**
 Assert a parsed event is ServerEvent.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
export function assertServerEvent(value: unknown): value is ServerEvent {
  return isJsonObject(value);
}
