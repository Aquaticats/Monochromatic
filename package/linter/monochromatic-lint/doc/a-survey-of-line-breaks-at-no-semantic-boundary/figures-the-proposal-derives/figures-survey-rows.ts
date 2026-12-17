// figures-survey-rows.ts
// Row patterns, kind tables and map lookups shared by the survey readers and printing of
// `figures-for-each-kinds-answer.ts`.

/**
 The six classes of break at no semantic boundary the survey counts.
 */
export const KINDS: readonly string[] = [
  'block-marker',
  'conjunction',
  'dash',
  'inline-span',
  'ordinary',
  'parenthesis',
];

/**
 The two answers to the kinds question this proposal prints figures for, each with the kinds it permits.
 */
export const ANSWERS: ReadonlyMap<string, ReadonlySet<string>> = new Map([
  [
    'permit none of the six kinds',
    new Set<string>(),
  ],
  [
    'permit the conjunction and parenthesis kinds',
    new Set([
      'conjunction',
      'parenthesis',
    ],),
  ],
],);

/**
 Base of the decimal numbers parsed from survey rows.
 */
export const DECIMAL_RADIX = 10;

/**
 Escapes every character a regular expression reads as syntax, as Python's `re.escape` does for these names.

 @param text - name to escape

 @returns the escaped text

 @internal
 */
export function escapePattern(text: string,): string {
  /**
   Characters that need a backslash in a regular expression.
   */
  const syntax: string = String.raw`\.^$*+?()[]{}|/`;
  /**
   Escaped characters, one at a time.
   */
  const escaped: string[] = [];
  for (const character of text) {
    escaped.push(syntax.includes(character,) ? `\\${character}` : character,);
  }
  return escaped.join('',);
}

/**
 Compiles one survey-row pattern over the whole survey output.

 @param source - pattern text

 @returns compiled multiline pattern

 @internal
 */
export function surveyPattern(source: string,): RegExp {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed survey-output row grammar from the proposal's original script; one anchored linear match per row
  return new RegExp(
    source,
    'mu',
  );
}

/**
 Compiles one survey-row pattern matching every occurrence in the survey output.

 @param source - pattern text

 @returns compiled global multiline pattern

 @internal
 */
export function surveyPatternAll(source: string,): RegExp {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed survey-output row grammar from the proposal's original script; one linear scan per section
  return new RegExp(
    source,
    'gmu',
  );
}

/**
 A count stored under one kind, refusing an absent kind.

 @param rows - counts by kind

 @param kind - kind looked up

 @returns the kind's count

 @internal
 */
export function rowOf({
  rows,
  kind,
}: {
  readonly rows: ReadonlyMap<string, number>;
  readonly kind: string;
},): number {
  /**
   Count stored under the kind.
   */
  const value = rows.get(kind,);
  if (value === undefined) {
    throw new Error(`row not found for kind: ${kind}`,);
  }
  return value;
}

/**
 A required map value, refusing an absent key.

 @param rows - map keyed by name

 @param key - key looked up

 @returns the stored value

 @internal
 */
export function requiredOf<T>({
  rows,
  key,
}: {
  readonly rows: ReadonlyMap<string, T>;
  readonly key: string;
},): T {
  /**
   Value stored under the key.
   */
  const value = rows.get(key,);
  if (value === undefined) {
    throw new Error(`row not found for: ${key}`,);
  }
  return value;
}

/**
 The sum of one row set over every kind.

 @param rows - counts by kind

 @returns sum over the six kinds

 @internal
 */
export function rowSum(rows: ReadonlyMap<string, number>,): number {
  return KINDS.reduce(
    function addKind(
      total: number,
      kind: string,
    ): number {
      return total + rowOf({
        rows,
        kind,
      },);
    },
    0,
  );
}

/**
 The sum of the rows of the permitted kinds.

 @param rows - counts by kind

 @param permitted - kinds left in place

 @returns sum over the permitted kinds

 @internal
 */
export function permittedSum({
  rows,
  permitted,
}: {
  readonly rows: ReadonlyMap<string, number>;
  readonly permitted: ReadonlySet<string>;
},): number {
  return KINDS.reduce(
    function addPermitted(
      total: number,
      kind: string,
    ): number {
      return permitted.has(kind,) ? total + rowOf({
        rows,
        kind,
      },) : total;
    },
    0,
  );
}

/**
 Reads each family row's counts by predicate unit.

 @param output - survey output text

 @returns counts by family, then by unit

 @internal
 */
export function readFamilies(output: string,): Map<string, Map<string, number>> {
  /**
   Counts keyed by family name.
   */
  const families: Map<string, Map<string, number>> = new Map<string, Map<string, number>>();
  /**
   Row pattern for one family row.
   */
  const familyPattern: string =
    String.raw`^(doc \(top level\)|doc[^ ]*|package \(Markdown\)|package \(Rust doc comments\)|the rest)`
      + String.raw` A=(\d+) B=(\d+) D=(\d+) D2=(\d+) F1=(\d+) F2=(\d+)$`;
  for (const line of output.matchAll(surveyPatternAll(familyPattern,))) {
    /**
     Family name and unit counts of the row.
     */
    const [, family, a, b, d, d2, f1, f2,] = line;
    if (family === undefined) {
      throw new Error(`family row captured no name: ${line[0]}`,);
    }
    families.set(
      family,
      new Map<string, number>([
        [
          'A',
          Number.parseInt(
            a ?? '',
            DECIMAL_RADIX,
          ),
        ],
        [
          'B',
          Number.parseInt(
            b ?? '',
            DECIMAL_RADIX,
          ),
        ],
        [
          'D',
          Number.parseInt(
            d ?? '',
            DECIMAL_RADIX,
          ),
        ],
        [
          'D2',
          Number.parseInt(
            d2 ?? '',
            DECIMAL_RADIX,
          ),
        ],
        [
          'F1',
          Number.parseInt(
            f1 ?? '',
            DECIMAL_RADIX,
          ),
        ],
        [
          'F2',
          Number.parseInt(
            f2 ?? '',
            DECIMAL_RADIX,
          ),
        ],
      ],),
    );
  }
  return families;
}
