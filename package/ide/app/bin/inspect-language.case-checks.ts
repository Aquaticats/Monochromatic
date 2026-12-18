// case checks for inspect-language.
import type { ProcessResult } from './async-child-process.ts';
import type { EventQueries } from './inspect-language.event-queries.ts';
import type { LanguageCase } from './inspect-language.plans-and-cases.ts';
import type { LanguageEvent } from './inspect-language.snapshots-and-events.ts';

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
        === true) && ((lastOf({
          label: 'hints',
          key: 'hints'
        })
          ?.items
          .length
          ?? 0) > 0)
    ],
    [
      'diagnostics name the type error',
      (result('diagnostics')
        .within
        === true)
        && JSON.stringify(lastOf({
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
        === true) && (lastOf({
          label: 'hints-reloaded',
          key: 'hints'
        })
          ?.revision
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
        && JSON.stringify(lastOf({
          label: 'diagnostics-restored',
          key: 'diagnostics'
        }))
          .includes(item.diagnostic)
    ]
  ];
}
