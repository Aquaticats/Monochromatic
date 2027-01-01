/**
 Reads the commit a checkout's own Git files name, without starting a Git process, so a refresh that finds nothing changed can ask its
 cheap question before walking any package folder.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { CommitOfTheCheckout, } from './reading-the-main-checkout-before-a-refresh.ts';

//region Constants

/**
 The shortest length of a commit hash written in hexadecimal.
 */
const SHORTEST_COMMIT_TEXT_LENGTH = 40;

/**
 The longest length of a commit hash written in hexadecimal.
 */
const LONGEST_COMMIT_TEXT_LENGTH = 64;

/**
 The characters a commit hash written in hexadecimal holds.
 */
const HEXADECIMAL_CHARACTERS: ReadonlySet<string> = new Set<string>([
  '0',
  '1',
  '2',
  '3',
  '4',
  '5',
  '6',
  '7',
  '8',
  '9',
  'a',
  'b',
  'c',
  'd',
  'e',
  'f',
],);

//endregion Constants

//region Reading one file and the commit

/**
 Reads a text file, or answers no text when the operating system refused the read.

 @param path - the file to read

 @returns its text, absent when it could not be read

 @example
 ```ts
 const { text } = await textOrNothingOf({ path: '/repo/.git/HEAD', });
 ```
 */
async function textOrNothingOf({ path, }: { readonly path: string },): Promise<{ readonly text?: string }> {
  try {
    return { text: await readFile(
      path,
      'utf8',
    ), };
  }
  catch (error) {
    void caughtValueText(error,);
    return {};
  }
}

/**
 Says whether a text is a commit hash written in hexadecimal.

 @param text - the text a Git file gave

 @returns whether the text is 40 to 64 hexadecimal characters, of either case

 @example
 ```ts
 const commit = isCommitText({ text: 'a'.repeat(40), });
 ```
 */
function isCommitText({ text, }: { readonly text: string }): boolean {
  /**
   The text in lower case, so both cases of a hexadecimal digit match.
   */
  const lower = text.toLowerCase();
  if (lower.length < SHORTEST_COMMIT_TEXT_LENGTH) {
    return false;
  }
  if (lower.length > LONGEST_COMMIT_TEXT_LENGTH) {
    return false;
  }
  for (const character of lower) {
    if (!HEXADECIMAL_CHARACTERS.has(character,)) {
      return false;
    }
  }
  return true;
}

/**
 Reads the commit a Git directory's `HEAD` names, from its ref file or its `packed-refs` file.

 @param gitDirectory - the Git directory whose `HEAD` is read

 @returns the commit it names, or no commit when its files do not answer simply

 @example
 ```ts
 const { head } = await headOfGitDirectory({ gitDirectory: '/repo/.git', });
 ```
 */
async function headOfGitDirectory({ gitDirectory, }: { readonly gitDirectory: string },): Promise<CommitOfTheCheckout> {
  /**
   What the Git directory's `HEAD` holds.
   */
  const headText = await textOrNothingOf({ path: join(
    gitDirectory,
    'HEAD',
  ), },);
  /**
   The text of the Git directory's `HEAD` file, absent when it could not be read.
   */
  const rawHead = headText.text;
  if (rawHead === undefined) {
    return {};
  }
  /**
   The trimmed `HEAD` line.
   */
  const shown = rawHead.trim();
  if (!shown.startsWith('ref:',)) {
    return isCommitText({ text: shown, }) ? { head: shown, } : {};
  }
  /**
   The ref name after `HEAD`'s `ref:` word.
   */
  const afterRef = shown.slice('ref:'.length,);
  /**
   The ref `HEAD` names, such as `refs/heads/main`.
   */
  const ref = afterRef.trim();
  if (!ref.startsWith('refs/',)) {
    return {};
  }
  /**
   The ref's own file, when it is a loose ref.
   */
  const loose = await textOrNothingOf({ path: join(
    gitDirectory,
    ref,
  ), },);
  /**
   The text of the loose ref file, absent when the ref is packed instead.
   */
  const looseText = loose.text;
  if (looseText !== undefined) {
    /**
     The commit the loose ref names.
     */
    const commit = looseText.trim();
    return isCommitText({ text: commit, }) ? { head: commit, } : {};
  }
  /**
   The packed refs file, which holds a ref whose loose file is gone.
   */
  const packed = await textOrNothingOf({ path: join(
    gitDirectory,
    'packed-refs',
  ), },);
  /**
   The text of the packed refs file, absent when it could not be read.
   */
  const packedText = packed.text;
  if (packedText === undefined) {
    return {};
  }
  /**
   The lines of the packed refs file.
   */
  const packedLines = packedText.split('\n',);
  for (const line of packedLines) {
    if (line.startsWith('#',)) {
      continue;
    }
    /**
     The trimmed line of one packed ref.
     */
    const trimmedLine = line.trim();
    /**
     The fields of one packed ref line: the commit and the ref name.
     */
    const [commit, name,] = trimmedLine.split(' ',);
    if (name !== ref) {
      continue;
    }
    if (commit === undefined) {
      continue;
    }
    if (isCommitText({ text: commit, })) {
      return { head: commit, };
    }
  }
  return {};
}

//endregion Reading one file and the commit

//region The checkout's commit

/**
 Reads the commit the main checkout's own Git files name, without starting a Git process.

 A checkout's `HEAD` names either a commit or the ref whose file, or line of `packed-refs`, holds the commit. A checkout whose files
 do not answer this way leaves no commit, and the caller asks Git instead.

 @param mainCheckout - the checkout whose commit is asked for

 @returns the commit its Git files name, or no commit when they do not answer simply

 @example
 ```ts
 const { head } = await headOfCheckoutFromItsGitFiles({ mainCheckout: '/repo', });
 ```
 */
export async function headOfCheckoutFromItsGitFiles({
  mainCheckout,
}: {
  readonly mainCheckout: string;
},): Promise<CommitOfTheCheckout> {
  /**
   The checkout's Git marker, which a plain checkout keeps as a folder and a linked worktree as a file naming its Git directory.
   */
  const marker = join(
    mainCheckout,
    '.git',
  );
  /**
   The text of the marker, which is no file for a plain checkout.
   */
  const markerText = await textOrNothingOf({ path: marker, },);
  /**
   The text of the marker file, absent when the marker is a folder.
   */
  const markerContent = markerText.text;
  if (markerContent === undefined) {
    return await headOfGitDirectory({ gitDirectory: marker, },);
  }
  /**
   The trimmed marker line.
   */
  const shownMarker = markerContent.trim();
  if (!shownMarker.startsWith('gitdir:',)) {
    return {};
  }
  /**
   The Git directory path after the marker's `gitdir:` word.
   */
  const afterGitdir = shownMarker.slice('gitdir:'.length,);
  /**
   The Git directory the marker names, resolved from the checkout's folder.
   */
  const gitDirectory = resolve(
    mainCheckout,
    afterGitdir.trim(),
  );
  return await headOfGitDirectory({ gitDirectory, },);
}

//endregion The checkout's commit
