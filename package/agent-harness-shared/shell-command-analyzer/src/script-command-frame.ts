/**
 The frame of a fish or PowerShell command reader, holding one command and word being read.

 Both script token readers share these frame operations:
 appending text to the current word,
 finishing a word into its command,
 and finishing a command into the collected list.
 A nested substitution or expression opens another frame with the same shape.

 @module
 */

import type {
  ScriptCommand,
  ScriptCommandWord,
} from './script-command-words.ts';

//region Constants

/**
 Empty set used by a reader that discards no leading connector word.
 */
const NO_LEADING_WORDS_DISCARDED: ReadonlySet<string> = new Set();

//endregion Constants

//region Types

/**
 Quote region a frame is inside, or empty text outside quotes.
 */
type ScriptQuote = '' | "'" | '"';

/**
 One command and word being read at the current nesting level.
 */
type ScriptCommandFrame = {
  /**
   Offset just after the opening delimiter of a nested frame, unused at the root.
   */
  readonly contentStart: number;
  /**
   Leading words this reader discards, such as fish's `and` and `or`.
   */
  readonly ignoredLeadingWords: ReadonlySet<string>;
  /**
   Complete words of the command still being read.
   */
  words: ScriptCommandWord[];
  /**
   Source spelling of the word still being read.
   */
  currentSource: string;
  /**
   Value of the word still being read after quote removal.
   */
  currentValue: string;
  /**
   Offset where the current word started.
   */
  currentOffset: number;
  /**
   Quote region the frame is inside.
   */
  quote: ScriptQuote;
  /**
   How many unclosed braces of a PowerShell `${name}` variable the word is inside.
   */
  variableBraceDepth: number;
  /**
   Whether the current command follows a pipe.
   */
  commandPiped: boolean;
  /**
   Whether the next command starts after a pipe.
   */
  pendingPipe: boolean;
};

//endregion Types

//region Frames

/**
 Creates the empty frame of the root or of one nested expression.

 @param contentStart - offset just after its opening delimiter

 @param ignoredLeadingWords - leading words this reader discards

 @returns fresh frame ready for its first word

 @example
 ```ts
 freshScriptCommandFrame({ contentStart: 0 });
 ```
 */
function freshScriptCommandFrame({
  contentStart,
  ignoredLeadingWords = NO_LEADING_WORDS_DISCARDED,
}: {
  readonly contentStart: number;
  readonly ignoredLeadingWords?: ReadonlySet<string>;
},): ScriptCommandFrame {
  return {
    contentStart,
    ignoredLeadingWords,
    words: [],
    currentSource: '',
    currentValue: '',
    currentOffset: 0,
    quote: '',
    variableBraceDepth: 0,
    commandPiped: false,
    pendingPipe: false,
  };
}

/**
 Appends text to the word being read, starting it at the given offset when it was empty.

 @param frame - frame whose word receives the text

 @param sourceText - source spelling to append

 @param valueText - value after quote removal to append

 @param offset - source offset of the appended text

 @example
 ```ts
 appendToFrameWord({ frame, sourceText: 'x', valueText: 'x', offset: 0 });
 ```
 */
function appendToFrameWord({
  frame,
  sourceText,
  valueText,
  offset,
}: {
  readonly frame: ScriptCommandFrame;
  readonly sourceText: string;
  readonly valueText: string;
  readonly offset: number;
},): void {
  if (frame.currentSource
    .length
    === 0)
    frame.currentOffset = offset;
  frame.currentSource += sourceText;
  frame.currentValue += valueText;
}

/**
 Ends the word being read and adds it to its frame's command.

 @param frame - frame whose word is finished

 @example
 ```ts
 finishScriptWord({ frame, });
 ```
 */
function finishScriptWord({ frame, }: { readonly frame: ScriptCommandFrame; },): void {
  if (frame.currentSource
    .length
    === 0)
    return;
  /**
   Finished word with its source spelling and quote-removed value.
   */
  const word: ScriptCommandWord = {
    value: frame.currentValue,
    sourceText: frame.currentSource,
    offset: frame.currentOffset,
  };
  frame.currentSource = '';
  frame.currentValue = '';
  if ((frame.words
    .length
    === 0)
    && frame.ignoredLeadingWords
      .has(word.value,)) {
    frame.pendingPipe = false;
    return;
  }
  if (frame.words
    .length
    === 0) {
    frame.commandPiped = frame.pendingPipe;
    frame.pendingPipe = false;
  }
  frame.words
    .push(word,);
}

/**
 Ends the command being read and appends it when it holds a word.

 @param frame - frame whose command is finished

 @param commands - commands collected so far

 @param pipeNext - whether the next command receives a pipeline

 @example
 ```ts
 finishScriptCommand({ frame, commands: [], pipeNext: false });
 ```
 */
function finishScriptCommand({
  frame,
  commands,
  pipeNext,
}: {
  readonly frame: ScriptCommandFrame;
  readonly commands: ScriptCommand[];
  readonly pipeNext: boolean;
},): void {
  finishScriptWord({ frame, },);
  if (frame.words
    .length
    > 0) {
    /**
     Offset where the finished command starts.
     */
    const offset = frame.words[0]
      ?.offset
      ?? 0;
    commands.push({
      words: frame.words,
      offset,
      pipedFromPrevious: frame.commandPiped,
    },);
  }
  frame.words = [];
  frame.commandPiped = false;
  frame.pendingPipe = pipeNext;
}

//endregion Frames

export {
  appendToFrameWord,
  finishScriptCommand,
  finishScriptWord,
  freshScriptCommandFrame,
  NO_LEADING_WORDS_DISCARDED,
};
export type {
  ScriptCommandFrame,
  ScriptQuote,
};
