/**
 Reads the Markdown files the fixer runs over before and after it runs, keeping the bytes each held before so a file whose words
 changed can be put back exactly as it was, and puts those files back.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  TextDecoder,
} from 'node:util';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

/**
 One Markdown file as it was before the fixer ran, with the bytes it held so it can be put back.
 */
export type OriginalMarkdownFile = {
  /**
   The file's path relative to the worktree.
   */
  readonly path: string;

  /**
   The bytes it held before the fixer ran.
   */
  readonly bytes: Buffer;

  /**
   Its text before the fixer ran.
   */
  readonly text: string;
};

/**
 What reading one Markdown file before the fixer runs gave.
 */
export type ReadMarkdownFile =
  | {
    readonly read: true;
    readonly file: OriginalMarkdownFile;
  }
    | {
      readonly read: false;
      readonly path: string;
      readonly problem: string;
    };

/**
 What reading one Markdown file after the fixer ran gave.
 */
export type FileAfterFix =
  | {
    readonly readable: true;
    readonly bytes: Buffer;
    readonly text: string;
  }
    | {
      readonly readable: false;
      readonly problem: string;
    };

/**
 Decodes bytes as UTF-8 without replacing anything, so a file the fixer left in another encoding is seen as changed.

 @param bytes - the bytes to decode
 

 @returns the text, or why it is not UTF-8
 

 @example
 ```ts
 const decoded = decodedTextOf({ bytes: Buffer.from('one two'), });
 ```
 */
function decodedTextOf({ bytes, }: { readonly bytes: Buffer },): {
  readonly decoded: true;
  readonly text: string;
} | {
  readonly decoded: false;
  readonly problem: string;
} {
  try {
    return {
      decoded: true,
      text: new TextDecoder(
        'utf-8',
        { fatal: true, },
      )
        .decode(bytes,),
    };
  }
  catch (error) {
    return {
      decoded: false,
      problem: caughtValueText(error,),
    };
  }
}

/**
 Reads one Markdown file of the worktree before the fixer runs, keeping its bytes to put it back with.

 @param worktree - the worktree the run worked in

 @param path - the file's path relative to the worktree
 

 @returns the file's bytes and text, or why it could not be read
 

 @example
 ```ts
 const file = await readMarkdownFileIn({ worktree: '/repo/.claude/worktrees/pi-a', path: 'doc/a.md', });
 ```
 */
export async function readMarkdownFileIn({
  worktree,
  path,
}: {
  readonly worktree: string;
  readonly path: string;
},): Promise<ReadMarkdownFile> {
  try {
    /**
     The file's bytes.
     */
    const bytes = await readFile(join(
      worktree,
      path,
    ),);
    /**
     Its text as UTF-8.
     */
    const decoded = decodedTextOf({ bytes, },);
    if (!decoded.decoded) {
      return {
        read: false,
        path,
        problem: `its text is not UTF-8: ${decoded.problem}`,
      };
    }
    return {
      read: true,
      file: {
        path,
        bytes,
        text: decoded.text,
      },
    };
  }
  catch (error) {
    return {
      read: false,
      path,
      problem: caughtValueText(error,),
    };
  }
}

/**
 Reads one file's bytes and text after the fixer ran.

 @param worktree - the worktree the run worked in

 @param path - the file's path relative to the worktree
 

 @returns its bytes and text, or why it could not be read as UTF-8
 

 @example
 ```ts
 const after = await readAfterFixIn({ worktree: '/repo/.claude/worktrees/pi-a', path: 'doc/a.md', });
 ```
 */
export async function readAfterFixIn({
  worktree,
  path,
}: {
  readonly worktree: string;
  readonly path: string;
},): Promise<FileAfterFix> {
  try {
    /**
     The file's bytes after the fixer ran.
     */
    const bytes = await readFile(join(
      worktree,
      path,
    ),);
    /**
     Its text as UTF-8.
     */
    const decoded = decodedTextOf({ bytes, },);
    if (!decoded.decoded) {
      return {
        readable: false,
        problem: `its text is not UTF-8: ${decoded.problem}`,
      };
    }
    return {
      readable: true,
      bytes,
      text: decoded.text,
    };
  }
  catch (error) {
    return {
      readable: false,
      problem: caughtValueText(error,),
    };
  }
}

/**
 Puts files back with the bytes they held before the fixer ran.

 @param worktree - the worktree the run worked in

 @param files - the files and the bytes each is to hold again
 

 @returns what could not be put back, empty when every file is as it was
 

 @example
 ```ts
 const problems = await putBackFilesIn({ worktree: '/repo/.claude/worktrees/pi-a', files: originals, });
 ```
 */
export async function putBackFilesIn({
  worktree,
  files,
}: {
  readonly worktree: string;
  readonly files: readonly OriginalMarkdownFile[];
},): Promise<readonly string[]> {
  /**
   What each put-back answered, in the files' own order.
   */
  const answers = await Promise.all(files.map(async function putBackOne(file,) {
    try {
      await writeFile(
        join(
          worktree,
          file.path,
        ),
        file.bytes,
      );
      return '';
    }
    catch (error) {
      return `${file.path} (${caughtValueText(error,)})`;
    }
  },),);
  return answers.filter(function isAProblem(answer,) {
    return answer !== '';
  },);
}
