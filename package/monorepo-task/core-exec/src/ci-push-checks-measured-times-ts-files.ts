/**
 Reading and rewriting the TypeScript data files that hold measured times.

 Every value stays a whole number of milliseconds. Existing entries keep their place and their formatting, and a new
 key is appended in path order, so a renewal rewrites only the lines whose number moved.
 */

/**
 How many digits one grouped part of a TypeScript number holds.
 */
const DIGITS_PER_GROUP = 3;

/**
 The indentation and opening quote before an object entry's key in a TypeScript data file.
 */
const ENTRY_START = '  \'';

/**
 The separator between an object entry's key and its number in a TypeScript data file.
 */
const ENTRY_KEY_END = '\': ';

/**
 A number as the TypeScript data files write it, with an underscore every three digits.

 @param value - the whole number

 @returns its text

 @example
 ```ts
 formatTsNumber(1_939_296); // '1_939_296'
 ```
 */
export function formatTsNumber(value: number,): string {
  /**
   The digits of the whole number.
   */
  const digits = String(value,);
  /**
   The pieces collected from the right, each at most three digits.
   */
  const groups: string[] = [];
  for (let end = digits.length; end > 0; end -= DIGITS_PER_GROUP) {
    groups.push(digits.slice(
      Math.max(
        0,
        end - DIGITS_PER_GROUP,
      ),
      end,
    ),);
  }
  return groups.reverse()
    .join('_',);
}

/**
 One number parsed from a TypeScript data line after its key and separator.

 @param text - the number's text, possibly with underscores

 @returns the whole number

 @throws Error when the text is no whole number

 @example
 ```ts
 parseTsNumber('1_939_296'); // 1939296
 ```
 */
export function parseTsNumber(text: string,): number {
  /**
   The number with its grouping underscores removed.
   */
  const value = Number(text.trim()
    .replaceAll('_', ''),);
  if (!Number.isSafeInteger(value) || (value < 0)) throw new Error(`measured time is not a whole number: ${text}`,);
  return value;
}

/**
 Where one numeric object literal in a TypeScript data file stands: the line of its opening and the line of its closing.

 @param lines - the file's lines

 @param tableName - the exported constant's name

 @returns both line indexes

 @throws Error when the file holds no such object

 @example
 ```ts
 tableLinesOf({ lines: ['export const A: X = {', '};',], tableName: 'A' }); // { start: 0, end: 1 }
 ```
 */
function tableLinesOf({
  lines,
  tableName,
}: {
  readonly lines: readonly string[];
  readonly tableName: string;
},): {
  readonly start: number;
  readonly end: number;
} {
  /**
   Where the table begins.
   */
  const start = lines.findIndex(function isTableStart(line: string,): boolean {
    return line.startsWith(`export const ${tableName}`,) && line.endsWith('= {',);
  },);
  if (start === (-1)) throw new Error(`no object named ${tableName} in the measured-time data file`,);
  /**
   Where the table ends.
   */
  let end = start + 1;
  while ((end < lines.length) && ((lines[end] ?? '').trim() !== '};')) end += 1;
  if (end >= lines.length) throw new Error(`the object named ${tableName} in the measured-time data file never ends`,);
  return {
    start,
    end,
  };
}

/**
 The key one TypeScript object entry line names, or nothing for another line.

 @param line - one line inside the object

 @returns the key

 @example
 ```ts
 objectEntryKeyOf("  'package/a/core': 1_000,"); // 'package/a/core'
 ```
 */
function objectEntryKeyOf(line: string,): string | undefined {
  if (!line.startsWith(ENTRY_START,)) return undefined;
  /**
   Where the key ends before its separator.
   */
  const keyEnd = line.indexOf(ENTRY_KEY_END, ENTRY_START.length,);
  if (keyEnd === (-1)) return undefined;
  return line.slice(
    ENTRY_START.length,
    keyEnd,
  );
}

/**
 The values of one numeric object literal in a TypeScript data file, by key.

 @param text - the file's text

 @param tableName - the exported constant's name

 @returns the values by key

 @throws Error when the file holds no such object or a line is not a whole number

 @example
 ```ts
 tsRecordValuesOf({ text: "export const A: Readonly<Record<string, number>> = {\n  'a': 1,\n};\n", tableName: 'A' });
 ```
 */
export function tsRecordValuesOf({
  text,
  tableName,
}: {
  readonly text: string;
  readonly tableName: string;
},): ReadonlyMap<string, number> {
  /**
   The file's lines.
   */
  const lines = text.split('\n',);
  /**
   Where the table begins and ends.
   */
  const { start, end, } = tableLinesOf({
    lines,
    tableName,
  },);
  /**
   The numbers found so far.
   */
  const values = new Map<string, number>();
  for (let at = start + 1; at < end; at += 1) {
    /**
     This line.
     */
    const line = lines[at] ?? '';
    /**
     The key this line names.
     */
    const key = objectEntryKeyOf(line,);
    if (key === undefined) continue;
    /**
     Where the key's separator ends.
     */
    const keyEnd = line.indexOf(ENTRY_KEY_END, ENTRY_START.length,);
    /**
     Where the number ends before its trailing comma.
     */
    const valueEnd = line.endsWith(',',) ? line.length - 1 : line.length;
    values.set(
      key,
      parseTsNumber(line.slice(
        keyEnd + ENTRY_KEY_END.length,
        valueEnd,
      ),),
    );
  }
  return values;
}

/**
 A TypeScript data file with its numeric object rewritten from the values given, existing entries keeping their
 places and a new key appended in path order.

 @param text - the file's text

 @param tableName - the exported constant's name

 @param values - every key and its number

 @returns the renewed file's text

 @throws Error when the file holds no such object

 @example
 ```ts
 renewedTsRecordText({ text, tableName: 'A', values: new Map([['b', 2], ['a', 1]]) });
 ```
 */
export function renewedTsRecordText({
  text,
  tableName,
  values,
}: {
  readonly text: string;
  readonly tableName: string;
  readonly values: ReadonlyMap<string, number>;
},): string {
  /**
   The file's lines.
   */
  const lines = text.split('\n',);
  /**
   Where the table begins and ends.
   */
  const { start, end, } = tableLinesOf({
    lines,
    tableName,
  },);
  /**
   Each existing key that kept its line.
   */
  const seenKeys = new Set<string>();
  /**
   The table's lines with existing entries updated.
   */
  const updated: string[] = [];
  for (const line of lines.slice(
    start + 1,
    end,
  )) {
    /**
     The key this line names, when it is an entry.
     */
    const key = objectEntryKeyOf(line,);
    if (key === undefined) {
      updated.push(line,);
      continue;
    }
    seenKeys.add(key,);
    /**
     The value for this key.
     */
    const value = values.get(key,);
    if (value === undefined) continue;
    updated.push(`${ENTRY_START}${key}${ENTRY_KEY_END}${formatTsNumber(value)},`,);
  }
  const added = [...values.entries(),]
    .filter(function isNew([
      key,
    ]: readonly [
      string,
      number
    ],): boolean {
      return !seenKeys.has(key,);
    },)
    .toSorted(function byKey([
      left,
    ]: readonly [
      string,
      number
    ], [
      right,
    ]: readonly [
      string,
      number
    ],): number {
      return left.localeCompare(right,);
    },)
    .map(function entryLine([
      key,
      value,
    ]: readonly [
      string,
      number
    ],): string {
      return `${ENTRY_START}${key}${ENTRY_KEY_END}${formatTsNumber(value)},`;
    },);
  return [
    ...lines.slice(
      0,
      start + 1,
    ),
    ...updated,
    ...added,
    ...lines.slice(end,),
  ]
    .join('\n',);
}
