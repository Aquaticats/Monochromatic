// Reads of a license text for its copyright line, as the bundle checks ask for them.
// What: whether one line of the text opens with "Copyright " and names the project authors further along it, and
// whether the text mentions copyright at all, in either case of the letters.
// Why: the font notices are shipped verbatim, so the check can only demand that the text still states who holds the
// copyright; a line folded in the middle by an editor would name nobody, and a phrase occurring mid-line is a sentence
// about copyright rather than the notice itself. A grammar's notice may spell the word in any case.
// Tested in copyright-lines.test.ts.
import { holdsIgnoringAsciiCase } from './ascii-case-fold.ts';
import { isLineTerminator } from './scan-characters.ts';

/**
 The phrase a notice mentions, in whatever case it spells it.
 */
const copyrightWord = 'copyright';

/**
 The word a copyright line of a project-held notice puts before the holders: "The Inter Project Authors".
 */
const projectAuthors = 'Project Authors';

/**
 The label a copyright line opens with, followed by the year and the holders.
 */
const copyrightLabel = 'Copyright ';

/**
 Whether `text` mentions the word "copyright", spelled in either case of its letters.

 What: the answer an unanchored `copyright` pattern carrying the `i` flag gave to the same text.

 
 @returns whether the word occurs in the text
 
 @param text - the notice text to read
 
 @internal
 */
export function mentionsCopyright(text: string): boolean {
  return holdsIgnoringAsciiCase({
    text,
    phrase: copyrightWord
  });
}

/**
 Whether some line of `text` opens with "Copyright " and names the project authors on that same line.

 What: the answer an anchored `^Copyright .*Project Authors` pattern carrying the `m` flag gave to the same text.
 The line the label opens runs to the next line terminator of any kind, so a notice folded with a carriage return or
 a paragraph separator names nobody even when the phrase follows on the next line.

 
 @returns whether the text carries such a line
 
 @param text - the license text to read
 
 @internal
 */
export function hasProjectAuthorsCopyrightLine(text: string): boolean {
  // A match began only at the start of the text or right after a line terminator, so those are the only candidates.
  for (let at = 0; at < text.length; at++) {
    if ((at > 0) && (!isLineTerminator(text[at - 1] ?? ''))) continue;
    if (!text.startsWith(
      copyrightLabel,
      at
    )) continue;
    /**
     The after label value.
     */
    const afterLabel = at + copyrightLabel.length;
    /**
     The line end value.
     */
    let lineEnd = afterLabel;
    while ((lineEnd < text.length) && (!isLineTerminator(text[lineEnd] ?? ''))) lineEnd++;
    if (text.slice(
      afterLabel,
      lineEnd
    )
      .includes(projectAuthors)) return true;
  }
  return false;
}
