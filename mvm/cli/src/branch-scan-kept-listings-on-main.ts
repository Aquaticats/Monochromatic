/**
 The kept-listing matcher this package carried before this round, kept as the second
 net of the rule in `./branch-scan-kept-listings.ts`.

 This is `isAListingLine` of
 `package/mvm/cli/src/branch-scan-kept-listings.ts` at `origin/main`'s
 `1a06fa79ec`, copied whole with its own constants, its own label reader and its own
 seventeen state words, and renamed so that a reader cannot take it for the rule the
 package ships.

 The rule asks it, behind two guards, about every line the printer's own shape does
 not settle, so that no line this matcher refused passes the rule (see the rule's
 own second net). Its two guards are the only reasons a line this
 matcher refuses is let through, and the round names and counts them: a state word
 no printer writes, and prose after the state rather than a size or a place a
 printer writes.

 @module
 */

//region The shape one line of a listing has

/**
 The letters a round's prefix is made of, and the number of them before the hyphen.
 */
const ROUND_PREFIX_LETTERS = 2;

/**
 The state words this matcher knows, in its own order. It is a list written by hand,
 which is why the rule keeps it only as a second net behind its own printers'
 tables, and why the round counts the words here that no printer writes.
 */
export const THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS: readonly string[] = [
  'active',
  'building',
  'crashed',
  'deleted',
  'deleting',
  'dying',
  'error',
  'in',
  'paused',
  'pmsuspended',
  'queued',
  'reboot',
  'running',
  'shut',
  'starting',
  'stopping',
  'suspended',
];

/**
 The words above as the set the matcher asks.
 */
const LISTING_STATES: ReadonlySet<string> = new Set(THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS,);

/**
 The clause `mvm list` prints for the virtual CPUs a machine was given.
 */
const SIZE_CLAUSE = ' vCPUs';

/**
 The clause `mvm list` prints for the memory a machine was given.
 */
const MEMORY_CLAUSE = ' GiB';

/**
 The clause `mvm list` prints for the place a machine stands in.
 */
const PLACE_CLAUSE = ' in ';

/**
 Whether a character is a lowercase ASCII letter.

 @param character - one character of a label

 @returns whether it is `a` to `z`

 @example
 ```ts
 isALowerLetter('y'); // true
 isALowerLetter('Y'); // false
 ```
 */
function isALowerLetter(character: string,): boolean {
  return (character >= 'a') && (character <= 'z');
}

/**
 Whether a character may stand after a round's prefix, in the rest of a label.

 @param character - one character of a label

 @returns whether it is a lowercase letter, a digit or a hyphen

 @example
 ```ts
 isALabelBody('1'); // true
 isALabelBody('Z'); // false
 ```
 */
function isALabelBody(character: string,): boolean {
  return isALowerLetter(character,)
    || ((character >= '0') && (character <= '9'))
    || (character === '-');
}

/**
 How many characters of a line its label of a round's own shape takes, or 0 when the
 line does not begin with one.

 @param line - one line of the branch's text

 @returns the label's length, and 0 when no label of that shape opens the line

 @example
 ```ts
 labelLengthAtStartOf('yd-01 active (2 vCPUs, 8 GiB)');     // 5
 labelLengthAtStartOf('mvm-yd-01 active (2 vCPUs, 8 GiB)'); // 0
 ```
 */
function labelLengthAtStartOf(line: string,): number {
  for (let offset = 0; offset < ROUND_PREFIX_LETTERS; offset += 1) {
    if (!isALowerLetter(line.charAt(offset,),)) return 0;
  }
  if (line.charAt(ROUND_PREFIX_LETTERS,) !== '-') return 0;
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readLabel(): number {
    /**
     Read cursor over the label's body, advancing to its end.
     */
    let index = ROUND_PREFIX_LETTERS + 1;
    while ((index < line.length) && isALabelBody(line.charAt(index,),)) index += 1;
    // A prefix with no body is a prefix and not a machine's label.
    return (index === (ROUND_PREFIX_LETTERS + 1)) ? 0 : index;
  })();
}

/**
 Whether a line is one machine's line of a listing, as this package's rule read it
 before this round: a label of a round's shape, one of the seventeen words above,
 and any of the three clause strings anywhere after that word.

 @param line - one line of the branch's text

 @returns whether that rule read the line as a listing's line for one machine

 @example
 ```ts
 isAListingLineAsMainReadsIt('yd-01 active (2 vCPUs, 8 GiB)'); // true
 isAListingLineAsMainReadsIt('the log came from yd-01');       // false
 ```
 */
export function isAListingLineAsMainReadsIt(line: string,): boolean {
  /**
   How many characters the line's label takes, and 0 when it opens with none.
   */
  const labelLength = labelLengthAtStartOf(line,);
  if (labelLength === 0) return false;
  /**
   What stands after the label, which begins with the machine's state.
   */
  const afterLabel = line.slice(labelLength,)
    .trimStart();
  /**
   The state word the line carries.
   */
  const state = afterLabel.split(' ',)[0] ?? '';
  if (!LISTING_STATES.has(state,)) return false;
  if (afterLabel.includes(SIZE_CLAUSE,)) return true;
  if (afterLabel.includes(MEMORY_CLAUSE,)) return true;
  return afterLabel.includes(PLACE_CLAUSE,);
}

//endregion The shape one line of a listing has
