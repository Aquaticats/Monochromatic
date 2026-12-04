/**
 Reports the `rm` violations a file-editing tool call would add to a shell script.
 
 Both agent harnesses reach the same decision here:
 a write replaces the file, an edit changes part of it,
 and either one is judged by the text the call leaves on disk against the text
 the file holds now.
 Keeping that decision in one place is what makes two harnesses refuse the same
 changes.
 A file larger than {@link GUARD_FILE_READ_MAX_BYTES} is not read,
 so a change to it adds no finding:
 the call goes through,
 and one line names the file, its size and the bound.
 
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { pastTheGuardReadBoundNote, } from './guard-file-read.ts';
import { literalRmPathFindingsAddedToScriptFile, } from './literal-rm-paths-added-to-script-file.ts';
import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import {
  textAfterEdits,
  type TextEdit,
} from './text-after-edits.ts';
import { textBeforeAFileChange, } from './text-before-a-file-change.ts';

//region Logging

/**
 Logger root for the literal-`rm`-path guard.
 */
const parentLogger = tagged({ tag: 'literal-rm-paths', },);

//endregion Logging

//region Types

/**
 The text a change is judged against, or the answer that it is not judged.
 */
type FileTextToJudgeAgainst =
  | {
    /**
     The change is judged against the text the file holds now.
     */
    readonly judged: true;
    /**
     Text the file holds now, empty for a file that is missing or unreadable.
     */
    readonly text: string;
  }
    | {
    /**
     The file is past the read bound, so the change is not judged.
     */
      readonly judged: false;
    };

//endregion Types

//region Reads

/**
 Reads the text one change is judged against.
 
 A file past {@link GUARD_FILE_READ_MAX_BYTES} is not read,
 because holding its text twice is what ends the guardrail;
 the call is then judged against nothing at all rather than against a part of the file.
 
 @param path - file the call changes
 
 @returns the text to judge against, or that the call is not judged
 
 @example
 ```ts
 await fileTextToJudgeTheChangeAgainst({ path: '/repo/clean.sh', });
 ```
 */
async function fileTextToJudgeTheChangeAgainst({ path, }: { readonly path: string; },): Promise<FileTextToJudgeAgainst> {
  /**
   What reading the file found.
   */
  const read = await textBeforeAFileChange({ path, },);
  if (read.outcome === 'past-the-read-bound') {
    /**
     Function-tagged logger reporting a change no judgement was made of.
     */
    const innerLogger = tagged({
      tag: fileTextToJudgeTheChangeAgainst.name,
      l: parentLogger,
    },);
    innerLogger.warn(pastTheGuardReadBoundNote({
      path,
      fileBytes: read.fileBytes,
    },),);
    return { judged: false, };
  }
  return {
    judged: true,
    text: (read.outcome === 'read-whole')
      ? read.text
      : '',
  };
}

//endregion Reads

//region Public reads

/**
 Reports the violations a write call would add to a script file.
 
 @param path - file the call writes
 
 @param content - text the call leaves in the file
 
 @returns the violations the call adds, empty when it adds none or the file is past the read bound
 
 @example
 ```ts
 await literalRmPathFindingsAWriteWouldAdd({
   path: '/repo/clean.sh',
   content: 'rm -rf "$d"\n',
 });
 ```
 */
async function literalRmPathFindingsAWriteWouldAdd({
  path,
  content,
}: {
  readonly path: string;
  readonly content: string;
},): Promise<readonly LiteralRmPathFinding[]> {
  /**
   Text the change is judged against, absent when the file is past the read bound.
   */
  const before = await fileTextToJudgeTheChangeAgainst({ path, },);
  if (!before.judged)
    return [];
  return literalRmPathFindingsAddedToScriptFile({
    path,
    before: before.text,
    after: content,
  },);
}

/**
 Reports the violations an edit call would add to a script file.
 
 @param path - file the call edits
 
 @param edits - replacements the call makes, in order
 
 @returns the violations the call adds, empty when it adds none or the file is past the read bound
 
 @example
 ```ts
 await literalRmPathFindingsAnEditWouldAdd({
   path: '/repo/clean.sh',
   edits: [{ oldText: 'LITERAL', newText: '"$d"' }],
 });
 ```
 */
async function literalRmPathFindingsAnEditWouldAdd({
  path,
  edits,
}: {
  readonly path: string;
  readonly edits: readonly TextEdit[];
},): Promise<readonly LiteralRmPathFinding[]> {
  /**
   Text the change is judged against, absent when the file is past the read bound.
   */
  const before = await fileTextToJudgeTheChangeAgainst({ path, },);
  if (!before.judged)
    return [];
  return literalRmPathFindingsAddedToScriptFile({
    path,
    before: before.text,
    after: textAfterEdits({
      text: before.text,
      edits,
    },),
  },);
}

//endregion Public reads

export {
  literalRmPathFindingsAnEditWouldAdd,
  literalRmPathFindingsAWriteWouldAdd,
};
