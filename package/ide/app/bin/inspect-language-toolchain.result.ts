// Reads one labelled lookup step result from an inspection case record.
import type { LookupEvent } from './inspect-language-toolchain.snapshots-and-results.ts';
import type { cases } from './inspect-language-toolchain.plans-and-cases.ts';

/**
 The result function.

 @param label - The label argument.

 @param steps - The step events.

 @param item - The current inspection case.

 @returns The result result.

 @internal
 */
export function result({
  label,
  steps,
  item
}: {
  readonly label: string;
  readonly steps: readonly LookupEvent[];
  readonly item: (typeof cases)[number]
}): {
  readonly ready?: boolean;
  readonly matched?: boolean
} {
  return steps[item.plan
    .steps
    .findIndex(function findIndexStep(step) { return step.label === label; })]
    ?.result
    ?? {};
}
