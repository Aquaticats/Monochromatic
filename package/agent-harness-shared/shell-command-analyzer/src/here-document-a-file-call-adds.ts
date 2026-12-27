/**
 Reports whether a file-editing tool call would give a shell script its first here-document.

 Both agent harnesses reach the same decision here:
 the text the call leaves on disk is judged against the text the file holds now,
 so a script that already holds a here-document can still be edited.
 Running such a script is not judged at all.
 A file larger than the guards read is not judged either,
 and the call goes through.

 @module
 */

import { holdsHereDocument, } from './here-document-in-command.ts';
import { isShellScriptFile, } from './shell-script-language.ts';
import {
  textAfterEdits,
  type TextEdit,
} from './text-after-edits.ts';
import { textBeforeAFileChange, } from './text-before-a-file-change.ts';

//region Refusal

/**
 Words the refusal of a file change that adds a here-document to a script.

 @param path - file the call changes

 @returns reason text naming the file and what to write instead

 @example
 ```ts
 hereDocumentInScriptRefusal({ path: '/repo/setup.sh' });
 ```
 */
function hereDocumentInScriptRefusal({ path, }: { readonly path: string; },): string {
  return [
    `Blocked: this call would add a here-document (\`<<WORD\`) to the shell script \`${path}\`.`,
    'Its text ends at the first line that equals the end word, and the shell runs every line after that as a command.',
    'Keep the text in a file of its own that the script reads,',
    'or print a short one with `printf "%s\\n" "first line" "second line"`.',
    'A script that already holds a here-document can still be edited, and running one is allowed.',
  ]
    .join(' ',);
}

//endregion Refusal

//region Reads

/**
 Checks whether a change gives a shell script a here-document it does not hold now.

 @param path - file the change targets

 @param before - file text before the change, or empty text for a file the change creates

 @param after - file text the change would leave on disk

 @returns whether the change adds the script's first here-document

 @example
 ```ts
 changeAddsHereDocument({ path: '/repo/a.sh', before: '', after: 'cat <<EOF\nx\nEOF\n' }); // true
 ```
 */
function changeAddsHereDocument({
  path,
  before,
  after,
}: {
  readonly path: string;
  readonly before: string;
  readonly after: string;
},): boolean {
  return isShellScriptFile({
    path,
    text: after,
  },)
    && holdsHereDocument(after,)
    && (!holdsHereDocument(before,));
}

/**
 Checks whether a write call would give a shell script its first here-document.

 @param path - file the call writes

 @param content - text the call leaves in the file

 @returns whether the call adds one, false for a file past the read bound

 @example
 ```ts
 await writeAddsHereDocument({ path: '/repo/a.sh', content: 'cat <<EOF\nx\nEOF\n' });
 ```
 */
async function writeAddsHereDocument({
  path,
  content,
}: {
  readonly path: string;
  readonly content: string;
},): Promise<boolean> {
  /**
   What reading the file found.
   */
  const read = await textBeforeAFileChange({ path, },);
  return (read.outcome !== 'past-the-read-bound')
    && changeAddsHereDocument({
      path,
      before: (read.outcome === 'read-whole') ? read.text : '',
      after: content,
    },);
}

/**
 Checks whether an edit call would give a shell script its first here-document.

 @param path - file the call edits

 @param edits - replacements the call makes, in order

 @returns whether the call adds one, false for a file past the read bound

 @example
 ```ts
 await editAddsHereDocument({ path: '/repo/a.sh', edits: [{ oldText: 'x', newText: 'cat <<EOF' }] });
 ```
 */
async function editAddsHereDocument({
  path,
  edits,
}: {
  readonly path: string;
  readonly edits: readonly TextEdit[];
},): Promise<boolean> {
  /**
   What reading the file found.
   */
  const read = await textBeforeAFileChange({ path, },);
  if (read.outcome === 'past-the-read-bound')
    return false;
  /**
   Text the file holds now, empty for a file that is missing or unreadable.
   */
  const before = (read.outcome === 'read-whole') ? read.text : '';
  return changeAddsHereDocument({
    path,
    before,
    after: textAfterEdits({
      text: before,
      edits,
    },),
  },);
}

//endregion Reads

export {
  changeAddsHereDocument,
  editAddsHereDocument,
  hereDocumentInScriptRefusal,
  writeAddsHereDocument,
};
