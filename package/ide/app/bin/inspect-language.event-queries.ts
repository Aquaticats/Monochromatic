// Event queries for inspect-language.
import type { LanguagePlan } from './inspect-language.plans-and-cases.ts';
import type {
  LanguageEvent,
  LanguageReply,
  LanguageTarget,
  StepResult
} from './inspect-language.snapshots-and-events.ts';

/**
 Sentinel returned when the event stream holds no value for the requested key.
 A unique symbol; callers narrow with `=== NO_EVENT`.
 */
export const NO_EVENT: unique symbol = Symbol('event stream holds no value for the key');
/**
 The queries over the recorded event stream for one case.
 */
export type EventQueries = {
  readonly result: (label: string) => StepResult;
  readonly lastOf: <Key extends 'hints' | 'diagnostics'>({
    label,
    key
  }: {
    readonly label: string;
    readonly key: Key
  }) => LanguageEvent[Key] | typeof NO_EVENT;
  readonly targets: (label: string) => LanguageTarget[];
  readonly hoverText: (label: string) => string;
};

/**
 Build the queries over one case's event stream.
 
 @param plan - The case plan.
 
 @param events - The recorded event stream.
 
 @param steps - The planned steps.
 
 @returns The query helpers.

 @internal
 */
export function eventQueries({
  plan,
  events,
  steps
}: {
  readonly plan: LanguagePlan;
  readonly events: readonly LanguageEvent[];
  readonly steps: readonly LanguageEvent[];
}): EventQueries {
  /**
   The indexOf function.
  
   @param label - The label argument.
  
   @returns The indexOf result.
   */
  function indexOf(label: string): number {
    return plan.steps
      .findIndex(function findIndexStep(step) { return step.label === label; });
  }
  /**
   The result function.
  
   @param label - The label argument.
  
   @returns The result result.
   */
  function result(label: string): StepResult {
    return steps[indexOf(label)]
      ?.result
      ?? {};
  }
/**
   Position in the event stream of a step record, or -1 when the plan has no such step or the run recorded none.
 
@param event - The event argument.
 
 @returns The positionOf result.
 */
  function positionOf(event?: LanguageEvent): number {
    return event === undefined ? -1 : events.indexOf(event); 
  }
  /**
   The repliesOf function.
  
   @param label - The label argument.
  
   @returns The repliesOf result.
   */
  function repliesOf(label: string): LanguageReply[] {
/**
     Replies recorded between the previous step record and this one belong to this step.
     */
    const index = indexOf(label);
    /**
     The end value.
     */
    const end = positionOf(steps[index]);
    /**
     The start value.
     */
    const start = index === 0 ? 0 : positionOf(steps[index - 1]);
    return events.slice(
      start,
      end
    )
      .flatMap(function flatMapEvent(event) { return (event.reply ? [event.reply] : []); });
  }
  /**
   The lastOf function.
  
   @returns The lastOf result.
   */
  function lastOf<Key extends 'hints' | 'diagnostics'>({
    label,
    key
  }: {
    readonly label: string;
    readonly key: Key
  }): LanguageEvent[Key] | typeof NO_EVENT {
    /**
     The end value.
     */
    const end = positionOf(steps[indexOf(label)]);
    /**
     The last value value.
     */
    const value = events.slice(
      0,
      end
    )
      .filter(function filterEvent(event) { return event[key] !== undefined; })
      .at(-1)?.[key];
    return value ?? NO_EVENT;
  }
  /**
   The targets function.
  
   @param label - The label argument.
  
   @returns The targets result.
   */
  function targets(label: string): LanguageTarget[] {
    return repliesOf(label)
      .flatMap(function flatMapReply(reply) { return reply.outcome
        .targets
        ?? []; });
  }
  /**
   The hoverText function.
  
   @param label - The label argument.
  
   @returns The hoverText result.
   */
  function hoverText(label: string): string {
    return repliesOf(label)
      .map(function mapReply(reply) { return reply.outcome
        .text
        ?? ''; })
      .join('\n');
  }
  return {
    result,
    lastOf,
    targets,
    hoverText
  };
}
