/**
 Parsing the gcloud compute write argument vectors mvm builds: flag names and
 values this HTTPS path translates, labels and metadata.

 Only the flags mvm's own argument builders emit are translated. Any other flag
 makes the write fall back to `gcloud` with one line naming why.

 @packageDocumentation
 */


const VALUE_FLAGS: ReadonlySet<string> = new Set([
  'boot-disk-size',
  'boot-disk-type',
  'delete-disks',
  'disk',
  'format',
  'image',
  'image-family',
  'image-project',
  'instance-termination-action',
  'labels',
  'machine-type',
  'maintenance-policy',
  'max-run-duration',
  'metadata',
  'network',
  'provisioning-model',
  'project',
  'size',
  'source-snapshot',
  'subnet',
  'tags',
  'type',
  'update-labels',
  'zone',
],);

/**
 Flags carrying no value this module reads.
 */
const BOOLEAN_FLAGS: ReadonlySet<string> = new Set([
  'force',
  'no-address',
  'no-scopes',
  'no-service-account',
  'quiet',
],);

/**
 Seconds in one unit of a gcloud duration word.
 */
const DURATION_UNITS: Readonly<Record<string, number>> = {
  '': 1,
  d: 86_400,
  h: 3_600,
  m: 60,
  s: 1,
};

/**
 Separator gcloud's `--disk` word uses between key and value.
 */
export const KEY_VALUE_SEPARATOR = '=';

/**
 Separator gcloud's list flags use between entries.
 */
export const LIST_SEPARATOR = ',';

//endregion Constants

/**
 Parsed flags of one gcloud argument vector, or the first flag this module
 does not understand.
 */
export type ParsedFlags =
  | {
    readonly kind: 'parsed';
    readonly values: ReadonlyMap<string, string>;
    readonly booleans: ReadonlySet<string>;
    readonly name: string
  }
    | {
      readonly kind: 'fallback';
      readonly reason: string
    };

//endregion Plans

//region Arguments

/**
 Whether every character of the text is a decimal digit and the text is not empty.

 @param text - text to inspect

 @returns whether the text is one whole number

 @example
 ```ts
 allDigits('24'); // true
 allDigits('2h'); // false
 ```
 */
export function allDigits(text: string,): boolean {
  if (text === '')
    return false;
  return text.split('',)
    .every(function isDigit(c,) {
      return (c >= '0') && (c <= '9');
    },);
}

/**
 Splits one argument vector after the verb into its resource name and flags.

 @param args - gcloud words after the executable

 @returns parsed flags, or why they stay with gcloud

 @example
 ```ts
 parseFlags(['compute', 'disks', 'delete', 'mvm-a', '--zone=z', '--quiet']);
 ```
 */
export function parseFlags(args: readonly string[],): ParsedFlags {
  /**
   Position of the resource name in a compute write's words.
   */
  const nameIndex = 3;
  /**
   Name of the resource the verb acts on.
   */
  const name = args[nameIndex] ?? '';
  if ((name === '') || name.startsWith('--',)) {
    return {
      kind: 'fallback',
      reason: 'the write names no resource this HTTPS path can send',
    };
  }
  /**
   Flag values read so far.
   */
  const values = new Map<string, string>();
  /**
   Boolean flags read so far.
   */
  const booleans = new Set<string>();
  /**
   Position of the first flag after the resource name.
   */
  const firstFlagIndex = nameIndex + 1;
  for (const [offset, word,] of args.slice(firstFlagIndex,)
    .entries()) {
    /**
     Position of this word in the argument vector.
     */
    const index = firstFlagIndex + offset;
    /**
     Word at the cursor.
     */
    const valueAt = word;
    if (!valueAt.startsWith('--',)) {
      return {
        kind: 'fallback',
        reason: `the write carries the word ${valueAt}, which this HTTPS path does not translate`,
      };
    }
    /**
     Flag name without dashes.
     */
    const flag = valueAt.slice(2,);
    /**
     Position of the inline value separator.
     */
    const equals = flag.indexOf(KEY_VALUE_SEPARATOR,);
    if (equals !== (-1)) {
      /**
       Flag name before the separator.
       */
      const flagName = flag.slice(
        0,
        equals,
      );
      if (!VALUE_FLAGS.has(flagName,)) {
        return {
          kind: 'fallback',
          reason: `the write carries the flag --${flagName}, which this HTTPS path does not translate`,
        };
      }
      values.set(
        flagName,
        flag.slice(equals + 1,),
      );
      continue;
    }
    if (BOOLEAN_FLAGS.has(flag,)) {
      booleans.add(flag,);
      continue;
    }
    if (VALUE_FLAGS.has(flag,) && ((index + 1) < args.length)) {
      values.set(
        flag,
        args[index + 1] ?? '',
      );
      continue;
    }
    return {
      kind: 'fallback',
      reason: `the write carries the flag --${flag}, which this HTTPS path does not translate`,
    };
  }
  return {
    booleans,
    kind: 'parsed',
    name,
    values,
  };
}

/**
 Reads a comma-separated `key=value` label list into a record.

 @param list - comma-separated labels

 @returns label map

 @example
 ```ts
 parseLabels('mvm=true,mvm-round=qd-');
 ```
 */
export function parseLabels(list: string,): Record<string, string> {
  /**
   Labels read so far.
   */
  const labels: Record<string, string> = {};
  for (const entry of list.split(LIST_SEPARATOR,)) {
    if (entry === '')
      continue;
    /**
     Position of the value separator.
     */
    const equals = entry.indexOf(KEY_VALUE_SEPARATOR,);
    if (equals <= 0)
      continue;
    /**
     Key of this label.
     */
    const key = entry.slice(
      0,
      equals,
    );
    labels[key] = entry.slice(equals + 1,);
  }
  return labels;
}

/**
 Converts a gcloud duration word (`24h`, `10m`, `600s`) to the seconds text
 Compute Engine's Duration object carries in its `seconds` field.

 @param word - gcloud duration

 @returns API duration string, or empty text when it cannot be read

 @example
 ```ts
 durationSeconds('24h'); // '86400'
 ```
 */
export function durationSeconds(word: string,): string {
  /**
   Position of the unit letter, or the word's length for seconds.
   */
  const unitAt = word.length - 1;
  /**
   Last character, the unit.
   */
  const last = word.charAt(unitAt,);
  /**
   Unit multiplier for that letter.
   */
  const multiplier = DURATION_UNITS[last];
  /**
   Digits before the unit.
   */
  const digits = (last === '')
    ? ''
    : (multiplier === undefined ? word : word.slice(
      0,
      unitAt,
    ));
  if (!allDigits(digits,))
    return '';
  /**
   Seconds the duration names.
   */
  const seconds = (last === '') ? 0 : Number(digits,) * (multiplier ?? 0);
  if (!Number.isFinite(seconds,))
    return '';
  return String(seconds,);
}

/**
 Converts a gcloud size word (`50GB`) to its gibibyte number.

 @param word - gcloud size

 @returns size in gibibytes, or empty text when it cannot be read

 @example
 ```ts
 sizeGbOf('50GB'); // '50'
 ```
 */
export function sizeGbOf(word: string,): string {
  if (!word.endsWith('GB',))
    return '';
  /**
   Digits before the unit.
   */
  const digits = word.slice(
    0,
    -2,
  );
  return allDigits(digits) ? digits : '';
}

//endregion Arguments
