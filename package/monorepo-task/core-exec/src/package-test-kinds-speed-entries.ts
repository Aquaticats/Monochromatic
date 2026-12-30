/**
 The repository's one list of packages that have no speed test yet (`HFM`), `speed_test_entries.json`, each with why.

 An entry has one of three kinds:

 - `covered-by`: the package's cost is its caller's, and the entry names the package whose speed test runs through it;
 - `nothing-takes-time`: nothing in the package takes time;
 - `test-still-to-be-written`: its speed test is still to be written.

 The list may only get shorter: an entry for a package that gains a speed test is refused, so it goes when its gap
 closes. An entry that names a covering package without a speed test, or a package that is gone, is refused too.

 This module imports nothing, so its parser can be loaded anywhere.

 @module
 */

//region Shapes

/**
 The list's file name at the repository root.
 */
export const SPEED_TEST_ENTRIES = 'speed_test_entries.json';

/**
 The kinds of entry a package without a speed test may have.
 */
export const SPEED_TEST_ENTRY_KINDS = [
  'covered-by',
  'nothing-takes-time',
  'test-still-to-be-written',
] as const;

/**
 One kind of entry.
 */
export type SpeedTestEntryKind = typeof SPEED_TEST_ENTRY_KINDS[number];

/**
 One package's entry.
 */
export type SpeedTestEntry = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   Which of the three kinds it is.
   */
  readonly kind: SpeedTestEntryKind;
  /**
   The covering package for `covered-by`, empty for the other kinds.
   */
  readonly by: string;
  /**
   Why, in a sentence a stranger understands.
   */
  readonly reason: string;
};

/**
 The list as read, with what is wrong with it.
 */
export type SpeedTestEntryList = {
  /**
   Each entry.
   */
  readonly entries: readonly SpeedTestEntry[];
  /**
   Each entry that could not be read, with the folder it names where one is known.
   */
  readonly problems: readonly {
    readonly folder: string;
    readonly detail: string;
  }[];
};

//endregion Shapes

//region Reading the list

/**
 Whether a parsed value is an object with named fields.

 @param value - the parsed value

 @returns true for a plain object

 @example
 ```ts
 isFields({}); // true
 ```
 */
function isFields(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether a word is one of the three entry kinds.

 @param value - the word

 @returns true when it names an entry kind

 @example
 ```ts
 isSpeedTestEntryKind('nothing-takes-time'); // true
 ```
 */
function isSpeedTestEntryKind(value: string,): value is SpeedTestEntryKind {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = SPEED_TEST_ENTRY_KINDS;
  return known.includes(value,);
}

/**
 Reads the list. An entry that is not understood excuses nothing and is named.

 @param text - the file's text

 @returns the entries and the problems

 @throws SyntaxError when the text is not JSON

 @example
 ```ts
 speedTestEntryListOf({ text: '{}' });
 ```
 */
export function speedTestEntryListOf({ text, }: { readonly text: string; },): SpeedTestEntryList {
  /**
   The parsed file.
   */
  const parsed: unknown = JSON.parse(text,);
  /**
   What has been read.
   */
  const entries: SpeedTestEntry[] = [];
  /**
   What could not be read.
   */
  const problems: {
    readonly folder: string;
    readonly detail: string;
  }[] = [];
  if (!isFields(parsed,)) return {
    entries,
    problems: [{
      folder: '',
      detail: 'the list is not an object keyed by package folder',
    },],
  };
  for (const [folder, value,] of Object.entries(parsed,)) {
    if (!isFields(value,)) {
      problems.push({
        folder,
        detail: `${folder}: its entry is not an object keyed by kind`,
      },);
      continue;
    }
    /**
     The kinds the entry names.
     */
    const kinds = Object.keys(value,);
    if (kinds.length !== 1) {
      problems.push({
        folder,
        detail: `${folder}: an entry names exactly one of ${SPEED_TEST_ENTRY_KINDS.join(', ',)}`,
      },);
      continue;
    }
    /**
     The kind name it writes.
     */
    const [kindName = '',] = kinds;
    if (!isSpeedTestEntryKind(kindName,)) {
      problems.push({
        folder,
        detail: `${folder}: an entry names exactly one of ${SPEED_TEST_ENTRY_KINDS.join(', ',)}`,
      },);
      continue;
    }
    /**
     The kind it names.
     */
    const kind = kindName;
    /**
     What the entry says for that kind.
     */
    const said = value[kind];
    if (kind === 'covered-by') {
      if (!isFields(said,)) {
        problems.push({
          folder,
          detail: `${folder}: a covered-by entry is { "package": "<package folder>", "reason": "<why>" }`,
        },);
        continue;
      }
      /**
       The covering package.
       */
      const packageName = said.package;
      /**
       The reason.
       */
      const reasonText = said.reason;
      if (((typeof packageName) !== 'string') || ((typeof reasonText) !== 'string')) {
        problems.push({
          folder,
          detail: `${folder}: a covered-by entry is { "package": "<package folder>", "reason": "<why>" }`,
        },);
        continue;
      }
      /**
       The covering package.
       */
      const by = packageName
        .trim();
      /**
       The reason.
       */
      const reason = reasonText
        .trim();
      if ((by === '') || (reason === '')) {
        problems.push({
          folder,
          detail: `${folder}: a covered-by entry names a package and a reason in words`,
        },);
        continue;
      }
      entries.push({
        folder,
        kind,
        by,
        reason,
      },);
      continue;
    }
    if ((typeof said) !== 'string') {
      problems.push({
        folder,
        detail: `${folder}: its ${kind} entry is a reason in words`,
      },);
      continue;
    }
    /**
     The reason it gives.
     */
    const reason = said
      .trim();
    if (reason === '') {
      problems.push({
        folder,
        detail: `${folder}: its ${kind} entry is a reason in words`,
      },);
      continue;
    }
    entries.push({
      folder,
      kind,
      by: '',
      reason,
    },);
  }
  return {
    entries,
    problems,
  };
}

//endregion Reading the list
