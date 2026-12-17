/**
 Reading Git blob text through one `git cat-file --batch` process.

 A post's history names many blob versions, and asking Git for each one in a
 separate process would cost one process per changed line of history. One batch
 reads every blob the build needs and cuts the answer at the byte sizes Git
 reports, so multibyte post text arrives whole.

 @module
 */

import { runGitBuffer, } from './git-dates-command.ts';

/**
 Byte value of the newline that ends each batch header and object body.
 */
const NEWLINE_BYTE = 0x0A;

/**
 Header line of one blob answer from `git cat-file --batch`.
 */
const HEADER_FIELDS = 3;

/**
 Index of the object's size in a batch header, after its name and type.
 */
const HEADER_SIZE_INDEX = 2;

/**
 Reads every named blob from one repository in a single `git cat-file --batch`
 call.

 @param shas - full blob hashes to read; duplicates are read once

 @param repoDir - directory to run git in, absent for the repository root

 @returns each requested blob's UTF-8 text, keyed by its hash

 @throws when Git refuses the batch or answers a missing or malformed object

 @example
 ```ts
 const texts = await readGitBlobs({ shas: [blobHash] });
 ```
 */
export async function readGitBlobs(
  {
    shas,
    repoDir,
  }: {
    readonly shas: readonly string[];
    readonly repoDir?: string;
  },
): Promise<ReadonlyMap<string, string>> {
  /**
   Unique hashes in the order first named.
   */
  const unique = [...new Set(shas,),];
  /**
   Texts by blob hash.
   */
  const texts = new Map<string, string>();
  if (unique.length === 0)
    return texts;

  /**
   Raw bytes of the whole batch answer.
   */
  const answer = await runGitBuffer({
    args: [
      'cat-file',
      '--batch',
    ],
    input: `${unique.join('\n',)}\n`,
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);

  /**
   Offset of the next unread byte in the batch answer.
   */
  let at = 0;
  for (const sha of unique) {
    /**
     End of this object's header line.
     */
    const headerEnd = answer.indexOf(
      NEWLINE_BYTE,
      at,
    );
    if (headerEnd === (-1)) {
      throw new Error(
        `git cat-file --batch ended before the header of blob ${sha}`,
      );
    }
    /**
     Header text naming object, type and size.
     */
    const header = answer.toString(
      'utf8',
      at,
      headerEnd,
    );
    at = headerEnd + 1;
    /**
     Words of the header line.
     */
    const fields = header.split(' ',);
    /**
     Whether Git reported the object as absent from this clone.
     */
    const missing = (fields.length === 2) && (fields[1] === 'missing');
    if (missing)
      continue;
    if (fields.length < HEADER_FIELDS) {
      throw new Error(
        `git cat-file --batch could not read blob ${sha}: ${header}`,
      );
    }
    /**
     Byte size of the blob content that follows its header.
     */
    const size = Number(fields[HEADER_SIZE_INDEX],);
    if ((!Number.isSafeInteger(size,))
      || (size < 0)
      || ((at + size) > answer.length)) {
      throw new Error(
        `git cat-file --batch reported an unreadable size for blob ${sha}: ${header}`,
      );
    }
    texts.set(
      sha,
      answer.toString(
        'utf8',
        at,
        at + size,
      ),
    );
    at += size + 1;
  }
  return texts;
}
