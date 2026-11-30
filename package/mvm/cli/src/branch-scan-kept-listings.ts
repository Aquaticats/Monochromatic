/**
 A listing of rented machines kept in a branch, which names every machine the
 project had at the moment it was read, whatever round rented them.

 This is the class that does not depend on the moment a scan runs. The live-label
 class can only refuse the label of a machine that is alive when it runs, and a
 listing kept as evidence was read at a moment whose living machines may be gone at
 the merge and alive again later, when a round gives a machine a name another round
 used before. Six files on `main` on 2026-11-30 were one round's whole listing of the
 project's machines, and each passed a scan whose listing of live machines was
 empty at the merge.

 So a listing is refused by its own shape, and no liveness is needed to refuse it.
 The shape is what `mvm list` prints, one machine a line: a label of the round's own
 shape, the machine's state, and either the size it was given or the place it
 stands in.

 @module
 */

import type { ScannedText, } from './branch-scan-additions.ts';

//region The shape one line of a listing has

/**
 The letters a round's prefix is made of, and the number of them before the hyphen.
 */
const ROUND_PREFIX_LETTERS = 2;

/**
 The state words `mvm list` prints, from libvirt's own states and the lowercased
 status of a cloud instance.
 */
const LISTING_STATES: ReadonlySet<string> = new Set([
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
]);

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
 Whether a line is one machine's line of a listing `mvm list` printed.
 
 A line is such a line when it opens with a label of a round's own shape, the state
 that follows is one `mvm list` prints, and the line carries either the size the
 machine was given or the place it stands in. A command line that would print a
 listing carries none of those, and neither does prose that names one machine.
 
 @param line - one line of the branch's text
 
 @returns whether the line is a listing's line for one machine

 @example
 ```ts
 isAListingLine('the log came from yd-01');            // false
 isAListingLine('mvm --backend ovh list --prefix yd-'); // false
 ```
 */
export function isAListingLine(line: string,): boolean {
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

//region Which places hold one

/**
 The places a branch's text holds a listing of rented machines at.
 
 Every added line that is a listing's line is such a place, so a round is told each
 line to remove. The lines are refused whether or not their machines are alive when
 the scan runs, which is what the live-label class cannot do.
 
 @param additions - every piece of the branch's text
 
 @returns the places a listing stands at, in the order they were handed in

 @example
 ```ts
 keptListingsIn({ additions }); // ['doc/evidence/list.txt:1', 'doc/evidence/list.txt:2']
 ```
 */
export function keptListingsIn({
  additions,
}: {
  readonly additions: readonly ScannedText[];
},): readonly ScannedText['location'][] {
  /**
   The places found so far, in the order they were handed in.
   */
  const places: ScannedText['location'][] = [];
  for (const addition of additions) {
    if (!isAListingLine(addition.text,)) continue;
    places.push(addition.location,);
  }
  return places;
}

/**
 Whether one place is a place {@link keptListingsIn} named.
 
 @param place - the place to look for

 @param places - every place a listing stands at
 
 @returns whether the place holds a listing's line

 @example
 ```ts
 isAListingPlace({ place, places }); // true
 ```
 */
export function isAListingPlace({
  place,
  places,
}: {
  readonly place: ScannedText['location'];
  readonly places: readonly ScannedText['location'][];
},): boolean {
  return places.some(function isTheSamePlace(candidate,) {
    if (candidate.kind !== place.kind) return false;
    if ((candidate.kind === 'commit-message-line') || (place.kind === 'commit-message-line')) {
      return (candidate.kind === 'commit-message-line')
        && (place.kind === 'commit-message-line')
        && (candidate.commit === place.commit)
        && (candidate.line === place.line);
    }
    if (candidate.path !== place.path) return false;
    if (candidate.kind === 'added-line') {
      return (place.kind === 'added-line') && (candidate.line === place.line);
    }
    return place.kind === 'new-file-name';
  },);
}

//endregion Which places hold one
