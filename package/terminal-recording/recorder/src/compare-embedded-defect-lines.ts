/**
 Removing known-defect text that can land inside another writer's line,
 including the line break it adds, before the session comparison.
 */

import type {
  CastDifference,
  DefectLineAbsence,
} from './comparison-difference.ts';
import type {
  ScenarioDefectLine,
} from './scenario-defect-lines.ts';

/**
 One exact occurrence of a defect text in a session text.
 */
type DefectOccurrence = {
  readonly start: number;
  readonly end: number;
  readonly line: number;
};

/**
 Finds every non-overlapping occurrence of one defect text with its line number.

 @param text - session text after masks

 @param needle - exact defect text after masks

 @returns occurrences in text order

 @example
 ```ts
 const found = defectOccurrences({ text: 'a\nnotice\nb', needle: 'notice' });
 ```
 */
function defectOccurrences({
  text,
  needle,
}: {
  readonly text: string;
  readonly needle: string;
},): readonly DefectOccurrence[] {
  /**
   Occurrences and scan progress kept in one constant binding.
   */
  const state: {
    readonly found: DefectOccurrence[];
    cursor: number;
    line: number;
  } = {
    found: [],
    cursor: 0,
    line: 1,
  };
  while (state.cursor <= text.length) {
    /**
     Next occurrence at or after the current scan position.
     */
    const start = text.indexOf(
      needle,
      state.cursor,
    );
    if (start === (-1))
      break;
    for (let index = state.cursor; index < start; index += 1) {
      if (text[index] === '\n')
        state.line += 1;
    }
    state.found
      .push({
        start,
        end: start + needle.length,
        line: state.line,
      },);
    state.cursor = start + needle.length;
  }
  return state.found;
}

/**
 Removes occurrences and the line break each one adds.

 @param text - session text after masks

 @param occurrences - occurrences to remove, in text order

 @returns session text without those occurrences

 @example
 ```ts
 const text = removeDefectOccurrences({ text: 'a\r\nnotice\r\nb', occurrences: [] });
 ```
 */
function removeDefectOccurrences({
  text,
  occurrences,
}: {
  readonly text: string;
  readonly occurrences: readonly DefectOccurrence[];
},): string {
  /**
   Output pieces and scan position kept in one constant binding.
   */
  const state: {
    readonly pieces: string[];
    cursor: number;
  } = {
    pieces: [],
    cursor: 0,
  };
  for (const occurrence of occurrences) {
    state.pieces
      .push(text.slice(
        state.cursor,
        occurrence.start,
      ),);
    state.cursor = occurrence.end;
    if (text.startsWith(
      '\r\n',
      state.cursor,
    ))
      state.cursor += 2;
    else if (text.startsWith(
      '\n',
      state.cursor,
    ))
      state.cursor += 1;
    else if (text.startsWith(
      '\r',
      state.cursor,
    ))
      state.cursor += 1;
  }
  state.pieces
    .push(text.slice(state.cursor,),);
  return state.pieces
    .join('',);
}

/**
 Result of handling embedded known-defect declarations on both session sides.
 */
export type EmbeddedDefectComparison = {
  readonly leftText: string;
  readonly rightText: string;
  readonly differences: readonly CastDifference[];
  readonly absentDefectLines: readonly DefectLineAbsence[];
};

/**
 Reports extra embedded defect occurrences and removes allowed occurrences
 together with the line breaks they add.

 @param leftText - masked left session text

 @param rightText - masked right session text

 @param knownDefectLines - embedded known-defect declarations

 @returns texts without the defect text, differences, and left-only occurrences

 @example
 ```ts
 const result = compareEmbeddedDefectLines({
   leftText: 'prompt\u001b[57Gnotice\r\nnext\n',
   rightText: 'prompt\r\nnotice\r\nnext\n',
   knownDefectLines: [{ issue: 7174, text: 'notice', maxOccurrences: 1, embedded: true }],
 });
 expect(result.leftText).toBe(result.rightText);
 ```
 */
export function compareEmbeddedDefectLines({
  leftText,
  rightText,
  knownDefectLines,
}: {
  readonly leftText: string;
  readonly rightText: string;
  readonly knownDefectLines: readonly ScenarioDefectLine[];
},): EmbeddedDefectComparison {
  /**
   Mutable result state scoped to this comparison.
   */
  const state: {
    leftText: string;
    rightText: string;
    readonly differences: CastDifference[];
    readonly absentDefectLines: DefectLineAbsence[];
  } = {
    leftText,
    rightText,
    differences: [],
    absentDefectLines: [],
  };
  for (const declaration of knownDefectLines) {
    /**
     Occurrences on both sides before this declaration is removed.
     */
    const leftOccurrences = defectOccurrences({
      text: state.leftText,
      needle: declaration.text,
    },);
    /**
     Right occurrences before this declaration is removed.
     */
    const rightOccurrences = defectOccurrences({
      text: state.rightText,
      needle: declaration.text,
    },);
    /**
     Left occurrences beyond the allowed count.
     */
    const extraLeft = leftOccurrences.slice(declaration.maxOccurrences,);
    /**
     Right occurrences beyond the allowed count.
     */
    const extraRight = rightOccurrences.slice(declaration.maxOccurrences,);
    /**
     First extra occurrence on each side.
     */
    const [firstExtraLeft,] = extraLeft;
    /**
     First extra occurrence on the right side.
     */
    const [firstExtraRight,] = extraRight;
    if ((firstExtraLeft !== undefined) || (firstExtraRight !== undefined)) {
      /**
       Earlier of the two extra occurrence lines, when both sides hold one.
       */
      const extraLine = firstExtraLeft === undefined
        ? (firstExtraRight?.line ?? 1)
        : firstExtraRight === undefined
          ? firstExtraLeft.line
          : Math.min(
            firstExtraLeft.line,
            firstExtraRight.line,
          );
      state.differences
        .push({
          region: 'session',
          line: extraLine,
          left: firstExtraLeft === undefined ? '' : declaration.text,
          right: firstExtraRight === undefined ? '' : declaration.text,
        },);
    }
    if (leftOccurrences.length > rightOccurrences.length) {
      state.absentDefectLines
        .push({
          issue: declaration.issue,
          text: declaration.text,
          maxOccurrences: declaration.maxOccurrences,
          presentInLeft: leftOccurrences.length,
          presentInRight: rightOccurrences.length,
          absentOccurrences: leftOccurrences.length - rightOccurrences.length,
        },);
    }
    state.leftText = removeDefectOccurrences({
      text: state.leftText,
      occurrences: leftOccurrences,
    },);
    state.rightText = removeDefectOccurrences({
      text: state.rightText,
      occurrences: rightOccurrences,
    },);
  }
  return {
    leftText: state.leftText,
    rightText: state.rightText,
    differences: state.differences,
    absentDefectLines: state.absentDefectLines,
  };
}
