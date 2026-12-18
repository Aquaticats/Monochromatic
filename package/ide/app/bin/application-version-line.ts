// The version line the application prints for `--version`, read as the one question the bundle checks ask of it.
// What: whether a program's whole output opens with the application's own name and a three-part release number,
// `monochromatic-ide <major>.<minor>.<patch>`.
// Why: a copy of the executable alone in its own folder reports its version with no environment at all, which is how a
// check proves the copy starts and knows what it is; a line that opens with anything else, or that states fewer than
// three parts, is another program's answer or a release number the build never writes.
// Tested in application-version-line.test.ts.
import { isAsciiDigit } from './scan-characters.ts';

/**
 The label the application's version line opens with.
 */
const applicationLabel = 'monochromatic-ide ';

/**
 The parts a release number states, divided by dots.
 */
const releaseParts = 3;

/**
 Whether `text` opens with the application's name and a three-part release number.
 
 What: a prefix check followed by three runs of ASCII digits separated by dots, the answer an anchored
 `^monochromatic-ide \d+\.\d+\.\d+` pattern gave to the same text. The character after the last part is not read, so a
 suffix such as `-beta` or a commit behind the number leaves the line a version line, as the open-ended pattern found
 it.
 
 Why: the bundle check proves a lone copy starts and names itself by reading its `--version` output with no
 environment.
 
 
 @returns whether the output opens with a version line of this application
 
 @param text - the program's whole output
 
 @internal
 */
export function namesApplicationVersion(text: string): boolean {
  if (!text.startsWith(applicationLabel)) return false;
  return (function matchesVersion(): boolean {
    /**
     The at value.
     */
    let at = applicationLabel.length;
    for (let part = 0; part < releaseParts; part++) {
      /**
       The part start value.
       */
      const partStart = at;
      while (isAsciiDigit(text[at] ?? '')) at++;
      if (at === partStart) return false;
      if (part === (releaseParts
        - 1)) continue;
      if (text[at] !== '.') return false;
      at++;
    }
    return true;
  })();
}
