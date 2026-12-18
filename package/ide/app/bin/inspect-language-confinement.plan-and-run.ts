// plan and run for inspect-language-confinement.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import { join } from 'node:path';
import { writeFile } from 'node:fs/promises';
import { spawnProcess } from './async-child-process.ts';
import {
  results,
  inspect,
  VALUE_64,
  BYTES_PER_KIBIBYTE
} from './inspect-language-confinement.fixtures.ts';
import { environment } from './inspect-language-confinement.environment.ts';

/**
 Assert a parsed event is ConfinementEvent.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
function assertConfinementEvent(value: unknown): value is ConfinementEvent {
  return isJsonObject(value);
}
/**
 One step of a plan for ide-language-inspect, and the plan itself.
 */
type PlanStep = {
  readonly label: string;
  readonly do: string;
  readonly [field: string]: unknown
};
/**
 The Plan type.
 */
export type Plan = {
  readonly project: string;
  readonly unconfined?: boolean;
  readonly extra_languages: string;
  readonly steps: readonly PlanStep[]
};
/**
 The records of the inspection binary's event stream, one JSON object per line; only the fields read here are named.
 */
type ConfinementEvent = {
  readonly step?: unknown;
  readonly result?: {
    readonly matched?: boolean;
    readonly ready?: boolean
  };
  readonly reply?: { readonly outcome: { readonly text?: string } };
  readonly status?: unknown;
};
/**
 The Outcome type.
 */
export type Outcome = {
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
  readonly events: readonly ConfinementEvent[];
  readonly result: (label: string) => {
    readonly matched?: boolean;
    readonly ready?: boolean
  };
  readonly hover: (label: string) => string;
  readonly statuses: string;
};
/**
 The run function.

 @returns The run result.

 @internal
 */
export async function run({
  name,
  plan,
  options = {}
}: {
  readonly name: string;
  readonly plan: Plan;
  readonly options?: {
    readonly wrap?: readonly string[];
    readonly env?: Record<string, string>
  }
}): Promise< Outcome > {
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${name  }.plan.json`
  );
  (await writeFile(
    planPath,
    JSON.stringify(
      plan,
      null,
      2
    )
  ));
  /**
   The command value.
   */
  const command = options.wrap ? (options.wrap[0] ?? inspect) : inspect;
  /**
   The args value.
   */
  const args = options.wrap ? [
    ...options.wrap
      .slice(1),
    inspect,
    planPath
  ] : [planPath];
  /**
   The result value.
   */
  const result = (await spawnProcess({
    program: command,
    args,
    options: {
      encoding: 'utf8',
      env: {
        ...environment,
        ...options.env
      },
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  (await writeFile(
    join(
      results,
      `${name  }.events.jsonl`
    ),
    result.stdout ?? ''
  ));
  (await writeFile(
    join(
      results,
      `${name  }.stderr.txt`
    ),
    result.stderr ?? ''
  ));
  if (result.error) throw result.error;
  /**
   The events value.
   */
  const events = (result.stdout ?? '').split('\n')
    .filter(Boolean)
    .map(function mapLine(line): ConfinementEvent { return parseJsonAs({
      text: line,
      guard: assertConfinementEvent
    }); });
  /**
   The steps value.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The index of value.
   
   @param label - The label argument.
   
   @returns The indexOf result.
   */
  function indexOf(label: string): number {
    return plan.steps
      .findIndex(function findIndexStep(step) { return step.label === label; });
  }
/**
   Position in the event stream of a step record, or -1 when the plan has no such step or the run recorded none.
 
 @param event - The event argument.
 
 @returns The positionOf result.
   */
  function positionOf(event?: ConfinementEvent): number {
    return (event === undefined ? -1 : events.indexOf(event)); 
  }
  /**
   The replies value.
   
   @param label - The label argument.
   
   @returns The replies result.
   */
  function replies(label: string): NonNullable<ConfinementEvent['reply']>[] {
    /**
     The index value.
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
  return {
    status: result.status,
    events,
    result: function resultLabel(label: string): {
      readonly matched?: boolean;
      readonly ready?: boolean
    } { return steps[indexOf(label)]
      ?.result
      ?? {}; },
    hover: function hoverLabel(label: string): string { return replies(label)
      .map(function mapReply(reply) { return reply.outcome
        .text
        ?? ''; })
      .join('\n'); },
    statuses: JSON.stringify(events.filter(function filterEvent(event) { return Boolean(event.status); })),
  };
}
