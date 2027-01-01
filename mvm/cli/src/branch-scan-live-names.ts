/**
 Whether a line names one of the machines a listing holds, which is the one class
 of finding no shape can answer: a label is a name a round chose, and only the
 listing says whether the machine behind it is alive.

 A name counts when it stands unbroken: the characters at either end of it may be
 punctuation, a path separator or a hyphen, but never a letter or a digit, so
 `zz-live-one-guest-build.log` names the machine `zz-live-one` while `zz-live-onex`
 and `zz-live-one2` name another. That is the shape the evidence takes: a file a
 round makes is named after its machine and continues after a hyphen.

 @module
 */

import { extendsALabel, } from './branch-scan-characters.ts';

//region One name in one line

/**
 The position a search starts at when the occurrence it found is continued by one
 more character, which is the character after its start.
 */
const NEXT_CHARACTER = 1;

/**
 Whether one name stands unbroken somewhere in a line.
 
 @param line - the line to read

 @param name - the name to look for
 
 @returns whether an occurrence of the name has neither a letter nor a digit
 beside it

 @example
 ```ts
 holdsAnUnbrokenOccurrence({ line: 'zz-live-onex', name: 'zz-live-one' }); // false
 ```
 */
function holdsAnUnbrokenOccurrence({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
},): boolean {
  if (name.length === 0) return false;
  /* The IIFE keeps the search cursor out of this function's own scope: a `let` at
     a function's root is what `no-function-root-let` refuses. */
  return (function search(): boolean {
    /**
     Where the next search starts, which advances past every occurrence that a
     letter or a digit continues.
     */
    let from = 0;
    while (from <= (line.length - name.length)) {
      /**
       Where the name stands next, or -1 when it stands nowhere else.
       */
      const at = line.indexOf(
        name,
        from,
      );
      if (at === (-1)) return false;
      /**
       The character before the occurrence, empty at the line's start.
       */
      const before = (at === 0) ? '' : line.charAt(at - 1,);
      /**
       The character after the occurrence, empty at the line's end.
       */
      const after = line.charAt(at + name.length,);
      /**
       Whether a letter or a digit continues the machine's name on either side of
       the occurrence.
       */
      const continuesBefore = extendsALabel(before,);
      /**
       Whether a letter or a digit continues the machine's name after the
       occurrence.
       */
      const continuesAfter = extendsALabel(after,);
      if ((!continuesBefore) && (!continuesAfter)) return true;
      from = at + NEXT_CHARACTER;
    }
    return false;
  })();
}

//endregion One name in one line

//region One line against a listing

/**
 Whether a line names one of the machines a listing holds.
 
 @param line - the line to read

 @param names - every name the live listing holds
 
 @returns whether one of those names stands in the line

 @example
 ```ts
 holdsALiveName({ line: 'it answered', names: ['zz-live-one'] }); // false
 holdsALiveName({ line: 'zz-live-one-guest-build.log', names: ['zz-live-one'] }); // true
 ```
 */
export function holdsALiveName({
  line,
  names,
}: {
  readonly line: string;
  readonly names: readonly string[];
},): boolean {
  return names.some(function standsInTheLine(name,) {
    return holdsAnUnbrokenOccurrence({
      line,
      name,
    },);
  },);
}

//endregion One line against a listing
