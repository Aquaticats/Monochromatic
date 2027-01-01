/**
 What a line of the app's log tells a run of the imitated storage.

 This file imports nothing: the guest of the imitated storage run gets this folder alone.

 @packageDocumentation
 */

/**
 The digits of a count that is not zero.
 */
const NONZERO_FIRST_DIGITS = '123456789';

/**
 Words of the line written when the library screen is laid out.
 */
const PROJECTED = 'the library screen was projected';

/**
 Tells whether a line holds a field whose value begins with a digit other than zero.

 @param line - line of the log

 @param field - name of the field with its equals sign

 @param from - index from which the field is looked for

 @returns whether the field counts something
 */
function countsSomething(
  {
    line,
    field,
    from,
  }: {
    readonly line: string;
    readonly field: string;
    readonly from: number
  },
): boolean {
  return Array.from(NONZERO_FIRST_DIGITS,)
    .some(function follows(digit,): boolean {
      return line.includes(
        `${field}${digit}`,
        from,
      );
    },);
}

/**
 A line of the list shown with at least one row.

 @param line - line of the log without color codes

 @returns whether it says so

 @example
 ```ts
 showsListWithRows('the library screen was projected rows=3',);
 ```
 */
export function showsListWithRows(line: string,): boolean {
  /**
   Where the line names the projection.
   */
  const at = line.indexOf(PROJECTED,);
  return (at !== (-1)) && countsSomething({
    line,
    field: 'rows=',
    from: at + PROJECTED.length,
  },);
}

/**
 A line of the window answering a moved focus.

 @param line - line of the log without color codes

 @returns whether it says so

 @example
 ```ts
 showsMovedFocus('{"reason":"focus"}',);
 ```
 */
export function showsMovedFocus(line: string,): boolean {
  return line.includes('"reason":"focus"',);
}

/**
 A line of one track measured.

 @param line - line of the log without color codes

 @returns whether it says so

 @example
 ```ts
 saysTrackWasMeasured('measured; upsert queued key=a',);
 ```
 */
export function saysTrackWasMeasured(line: string,): boolean {
  return line.includes('measured; upsert queued',);
}

/**
 A line in which the app counts an underrun, in any letter case.

 @param line - line of the log without color codes

 @returns whether it does

 @example
 ```ts
 countsUnderrun('short_callbacks=2',);
 ```
 */
export function countsUnderrun(line: string,): boolean {
  /**
   The line in one letter case.
   */
  const lower = line.toLowerCase();
  return lower.includes('underrun',) || countsSomething({
    line: lower,
    field: 'short_callbacks=',
    from: 0,
  },);
}
