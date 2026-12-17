/**
 Shared guardrail helper for here-documents written in a shell command.

 The text of a here-document ends at the first line that equals its end word,
 and the shell runs every line after it.
 A text that holds that word itself therefore turns the rest of the text into commands.
 On 2026-12-16 an agent wrote test lines this way and one of them was
 `git push -f origin main --tags`, which ran.

 @module
 */

import { analyzeShellCommand, } from './analyzer.ts';
import { shellScriptPayloads, } from './shell-script-payloads.ts';

//region Constants

/**
 Refusal reason used when a command holds a here-document.

 @example
 ```ts
 return HERE_DOCUMENT_BAN_REASON;
 ```
 */
const HERE_DOCUMENT_BAN_REASON: string = [
  'Blocked: this command holds a here-document (`<<WORD`).',
  'Its text ends at the first line that equals the end word, and the shell runs every line after that as a command,',
  "so a text that holds the word itself runs as commands; that's how an agent once almost destroyed data by accident.",
  'Write the text to a file with the file-writing tool instead of the shell, then name the file:',
  '`git commit --file=<path>`, `gh issue create --body-file <path>`, `python3 <path>`, `node <path>`.',
  'A short text fits in quotes: `git commit --message "subject" --message "body"`.',
  'A here-string (`<<< "text"`) is allowed.',
]
  .join(' ',);

/**
 Characters after which a `#` starts a comment, because a new word starts there.
 */
const CHARACTERS_BEFORE_A_WORD: ReadonlySet<string> = new Set([
  ' ',
  '\t',
  '\n',
  ';',
  '&',
  '|',
  '(',
],);

//endregion Constants

//region Types

/**
 Construct the reader is inside, which decides what the next characters mean.

 `command` is the command itself, `parenthesis` and `backtick` hold commands of their own,
 `doubleQuote` and `parameter` hold text with expansions,
 and `arithmetic` and `arithmeticGroup` hold numbers, where `<<` shifts bits.
 */
type Construct =
  | 'command'
    | 'parenthesis'
    | 'backtick'
    | 'doubleQuote'
    | 'parameter'
    | 'arithmetic'
    | 'arithmeticGroup';

/**
 What one position of the command does to the reader.
 */
type ReaderStep = {
  /**
   How many characters the step reads.
   */
  readonly length: number;
  /**
   Construct the step opens.
   */
  readonly opens?: Construct;
  /**
   Whether the step ends the construct the reader is inside.
   */
  readonly closes?: boolean;
  /**
   Whether the step is the operator of a here-document.
   */
  readonly isHereDocument?: boolean;
};

/**
 Place in a command, with the construct it stands in.
 */
type ReaderPlace = {
  /**
   Whole command being read.
   */
  readonly command: string;
  /**
   Offset of the next character.
   */
  readonly index: number;
  /**
   Innermost construct at that offset.
   */
  readonly construct: Construct;
};

//endregion Types

//region Reading one step

/**
 Step returned where no expansion starts, so the caller reads the character itself.
 */
const NO_EXPANSION: ReaderStep = { length: 0, };

/**
 Counts the characters from an opening quote to its closing one, or to the end of the command.

 @param command - whole command being read

 @param contentStart - offset of the first character inside the quotes

 @param hasEscapes - whether a backslash protects the next character, as in `$'...'`

 @returns offset just past the closing quote

 @example
 ```ts
 endOfSingleQuotes({ command: "'a' b", contentStart: 1, hasEscapes: false }); // 3
 ```
 */
function endOfSingleQuotes({
  command,
  contentStart,
  hasEscapes,
}: {
  readonly command: string;
  readonly contentStart: number;
  readonly hasEscapes: boolean;
},): number {
  for (let index = contentStart; index < command.length; index += 1) {
    if (command[index] === "'")
      return index + 1;
    if (hasEscapes && (command[index] === '\\'))
      index += 1;
  }
  return command.length;
}

/**
 Reads an expansion, which means the same inside and outside double quotes.

 @param place - place in the command

 @returns the step an expansion makes, or {@link NO_EXPANSION} when none starts here

 @example
 ```ts
 expansionStep({ command: '$(date)', index: 0, construct: 'doubleQuote' }); // { length: 2, opens: 'parenthesis' }
 ```
 */
function expansionStep(place: ReaderPlace,): ReaderStep {
  /**
   Parts of the place, read by every branch.
   */
  const {
    command,
    index,
    construct,
  } = place;
  if (command.startsWith(
    '$((',
    index,
  ))
    return {
      length: 3,
      opens: 'arithmetic',
    };
  if (command.startsWith(
    '$(',
    index,
  ))
    return {
      length: 2,
      opens: 'parenthesis',
    };
  if (command.startsWith(
    '${',
    index,
  ))
    return {
      length: 2,
      opens: 'parameter',
    };
  if (command[index] === '`') {
    return (construct === 'backtick')
      ? {
        length: 1,
        closes: true,
      }
      : {
        length: 1,
        opens: 'backtick',
      };
  }
  return NO_EXPANSION;
}

/**
 Reads one step where commands stand: the command itself, parentheses and backticks.

 @param place - place in the command

 @returns the step these characters make

 @example
 ```ts
 commandStep({ command: 'cat <<EOF', index: 4, construct: 'command' }); // { length: 2, isHereDocument: true }
 ```
 */
function commandStep(place: ReaderPlace,): ReaderStep {
  /**
   Parts of the place, read by every branch.
   */
  const {
    command,
    index,
    construct,
  } = place;
  if (command.startsWith(
    '<<<',
    index,
  ))
    return { length: 3, };
  if (command.startsWith(
    '<<',
    index,
  ))
    return {
      length: 2,
      isHereDocument: true,
    };
  if (command.startsWith(
    "$'",
    index,
  )) {
    return {
      length: endOfSingleQuotes({
        command,
        contentStart: index + 2,
        hasEscapes: true,
      },) - index,
    };
  }
  if (command[index] === "'") {
    return {
      length: endOfSingleQuotes({
        command,
        contentStart: index + 1,
        hasEscapes: false,
      },) - index,
    };
  }
  if (command.startsWith(
    '((',
    index,
  ))
    return {
      length: 2,
      opens: 'arithmetic',
    };
  if (command[index] === '(')
    return {
      length: 1,
      opens: 'parenthesis',
    };
  if (command[index] === ')')
    return {
      length: 1,
      closes: construct === 'parenthesis',
    };
  if ((command[index] === '#') && ((index === 0) || CHARACTERS_BEFORE_A_WORD.has(command[index - 1] ?? '',))) {
    /**
     End of the comment's line, or -1 when the command ends with the comment.
     */
    const lineEnd = command.indexOf(
      '\n',
      index,
    );
    return { length: ((lineEnd === (-1)) ? command.length : lineEnd) - index, };
  }
  return { length: 1, };
}

/**
 Reads one step inside arithmetic, where parentheses group numbers.

 @param place - place in the command

 @returns the step these characters make

 @example
 ```ts
 arithmeticStep({ command: '$((1<<2))', index: 4, construct: 'arithmetic' }); // { length: 1 }
 ```
 */
function arithmeticStep(place: ReaderPlace,): ReaderStep {
  /**
   Parts of the place, read by every branch.
   */
  const {
    command,
    index,
    construct,
  } = place;
  if (command[index] === '(')
    return {
      length: 1,
      opens: 'arithmeticGroup',
    };
  if ((construct === 'arithmeticGroup') && (command[index] === ')'))
    return {
      length: 1,
      closes: true,
    };
  if ((construct === 'arithmetic') && command.startsWith(
    '))',
    index,
  ))
    return {
      length: 2,
      closes: true,
    };
  return { length: 1, };
}

/**
 Reads one step of a command, whatever construct the reader is inside.

 @param place - place in the command

 @returns the step these characters make

 @example
 ```ts
 readerStep({ command: 'echo hi', index: 0, construct: 'command' }); // { length: 1 }
 ```
 */
function readerStep(place: ReaderPlace,): ReaderStep {
  /**
   Parts of the place, read by every branch.
   */
  const {
    command,
    index,
    construct,
  } = place;
  if (command[index] === '\\')
    return { length: 2, };

  /**
   Expansion that starts here, if any.
   */
  const expansion = expansionStep(place,);
  if (expansion !== NO_EXPANSION)
    return expansion;

  if (command[index] === '"') {
    return (construct === 'doubleQuote')
      ? {
        length: 1,
        closes: true,
      }
      : {
        length: 1,
        opens: 'doubleQuote',
      };
  }
  if (construct === 'doubleQuote')
    return { length: 1, };
  if (construct === 'parameter')
    return {
      length: 1,
      closes: command[index] === '}',
    };
  if ((construct === 'arithmetic') || (construct === 'arithmeticGroup'))
    return arithmeticStep(place,);
  return commandStep(place,);
}

//endregion Reading one step

//region Predicates

/**
 Reads a command as text, so a command the parser rejects is read too.

 @param command - shell command from agent harness Bash tool input

 @returns whether a here-document operator stands where a command stands

 @example
 ```ts
 textOpensHereDocument('cat <<EOF'); // true
 textOpensHereDocument('echo "<<EOF"'); // false
 ```
 */
function textOpensHereDocument(command: string,): boolean {
  /**
   Constructs the reader is inside, outermost first.
   */
  const constructs: Construct[] = ['command',];
  for (let index = 0; index < command.length;) {
    /**
     What the characters here do.
     */
    const step = readerStep({
      command,
      index,
      construct: constructs.at(-1,) ?? 'command',
    },);
    if (step.isHereDocument === true)
      return true;
    if (step.closes === true)
      constructs.pop();
    if (step.opens !== undefined)
      constructs.push(step.opens,);
    index += step.length;
  }
  return false;
}

/**
 Checks whether a shell command holds a here-document.

 The text is read first, because a command the parser rejects can still run up to the line bash stops at.
 The parser then names the scripts the command hands to another shell, as in `bash -c '...'`,
 and each of those is read the same way.

 @param command - shell command from agent harness Bash tool input

 @returns whether the command, or a script inside it, holds a here-document

 @example
 ```ts
 holdsHereDocument("cat > notes.txt <<'EOF'\nhello\nEOF"); // true
 holdsHereDocument('cat <<< "hello"'); // false
 ```
 */
function holdsHereDocument(command: string,): boolean {
  if (textOpensHereDocument(command,))
    return true;
  /**
   Parsed shell command analysis, which names every command the text runs.
   */
  const analysis = analyzeShellCommand(command,);
  return analysis.commands
    .some(function scriptForAnotherShellHoldsOne(info,): boolean {
      return shellScriptPayloads({
        words: [
          info.name,
          ...info.args,
        ],
      },)
        .some(holdsHereDocument,);
    },);
}

//endregion Predicates

export {
  HERE_DOCUMENT_BAN_REASON,
  holdsHereDocument,
};
