/**
 What a run's free-form Pi arguments mean, read with the option grammar Pi's command line uses, and which of them resume a session
 this package cannot mask before the start.

 The driver masks the session it is told about with its own `--session` option. Pi's command line is also open to free-form words, and
 Pi's own parser reads `--session`, `--session-id`, `--fork`, `--continue` and `--resume` there: a run started with one of those
 resumes entries that this run's hooks never saw, and Pi's compaction builds a request from them. So the words are read here as Pi's
 parser reads them, and one that resumes a session is refused with its reason instead of started.

 The reading is this package's own rather than an import of Pi's package: importing `@earendil-works/pi-coding-agent` for its
 `parseArgs` loaded 72 MB of proportional memory into the driver, which waits beside every run for the whole run (issue 6991). The
 grammar below is the part of Pi's reader that decides these words and consumes the values of Pi's own options, so an option whose
 value is a word that looks like a session flag is read as Pi reads it.

 @module
 */

//region The words that resume

/**
 A free-form word that names or resumes a session, and why it is refused.
 */
export type RefusedFreeFormWord = {
  /**
   The word as the caller wrote it.
   */
  readonly word: string;

  /**
   Why a run cannot start with it.
   */
  readonly reason: string;
};

/**
 The words that name or resume a session, which Pi reads from its own command line.
 */
const WORDS_THAT_RESUME: ReadonlySet<string> = new Set([
  '--session',
  '--session-id',
  '--fork',
  '--continue',
  '-c',
  '--resume',
  '-r',
]);

/**
 The Pi flags that resume a session without taking a value.
 */
const FLAGS_THAT_RESUME_WITHOUT_A_VALUE: ReadonlySet<string> = new Set([
  '--continue',
  '-c',
  '--resume',
  '-r',
]);

/**
 The Pi flags that resume a session and take the word after them as their value.
 */
const FLAGS_THAT_RESUME_WITH_A_VALUE: ReadonlySet<string> = new Set([
  '--session',
  '--session-id',
  '--fork',
]);

/**
 The Pi options that always take the word after them as their value, even when that word begins with a dash.
 */
const OPTIONS_THAT_TAKE_THE_NEXT_WORD: ReadonlySet<string> = new Set([
  '--api-key',
  '--append-system-prompt',
  '-e',
  '--exclude-tools',
  '--export',
  '--extension',
  '--fork',
  '-n',
  '--models',
  '--name',
  '--prompt-template',
  '--provider',
  '--session',
  '--session-dir',
  '--session-id',
  '--skill',
  '--system-prompt',
  '-t',
  '--theme',
  '--thinking',
  '--tools',
  '-xt',
]);

/**
 The reason every refused word is refused with, which says where the masking happens instead.
 */
const REFUSAL = 'it resumes a session this package cannot mask before Pi reads it, because the driver masks only the session its own '
  + '--session option names; pass that option instead, so the session is masked before the start';

//endregion The words that resume

//region Reading them

/**
 What Pi's reader makes of the words this package asks about.
 */
type FreeFormReading = {
  /**
   Whether the words name or resume a session.
   */
  readonly resumes: boolean;

  /**
   Whether the words tell Pi to keep no session at all.
   */
  readonly noSession: boolean;
};

/**
 Says whether one of Pi's options that take a value consumes the next word, as Pi's reader does for that option.

 @param word - the option as written

 @param words - all the words, whose next word is read

 @param index - the option's place in the words

 @returns whether the next word belongs to this option

 @example
 ```ts
 const consumed = consumesNextWord({ word: '--provider', words: ['--provider', '--continue'], index: 0 });
 ```
 */
function consumesNextWord({
  word,
  words,
  index,
}: {
  readonly word: string;
  readonly words: readonly string[];
  readonly index: number;
}): boolean {
  /**
   The word after the option, or nothing at the end of the words.
   */
  const next = words[index + 1];
  if (next === undefined) {
    return false;
  }
  if (OPTIONS_THAT_TAKE_THE_NEXT_WORD.has(word,)) {
    return true;
  }
  if (word === '--mode') {
    return !next.startsWith('-',);
  }
  if ((word === '--print') || (word === '-p')) {
    if (next.startsWith('@',)) {
      return false;
    }
    if (!next.startsWith('-',)) {
      return true;
    }
    return next.startsWith('---',);
  }
  if (word === '--use-theme') {
    return !next.startsWith('-',);
  }
  if (word === '--list-models') {
    if (next.startsWith('-',)) {
      return false;
    }
    return !next.startsWith('@',);
  }
  if (word === '--tui-mode') {
    if (next === 'regular') {
      return true;
    }
    if (next === 'fullscreen') {
      return true;
    }
    return !next.startsWith('-',);
  }
  if (word.startsWith('--',)) {
    if (word.includes('=',)) {
      return false;
    }
    if (next.startsWith('-',)) {
      return false;
    }
    return !next.startsWith('@',);
  }
  return false;
}

/**
 Reads the free-form words the way Pi's argument reader reads them, for the words that name a session and the one that keeps none.

 @param words - the free-form words the run was given

 @returns whether they resume a session and whether they keep no session

 @example
 ```ts
 const reading = readFreeFormWords(['--session', '/tmp/old.jsonl']);
 ```
 */
function readFreeFormWords(words: readonly string[],): FreeFormReading {
  /**
   What this reading has found so far.
   */
  const reading = {
    resumes: false,
    noSession: false,
  };
  for (let index = 0; index < words.length; index += 1) {
    /**
     The word being read.
     */
    const word = words[index];
    if (word === undefined) {
      break;
    }
    if (word === '--') {
      break;
    }
    if (FLAGS_THAT_RESUME_WITHOUT_A_VALUE.has(word,)) {
      reading.resumes = true;
      continue;
    }
    if (word === '--no-session') {
      reading.noSession = true;
      continue;
    }
    if (FLAGS_THAT_RESUME_WITH_A_VALUE.has(word,)) {
      /**
       The place of the value word this option takes.
       */
      const nextIndex = index + 1;
      if (nextIndex < words.length) {
        reading.resumes = true;
        index = nextIndex;
      }
      continue;
    }
    if (consumesNextWord({
      word,
      words,
      index,
    },)) {
      index += 1;
    }
  }
  return reading;
}

/**
 Reads a run's free-form Pi words and says which of them resume a session.

 @param words - the free-form words the run was given

 @returns the refused words and why, in the order they were written

 @example
 ```ts
 const refused = refusedFreeFormWords({ words: ['--session', '/tmp/old.jsonl',], },);
 ```
 */
export function refusedFreeFormWords({ words, }: { readonly words: readonly string[] },): readonly RefusedFreeFormWord[] {
  /**
   What Pi's reader makes of the words.
   */
  const parsed = readFreeFormWords(words,);
  if (!parsed.resumes) {
    return [];
  }
  /**
   The words that say so, as the caller wrote them.
   */
  return words
    .filter(function namesASession(word,) {
      // Pi's reader takes both `--session <path>` and `--session=<path>`, so the flag before an `=` is what is asked about.
      return WORDS_THAT_RESUME.has(word.split('=',)[0] ?? word,);
    },)
    .map(function refused(word,) {
      return {
        word,
        reason: REFUSAL,
      };
    },);
}

/**
 Says whether a run's free-form words tell Pi to keep no session at all.

 @param words - the free-form words the run was given

 @returns whether Pi will write no session, which leaves nothing for the session's own masking to clear

 @example
 ```ts
 const none = keepsNoSession({ words: ['--no-session',], },);
 ```
 */
export function keepsNoSession({ words, }: { readonly words: readonly string[] },): boolean {
  /**
   What Pi's reader makes of the words.
   */
  const reading = readFreeFormWords(words,);
  return reading.noSession;
}

//endregion Reading them
