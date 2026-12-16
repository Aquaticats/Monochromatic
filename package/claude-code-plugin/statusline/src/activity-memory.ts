/**
 Per-session memory of the last activity word, so renders whose transcript tail holds no gerund keep the previous one.

 The statusline command is a fresh process on every render, so the memory lives on disk.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  extname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';

import { readActivityWord, } from './activity.ts';
import {
  diagnosticLogger,
  reportUnreadable,
} from './diagnostic-logger.ts';
import { findGerundInText, } from './gerund.ts';

//region Memory file

/**
 Directory under the Claude home that holds one remembered word per session.
 */
const MEMORY_DIRECTORY = 'statusline-activity';

/**
 Locates the memory file of the session that owns a transcript.

 @param transcriptPath - path to session transcript JSONL, whose file name is the session id

 @param home - user home directory; an empty value yields a relative path that callers skip because no home is known

 @returns memory file path under the user's `~/.claude`

 @example
 ```ts
 memoryPathOf({
   transcriptPath: '/home/me/.claude/projects/x/3baeb2d2.jsonl',
   home: '/home/me',
 });
 ```
 */
function memoryPathOf({
  transcriptPath,
  home,
}: Readonly<{
  transcriptPath: string;
  home: string;
}>,): string {
  /**
   Session id: the transcript file name without its extension.
   */
  const sessionId = basename(
    transcriptPath,
    extname(transcriptPath,),
  );
  return join(
    home,
    '.claude',
    MEMORY_DIRECTORY,
    `${sessionId}.txt`,
  );
}

/**
 Reads the word remembered for a session.

 @param memoryPath - memory file path

 @returns remembered word, or empty string when absent, unreadable, or not exactly one word the extractor could have produced

 @example
 ```ts
 await readRememberedWord({ memoryPath: '/home/me/.claude/statusline-activity/3baeb2d2.txt' });
 ```
 */
async function readRememberedWord({
  memoryPath,
}: Readonly<{
  memoryPath: string;
}>,): Promise<string> {
  try {
    /**
     Stored text.
     */
    const stored = await readFile(
      memoryPath,
      'utf8',
    );
    /**
     Stored word without the trailing newline.
     */
    const word = stored.trim();
    // Re-running the extractor guards the terminal against edited or corrupt files.
    return findGerundInText(word,) === word
      ? word
      : '';
  }
  catch (error: unknown) {
    // A session's first render has no remembered word, which is ordinary; the
    // path names which memory file was unreadable.
    reportUnreadable({
      error,
      l: tagged({
        tag: readRememberedWord.name,
        l: diagnosticLogger,
      },),
      subject: `remembered activity word unreadable from ${memoryPath}`,
    },);
    return '';
  }
}

/**
 Stores the word for a session.

 @param memoryPath - memory file path

 @param word - word to remember

 @example
 ```ts
 await writeRememberedWord({ memoryPath: '/home/me/.claude/statusline-activity/3baeb2d2.txt', word: 'Testing' });
 ```
 */
async function writeRememberedWord({
  memoryPath,
  word,
}: Readonly<{
  memoryPath: string;
  word: string;
}>,): Promise<void> {
  try {
    await mkdir(
      dirname(memoryPath,),
      { recursive: true, },
    );
    await writeFile(
      memoryPath,
      `${word}\n`,
    );
  }
  catch (error: unknown) {
    // The status line still renders without the memory, and the write is
    // attempted again on the next render that extracts a new word, so this stays
    // at debug: a read-only home would otherwise report on every render.
    tagged({
      tag: writeRememberedWord.name,
      l: diagnosticLogger,
    },)
      .debug(`remembered activity word not persisted to ${memoryPath}: ${caughtValueText(error,)}`,);
  }
}

//endregion Memory file

//region Public reader

/**
 Reads this render's activity word from a transcript.

 A test substitutes it to see when a render's two reads start.
 */
type FreshWordReader = (input: Readonly<{ transcriptPath: string }>,) => Promise<string>;

/**
 Reads the activity word an earlier render of the same session kept.

 A test substitutes it to see when a render's two reads start.
 */
type RememberedWordReader = (input: Readonly<{ memoryPath: string }>,) => Promise<string>;

/**
 Reads the activity word, falling back to the word extracted on an earlier render of the same session.

 A freshly extracted word replaces the remembered one; the file is only written when the word changed.

 @param transcriptPath - path to session transcript JSONL

 @param home - user home directory holding the memory; defaults to `HOME` so tests can inject a disposable home, and an unset or empty home keeps no memory at all

 @param readFresh - reads this render's word; injected so tests can see when it starts

 @param readRemembered - reads the earlier render's word; injected so tests can see when it starts

 @returns capitalized activity word, or empty string when this session never produced one

 @example
 ```ts
 await readRememberedActivityWord({ transcriptPath: '/tmp/session.jsonl' });
 ```
 */
async function readRememberedActivityWord({
  transcriptPath,
  home,
  readFresh = readActivityWord,
  readRemembered = readRememberedWord,
}: Readonly<{
  transcriptPath: string;
  home?: string;
  readFresh?: FreshWordReader;
  readRemembered?: RememberedWordReader;
}>,): Promise<string> {
  /**
   Home from the environment, used when the caller injects none.
   */
  const { HOME: environmentHome = '', } = process.env;
  /**
   Home that locates this session's memory file.
   */
  const resolvedHome = home ?? environmentHome;
  if (resolvedHome === '') {
    // Without a home there is no state directory to trust: reading or writing a
    // relative path would land in whatever directory the statusline started in.
    return await readFresh({ transcriptPath, },);
  }
  /**
   Memory file of this session.
   */
  const memoryPath = memoryPathOf({
    transcriptPath,
    home: resolvedHome,
  },);
  /**
   Word extracted from the transcript tail on this render, and the word kept from
   an earlier render.

   The two files are independent and neither read depends on the other, so both
   start together: a render waits for the slower read instead of paying for both
   in turn, and a render is a fresh process, so that saving is paid on every
   refresh.
   */
  const [fresh, remembered,] = await Promise.all([
    readFresh({ transcriptPath, },),
    readRemembered({ memoryPath, },),
  ],);

  if (fresh.length === 0)
    return remembered;
  if (fresh !== remembered)
    await writeRememberedWord({
      memoryPath,
      word: fresh,
    },);
  return fresh;
}

//endregion Public reader

export {
  memoryPathOf,
  readRememberedActivityWord,
  readRememberedWord,
  writeRememberedWord,
};
