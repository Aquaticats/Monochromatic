/**
 Reads the answers `namespace-plan-limit.ts` gets from Namespace and from `gh`. An answer that does not hold what is asked
 for is an error and never counts as nothing used, because the machines would then run on.

 @module
 */

import type { NamespaceUse, } from './namespace-plan-limit-rules.ts';

/**
 Minutes in an hour: Namespace answers the use of cache volumes by the minute and charges it by the hour.
 */
const MINUTES_IN_AN_HOUR = 60;

/**
 A field of a parsed answer.

 @param value - the answer or a part of it

 @param name - the field

 @returns what it holds, undefined when there is no such field

 @example
 ```ts
 fieldOf({ value: { a: 1 }, name: 'a' }); // 1
 ```
 */
function fieldOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): unknown {
  return ((typeof value) === 'object') && (value !== null)
    ? (new Map<string, unknown>(Object.entries(value,),)).get(name,)
    : undefined;
}

/**
 A count of an answer. The service writes a count as text and leaves out one that is zero.

 @param value - the part of the answer that holds the count

 @param name - the count's field

 @returns the count

 @throws Error when the part is missing or the count is no number

 @example
 ```ts
 countOf({ value: { unit: '149004' }, name: 'unit' }); // 149004
 ```
 */
function countOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): number {
  if (((typeof value) !== 'object') || (value === null)) {
    throw new Error(`Namespace's answer has no part that holds ${name}`,);
  }
  /**
   What the field holds.
   */
  const written = fieldOf({
    value,
    name,
  },);
  if (written === undefined) return 0;
  /**
   The count as a number.
   */
  const count = Number(written,);
  if ((!Number.isFinite(count,)) || (count < 0)) {
    throw new Error(`Namespace's answer holds no count in ${name}: ${JSON.stringify(written,)}`,);
  }
  return count;
}

/**
 What some days used, from the two answers about them.

 @param compute - the answer of `GetUsage`

 @param volumes - the answer of `GetVolumeUsage`

 @returns the use

 @throws Error when an answer has no total

 @example
 ```ts
 usedInPart({ compute: { total: { instanceMinutes: { unit: '10' } } }, volumes: { total: {} } });
 ```
 */
export function usedInPart({
  compute,
  volumes,
}: {
  readonly compute: unknown;
  readonly volumes: unknown;
},): NamespaceUse {
  return {
    unitMinutes: countOf({
      value: fieldOf({
        value: fieldOf({
          value: compute,
          name: 'total',
        },),
        name: 'instanceMinutes',
      },),
      name: 'unit',
    },),
    cacheGigabyteHours: countOf({
      value: fieldOf({
        value: volumes,
        name: 'total',
      },),
      name: 'cacheSnapshotGbMinutes',
    },) / MINUTES_IN_AN_HOUR,
  };
}

/**
 The value of one repository variable.

 @param variables - what `gh variable list --json name,value` answered

 @param name - the variable

 @returns its value, empty when the repository has no such variable

 @throws Error when the answer is no list

 @example
 ```ts
 valueOfVariable({ variables: [{ name: 'A', value: 'true' }], name: 'A' }); // 'true'
 ```
 */
export function valueOfVariable({
  variables,
  name,
}: {
  readonly variables: unknown;
  readonly name: string;
},): string {
  if (!Array.isArray(variables,)) throw new Error('gh answered no list of variables',);
  /**
   The variable's entry.
   */
  const entry: unknown = variables.find(function isIt(one: unknown,): boolean {
    return fieldOf({
      value: one,
      name: 'name',
    },) === name;
  },);
  /**
   What the entry holds.
   */
  const value = fieldOf({
    value: entry,
    name: 'value',
  },);
  return (typeof value) === 'string' ? value : '';
}
