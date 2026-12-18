// case checks for inspect-language.
import type { ProcessResult } from './async-child-process.ts';
import {
  NO_EVENT,
  type EventQueries
} from './inspect-language.event-queries.ts';
import type { LanguageCase } from './inspect-language.plans-and-cases.ts';
import type { LanguageEvent } from './inspect-language.snapshots-and-events.ts';

/**
 Whether the last hints record holds any item.
 
 @param hints - the last hints record or NO_EVENT
 
 @returns true when the record holds at least one hint
 */
function hintsPresent(hints: LanguageEvent['hints'] | typeof NO_EVENT): boolean {
  return (hints !== NO_EVENT) && (hints !== undefined)
    && (hints.items
      .length
      > 0);
}

/**
 The diagnostics text of the last diagnostics record.
 
 @param diagnostics - the last diagnostics record or NO_EVENT
 
 @returns the JSON text, or an empty text when no record exists
 */
function diagnosticsText(diagnostics: LanguageEvent['diagnostics'] | typeof NO_EVENT): string {
  return (diagnostics === NO_EVENT) || (diagnostics === undefined) ? '' : JSON.stringify(diagnostics);
}

/**
 The revision of the last hints record.
 
 @param hints - the last hints record or NO_EVENT
 
 @returns the revision, or 0 when no record exists
 */
function hintsRevision(hints: LanguageEvent['hints'] | typeof NO_EVENT): number {
  return (hints === NO_EVENT) || (hints === undefined) ? 0 : hints.revision;
}

/**
 Build the per-case checks for one recorded language session.

 @param input - The case, run result, recorded steps and event queries.

 @returns The check name and pass-value pairs.

 @internal
 */
export function caseChecks(input: {
  readonly item: LanguageCase;
  readonly run: ProcessResult<string>;
  readonly steps: readonly LanguageEvent[];
  readonly queries: EventQueries
}): (
  readonly [
    string,
    boolean
  ]
)[] {
  /**
   The case checks input.
   */
  const {
    item,
    run,
    steps,
    queries: {
      result,
      lastOf,
      targets,
      hoverText
    }
  } = input;
  return [
    [
      'process exited cleanly',
      run.status === 0
    ],
    [
      'every step was recorded',
      steps.length
        === item.plan
          .steps
          .length
    ],
    [
      'a server became ready',
      result('ready')
        .ready
        === true
    ],
    [
      'hover names the called function',
      (result('hover')
        .matched
        === true)
        && hoverText('hover')
          .includes(item.hover)
    ],
    [
      'definition opens the other project file',
      targets('definition')
        .some(function someTarget(target) { return (target.path
          ?.endsWith(item.definition)
          === true)
          && (target.outsideProject === false)
          && Array.isArray(target.range); })
    ],
    [
      'references include both files',
      targets('references')
        .some(function someTarget(target) { return target.sameDocument === true; })
        && targets('references')
          .some(function someTarget(target) { return target.path
            ?.endsWith(item.definition)
            === true; })
    ],
    [
      `dependency definition is ${  item.externalOutside ? 'flagged outside project' : 'inside the project'}`,
      targets('external')
        .some(function someTarget(target) { return (target.path
          ?.endsWith(item.external)
          === true)
          && (target.outsideProject === item.externalOutside); })
    ],
    [
      'hover on a blank line is an empty result',
      result('blank')
        .matched
        === true
    ],
    [
      'inlay hints arrived',
      (result('hints')
        .enough
        === true) && hintsPresent(lastOf({
          label: 'hints',
          key: 'hints'
        }))
    ],
    [
      'diagnostics name the type error',
      (result('diagnostics')
        .within
        === true)
        && diagnosticsText(lastOf({
          label: 'diagnostics',
          key: 'diagnostics'
        }))
          .includes(item.diagnostic)
    ],
    [
      'hover after the reload names the same function',
      (result('hover-reloaded')
        .matched
        === true)
        && hoverText('hover-reloaded')
          .includes(item.hover)
    ],
    [
      'definition after the reload still resolves',
      targets('definition-reloaded')
        .some(function someTarget(target) { return target.path
          ?.endsWith(item.definition)
          === true; })
    ],
    [
      'inlay hints after the reload describe the new revision',
      (result('hints-reloaded')
        .enough
        === true) && (hintsRevision(lastOf({
          label: 'hints-reloaded',
          key: 'hints'
        }))
          === 1)
    ],
    [
      'diagnostics stay empty after the fix',
      result('diagnostics-fixed')
        .within
        === true
    ],
    [
      'the overtaken reply was not delivered',
      result('stale')
        .delivered
        === false
    ],
    [
      'hover works after the stale case',
      (result('hover-restored')
        .matched
        === true)
        && hoverText('hover-restored')
          .includes(item.hover)
    ],
    [
      'diagnostics return with the restored error',
      (result('diagnostics-restored')
        .within
        === true)
        && diagnosticsText(lastOf({
          label: 'diagnostics-restored',
          key: 'diagnostics'
        }))
          .includes(item.diagnostic)
    ]
  ];
}
