/**
 The name a batch list carries, and the search that finds one batch's list by the batch name whatever day the list was written on.

 A list is named `batch-of-<day>-<batch>.json`. The day says when the list was written and is no part of what names the batch, so a
 held file's content, which is the batch name, is enough to find its one list. The launcher typed one day into the name it looked
 for until 2026-12-04 (`batch-of-2026-11-29-<batch>.json`), so a list any of this package's three writers wrote on another day could
 not be found by it. Nobody met that only because the rounds were still started by the session's own scratch tools, which name every
 list with that one day by habit.

 What makes a file a list of a batch name is read here once for every reader: the day has the shape `YYYY-MM-DD`, and what follows it
 is the batch name whole. Matching the name alone would find `a-round`'s list for the batch `round`, which is a different batch.

 @module
 */

/**
 What a batch list's name begins with.
 */
const LIST_START = 'batch-of-';

/**
 What a batch list's name ends with.
 */
const LIST_EXTENSION = '.json';

/**
 The character between a list's day and its batch name, and between the parts of the day itself.
 */
const DAY_SEPARATOR = '-';

/**
 How many characters a day takes, which is `YYYY-MM-DD`.
 */
const DAY_LENGTH = 10;

/**
 Where the first separator of a day stands, which is after the year.
 */
const FIRST_DAY_SEPARATOR_POSITION = 4;

/**
 Where the second separator of a day stands, which is after the month.
 */
const SECOND_DAY_SEPARATOR_POSITION = 7;

/**
 The lowest character a digit can be.
 */
const LOWEST_DIGIT = '0';

/**
 The highest character a digit can be.
 */
const HIGHEST_DIGIT = '9';

/**
 Reads whether one character is a digit.

 @param character - the character to read, which is empty text past the end of its text

 @returns whether it is one of the ten digits

 @example
 ```ts
 const isADigit = isADigit({ character: '4' },);
 ```
 */
function isADigit({ character, }: { readonly character: string },): boolean {
  return ((character >= LOWEST_DIGIT) && (character <= HIGHEST_DIGIT));
}

/**
 Reads whether a text is a day of the shape a batch list's name carries, which is `YYYY-MM-DD`.

 @param day - the text to read

 @returns whether it is a day of that shape

 @example
 ```ts
 const isADay = isADayOfAListsName({ day: '2026-12-04' },);
 ```
 */
function isADayOfAListsName({ day, }: { readonly day: string },): boolean {
  if (day.length !== DAY_LENGTH) {
    return false;
  }
  for (let index = 0; index < DAY_LENGTH; index += 1) {
    /**
     The character at this position.
     */
    const character = day.charAt(index,);
    if ((index === FIRST_DAY_SEPARATOR_POSITION) || (index === SECOND_DAY_SEPARATOR_POSITION)) {
      if (character !== DAY_SEPARATOR) {
        return false;
      }
      continue;
    }
    if (!isADigit({ character, })) {
      return false;
    }
  }
  return true;
}

/**
 Reads the name a batch list written on one day carries.

 @param day - the day the list was written on, as `YYYY-MM-DD`

 @param batch - the batch's name

 @returns the list's name

 @example
 ```ts
 const name = batchListNameOf({ day: '2026-12-04', batch: 'a-round' },);
 ```
 */
export function batchListNameOf({
  day,
  batch,
}: {
  readonly day: string;
  readonly batch: string;
},): string {
  return `${LIST_START}${day}${DAY_SEPARATOR}${batch}${LIST_EXTENSION}`;
}

/**
 Reads the shape of every list's name that carries one batch name, which is what a caller that finds no list names.

 @param batch - the batch's name

 @returns the shape, with one asterisk where the day stands

 @example
 ```ts
 const pattern = batchListPatternOf({ batch: 'a-round' },);
 ```
 */
export function batchListPatternOf({ batch, }: { readonly batch: string },): string {
  return `${LIST_START}*${DAY_SEPARATOR}${batch}${LIST_EXTENSION}`;
}

/**
 Reads the batch name one entry of a runs folder carries, or nothing when the entry is no batch list.

 @param entry - the entry's name in the runs folder

 @returns the batch name in the `batch` field, or an object naming none

 @example
 ```ts
 const named = batchNameOfAList({ entry: 'batch-of-2026-12-04-a-round.json' },);
 ```
 */
export function batchNameOfAList({ entry, }: { readonly entry: string },): { readonly batch?: string } {
  if ((!entry.startsWith(LIST_START,)) || (!entry.endsWith(LIST_EXTENSION,))) {
    return {};
  }
  /**
   The list's name without its start and its extension, which is the day, the separator and the batch name.
   */
  const stem = entry.slice(
    LIST_START.length,
    entry.length - LIST_EXTENSION.length,
  );
  /**
   The day the list was written on.
   */
  const day = stem.slice(
    0,
    DAY_LENGTH,
  );
  if ((!isADayOfAListsName({ day, },))
    || (stem.charAt(DAY_LENGTH,) !== DAY_SEPARATOR)
  ) {
    return {};
  }
  return {
    batch: stem.slice(DAY_LENGTH + 1,),
  };
}

/**
 Reads every batch list of a runs folder that carries one batch name, whatever day each was written on.

 @param entries - the runs folder's entries

 @param batch - the batch's name

 @returns the names of the lists that carry it, in the folder's order

 @example
 ```ts
 const lists = batchListsCarrying({ entries: ['batch-of-2026-12-04-a.json', 'a-1'], batch: 'a' },);
 ```
 */
export function batchListsCarrying({
  entries,
  batch,
}: {
  readonly entries: readonly string[];
  readonly batch: string;
},): readonly string[] {
  return entries.filter(function carriesTheName(entry,) {
    /**
     The batch name the entry carries, or nothing when it is no batch list.
     */
    const named = batchNameOfAList({ entry, },);
    return (named.batch === batch);
  },);
}
