/**
 Reads a shell command for the interactive editors that would wait for ever under this tool.

 The `bash` tool gives a command the null device as its standard input and a socket as its standard error.
 Once an interactive editor's input has ended it reads its standard error instead,
 and nothing ever writes there, so the call never ends:
 one such call stood for seven hours and thirty-six minutes on 2026-12-08
 (`package/pi-shared/subagent-driver/README.md`,
 "What a tool's `bash` command gets as its standard input").
 So a command that starts one of the editors measured in that state is refused,
 and the refusal says what to use instead.
 The editors were measured on 2026-12-09 through Pi's own `bash` tool,
 and the package README's table says what each name did.

 The command is read through the shared shell analysis,
 never by a search for a word:
 `echo vim` and `git commit -m "fix the vim mode"` name no command,
 while `cd d && vim x`, `X=1 vim x` and `bash -c 'vim x'` all reach an editor in command position.

 @module
 */

import {
  analyzeShellCommand,
  rawCommandWordRuns,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import { unwrapWrappers, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/command-wrapper-words.ts';
import { lastPathSegment, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/executable-path-words.ts';
import {
  shellScriptPayloads,
  wordLaunchesShellScript,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/shell-script-payloads.ts';

//region Constants

/**
 Editor programs whose start under this tool was measured to wait for ever, measured on 2026-12-09.

 `vim` answers to `ex`, `view`, `vimdiff`, `rvim`, `edit`, `rview` and `vedit` on this machine,
 `vi` is a script that starts the same program,
 and `vimtutor` is a script that starts it on a copy of the tutor file.
 The other editors this machine installs were measured in the same state and end by themselves,
 so `nano` and `helix` are not refused: the rule is for the state, not against a program.
 What each name did is the package README's table.

 @example
 ```typescript
 EDITOR_PROGRAM_NAMES.has('nvim'); // true
 EDITOR_PROGRAM_NAMES.has('nano'); // false
 ```
 */
const EDITOR_PROGRAM_NAMES: ReadonlySet<string> = new Set([
  'edit',
  'ex',
  'nvim',
  'rview',
  'rvim',
  'vedit',
  'vi',
  'view',
  'vim',
  'vimdiff',
  'vimtutor',
],);

/**
 Shell words that stand in front of a command in the runs of words an unparsable command is read as.

 The raw reader keeps `if`, `while`, `do` and `!` as words of the run they open,
 so those words are dropped before the program word is read.

 @example
 ```typescript
 dropShellWordsBeforeCommand(['until', '!', 'vim', 'x']); // ['vim', 'x']
 ```
 */
const SHELL_WORDS_BEFORE_A_COMMAND: ReadonlySet<string> = new Set([
  '!',
  'do',
  'elif',
  'else',
  'if',
  'then',
  'until',
  'while',
],);

/**
 Characters that stand on either side of a redirection and keep its `&` in the same word.

 @example
 ```typescript
 REDIRECTION_CHARACTERS.has('>'); // true
 ```
 */
const REDIRECTION_CHARACTERS: ReadonlySet<string> = new Set([
  '<',
  '>',
],);

/**
 Sentinel returned when one word names no editor this guard refuses.

 The repository models absence with a sentinel rather than a nullish union.

 @example
 ```typescript
 editorNameOf('echo') === NO_EDITOR; // true
 ```
 */
const NO_EDITOR: unique symbol = Symbol('word names no editor this guard refuses',);

/**
 Sentinel returned when one run of raw shell words holds no word it would run as a program.

 @example
 ```typescript
 const program = programWordOfRun([]); // NO_PROGRAM_WORD
 ```
 */
const NO_PROGRAM_WORD: unique symbol = Symbol('a run of raw shell words began no command',);

//endregion Constants

//region Program word reads

/**
 Drops the shell words that stand in front of the command a run of raw words holds.

 @param words - words of one run, as the raw reader reports them

 @returns the run's words from the first one that can name a program

 @example
 ```typescript
 dropShellWordsBeforeCommand(['if', 'vim', 'x']); // ['vim', 'x']
 ```
 */
function dropShellWordsBeforeCommand(words: readonly string[],): readonly string[] {
  /**
   Position of the first word that can name a program.
   */
  const programIndex = words
    .findIndex(function wordNamesAProgram(word,): boolean {
      return !SHELL_WORDS_BEFORE_A_COMMAND.has(word,);
    },);
  return (programIndex === (-1))
    ? []
    : words.slice(programIndex,);
}

/**
 Finds the first redirection operator in one raw word.

 @param word - word from a run of raw words

 @returns offset of the first `<` or `>`, or -1 when the word holds no operator

 @example
 ```typescript
 redirectOperatorAt('2>/dev/null'); // 1
 ```
 */
function redirectOperatorAt(word: string,): number {
  for (let offset = 0; offset < word.length; offset += 1) {
    /**
     Character at the current offset.
     */
    const character = word[offset];
    if ((character !== undefined) && REDIRECTION_CHARACTERS.has(character,))
      return offset;
  }
  return -1;
}

/**
 Checks whether one raw word spells nothing but digits, which a redirection writes before its operator.

 @param word - text before a redirection operator

 @returns whether the text is a file descriptor number

 @example
 ```typescript
 isFileDescriptorNumber('2'); // true
 ```
 */
function isFileDescriptorNumber(word: string,): boolean {
  for (const character of word) {
    if ((character < '0')
      || (character > '9'))
      return false;
  }
  return word.length > 0;
}

/**
 Checks whether one raw word holds only the characters a redirection operator owns.

 @param word - text from a redirection operator to the end of its word

 @returns whether the text names no target of its own

 @example
 ```typescript
 isRedirectionOperatorText('>>'); // true
 isRedirectionOperatorText('>/dev/null'); // false
 ```
 */
function isRedirectionOperatorText(word: string,): boolean {
  for (const character of word) {
    if ((character !== '<')
      && (character !== '>'))
      return false;
  }
  return word.length > 0;
}

/**
 Reads the word one run of raw words would run as its program, stepping over the redirections in front of it.

 A redirection may stand before the program or be attached to it,
 so `2>/dev/null vim x` and `vim</dev/null x` would otherwise read the redirection as the program.
 A bare operator takes the word after it as its target, so that word is stepped over too.
 A redirection that names a descriptor (`>&2`) or already carries its target (`&>/dev/null`)
 hangs on its own word and hides nothing.

 @param words - words of one run of raw words, after the shell words before its command are dropped

 @returns the word the run would run as its program, or {@link NO_PROGRAM_WORD} when it holds none

 @example
 ```typescript
 programWordOfRun(['>/dev/null', 'vim', 'x']); // 'vim'
 ```
 */
function programWordOfRun(words: readonly string[],): string | typeof NO_PROGRAM_WORD {
  return (function readProgramWord(): string | typeof NO_PROGRAM_WORD {
    /**
     Position of the word being read.
     */
    let index = 0;
    while (index < words.length) {
      /**
       Word being read, then counted as read.
       */
      const word = words[index];
      index += 1;
      if (word === undefined)
        return NO_PROGRAM_WORD;

      /**
       Offset of the redirection operator, or -1 when the word carries none.
       */
      const operatorAt = redirectOperatorAt(word,);
      if (operatorAt === (-1))
        return word;

      /**
       Word text before the operator, with the `&` of `&>file` read as part of the redirection.
       */
      const operatorPrefix = word.slice(
        0,
        operatorAt,
      );
      /**
       Word text before the operator, once a leading `&` is read as part of the redirection.
       */
      const beforeOperator = operatorPrefix.startsWith('&',)
        ? operatorPrefix.slice(1,)
        : operatorPrefix;
      if ((beforeOperator !== '')
        && (!isFileDescriptorNumber(beforeOperator,)))
        return beforeOperator;

      if (isRedirectionOperatorText(
        word.slice(operatorAt,),
      ))
        index += 1;
    }
    return NO_PROGRAM_WORD;
  })();
}

/**
 Reads the editor one program word names, whatever path spells it.

 A name the shell looks up is the system's program of that name, so it is read as that program.
 An absolute path is read by its last segment too: `/usr/bin/vim` is the editor itself.
 A relative path is not: `./view`, `bin/edit` and `tools/vi` are a project's own programs,
 which start no editor by carrying an editor's name,
 so they name no editor this guard refuses.

 @param word - word a command would run as its program

 @returns the editor's name, or {@link NO_EDITOR} when the word names no editor this guard refuses

 @example
 ```typescript
 editorNameOf('/usr/bin/vim'); // 'vim'
 editorNameOf('tools/vi'); // NO_EDITOR, a project's own program
 editorNameOf('echo'); // NO_EDITOR
 ```
 */
function editorNameOf(word: string,): string | typeof NO_EDITOR {
  /**
   Last path segment of the word, which is the name the shell would look up.
   */
  const name = lastPathSegment(word,);
  if (!EDITOR_PROGRAM_NAMES.has(name,))
    return NO_EDITOR;
  /**
   Whether the word spells a path rather than a name looked up on the search path.
   */
  const spellsAPath = word !== name;
  if (spellsAPath && (!word.startsWith('/',)))
    return NO_EDITOR;
  return name;
}

/**
 Joins the editor names a refusal names into one list.

 One name stands alone.
 Two are joined by `and`, and three or more by commas and a final `and`,
 because a sentence that reads `` `nvim`, `ex`, and a call `` misstates which editors it names.

 @param editors - editor names the command starts, in source order

 @returns the names, each in backticks, as the refusal's sentence spells them

 @example
 ```typescript
 namedEditorList({ editors: ['nvim'] }); // '`nvim`'
 namedEditorList({ editors: ['nvim', 'ex'] }); // '`nvim` and `ex`'
 namedEditorList({ editors: ['vim', 'ex', 'view'] }); // '`vim`, `ex` and `view`'
 ```
 */
function namedEditorList({ editors, }: { readonly editors: readonly string[]; },): string {
  return (function joinNames(): string {
    /**
     Names joined so far.
     */
    let joined = '';
    for (const [index, editor,] of editors.entries()) {
      /**
       The editor's name in backticks, as the sentence spells it.
       */
      const name = `\`${editor}\``;
      if (index === 0) {
        joined = name;
        continue;
      }
      joined = ((index === (editors.length - 1))
        ? `${joined} and ${name}`
        : `${joined}, ${name}`);
    }
    return joined;
  })();
}

//endregion Program word reads

//region Command reads

/**
 Records the editor a command word list runs, and queues the command lines it hands to a shell.

 Only the program word hands a script to a shell,
 so `printf bash -c vim` prints text and hands over no script.

 @param words - program word followed by its arguments

 @param found - editor names collected so far, appended to

 @param pending - command lines still to read as shell source, appended to

 @example
 ```typescript
 collectEditorsOfWords({ words: ['env', 'vim', 'x'], found, pending });
 ```
 */
function collectEditorsOfWords({
  words,
  found,
  pending,
}: {
  readonly words: readonly string[];
  readonly found: string[];
  readonly pending: string[];
},): void {
  /**
   Innermost program words, with every wrapper layer the command line spelled stripped.
   */
  const wrapped = unwrapWrappers({ words, },);
  /**
   Word the command line would run as its program, or {@link NO_PROGRAM_WORD}.
   */
  const program = programWordOfRun(wrapped.words,);
  if (program !== NO_PROGRAM_WORD) {
    /**
     Editor the program word names, or {@link NO_EDITOR} when it names no editor.
     */
    const editor = editorNameOf(program,);
    if (editor !== NO_EDITOR)
      found.push(editor,);
  }
  pending.push(
    ...wrapped.payloads,
    ...(wordLaunchesShellScript((typeof program) === 'string'
      ? program
      : '')
      ? shellScriptPayloads({ words: wrapped.words, },)
      : []),
  );
}

/**
 Reads every command line still pending as raw words, recording the editors it reaches.

 A command the parser rejects is read this way instead of answering "no",
 because the visible text is the only evidence such a command carries.
 The walk is a work list rather than recursion,
 because each command line a wrapper joins is itself a command line that may carry wrappers again.

 @param pending - command lines to read, the last one first

 @param found - editor names collected so far, appended to

 @example
 ```typescript
 readRawCommandLines({ pending: ['vim x "'], found: [] }); // found holds 'vim'
 ```
 */
function readRawCommandLines({
  pending,
  found,
}: {
  readonly pending: string[];
  readonly found: string[];
},): void {
  /**
   Command lines already read, so a wrapper repeating its own text ends the walk.
   */
  const read = new Set<string>();

  while (pending.length > 0) {
    /**
     Command line popped from the work list.
     */
    const current = pending.pop();
    if (current === undefined)
      break;
    if (read.has(current,))
      continue;
    read.add(current,);

    for (const words of rawCommandWordRuns({ source: current, },)) {
      collectEditorsOfWords({
        words: dropShellWordsBeforeCommand(words,),
        found,
        pending,
      },);
    }
  }
}

/**
 Reads a shell command for the editors whose start under this tool would wait for ever.

 The command is read through the shared shell analysis,
 so quoting, assignments, separators, pipelines, a newline, command substitution and the
 `-c` string of a shell are all read by shell grammar rather than by text.
 Program wrappers are stripped before the program word is read,
 so `env vim x`, `command vim x`, `timeout 5 vim x`, `sudo vim x` and `nice -n 5 vim x` are the same start.
 A here-document body is document text rather than a command, so `cat <<'EOF'` whose body spells `vim x` is not refused.

 @param command - shell command from the `bash` tool input

 @returns the editor names the command starts, in source order and without repeats

 @example
 ```typescript
 editorsACommandStarts('cd d && vim x'); // ['vim']
 editorsACommandStarts('echo vim'); // []
 ```
 */
function editorsACommandStarts(command: string,): readonly string[] {
  /**
   Editor names the command starts, in source order.
   */
  const found: string[] = [];
  /**
   Command lines still to read as shell source, gathered from the parsed commands and their wrappers.
   */
  const pending: string[] = [];
  /**
   Parsed shell command analysis.
   */
  const analysis = analyzeShellCommand(command,);
  if (analysis.parsed) {
    for (const info of analysis.commands) {
      collectEditorsOfWords({
        words: [
          info.name,
          ...info.args,
        ],
        found,
        pending,
      },);
    }
  }
  else {
    pending.push(command,);
  }
  readRawCommandLines({
    pending,
    found,
  },);

  return [...new Set(found,),];
}

//endregion Command reads

//region Refusal

/**
 Builds the refusal for a command that starts an editor which would wait for ever.

 The words name the editor, why the call never ends, and what to use instead:
 the agent's own tools for a file change,
 a program that ends by itself for a scripted change,
 and the command-line or file form of a commit message.
 They are written for the agent that reads them, so they carry no name of this guard's code.

 @param editors - editor names the command starts, as {@link editorsACommandStarts} returns them

 @returns the refusal reason shown to the model and the user

 @example
 ```typescript
 editorThatWaitsRefusal({ editors: ['vim'] });
 ```
 */
function editorThatWaitsRefusal({ editors, }: { readonly editors: readonly string[]; },): string {
  /**
   The editor names the command starts, each in backticks, so the agent sees which program it asked for.
   */
  const named = namedEditorList({ editors, },);
  /**
   Whether the sentence names one editor or several, which its nouns follow.
   */
  const namesOne = editors.length === 1;
  return [
    `Blocked: this command starts ${namesOne
      ? 'the interactive editor'
      : 'the interactive editors'} ${named}, and a call that starts one under this tool never ends.`,
    'The tool gives every command the null device as its standard input, so the editor\'s input has already ended before it reads a key;',
    'an editor that reaches the end of its input reads its standard error instead, the tool never writes a byte there,',
    'so the editor waits for ever, no answer reaches you, and that call stands open until someone ends the run.',
    'An agent has no use for an interactive editor: change files with your own tools.',
    'The `read` tool shows a file\'s lines, the `edit` tool replaces the exact text you name, and the `write` tool writes a whole file.',
    "For a change a command should make, run a program that ends by itself, such as `sed --in-place='' 's/<pattern>/<replacement>/g' <file>`.",
    'To give a commit its message, pass it on the command line (`git commit --message "<message>"`) or from a file (`git commit --file <path>`).',
    `${namesOne
      ? 'Every form of this name is'
      : 'Every form of these names is'} refused, scripted forms included, because a form that ends and one that waits are told apart only by reading that editor\'s own options and commands.`,
  ]
    .join(' ',);
}

//endregion Refusal

export {
  EDITOR_PROGRAM_NAMES,
  editorNameOf,
  editorThatWaitsRefusal,
  editorsACommandStarts,
  NO_EDITOR,
};
