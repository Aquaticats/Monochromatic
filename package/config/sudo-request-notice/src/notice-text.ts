/**
 The words of the notice.

 A program chooses the words of its request, so they are shown in a form that hides nothing: every character that
 would be invisible or would reorder the line is written out, and a command that is cut says so.

 @module
 */

import {
  shellQuoteForShell,
  type ShellName,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

import type {
  Shell,
  SudoRequest,
} from './read-sudo-request.ts';

/**
 Characters of a command shown from its start when it is too long, about four lines of a Plasma notification.
 */
const SHOWN_FROM_THE_START = 200;

/**
 Characters of such a command shown from its end, where a second command would be added.
 */
const SHOWN_FROM_THE_END = 100;

/**
 A word a shell reads as it stands.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one character class over a whole word, matched in one pass
const PLAIN_WORD = /^[\w%+,./:=@-]+$/u;

/**
 Characters without a shape of their own: controls, line breaks, marks that turn the reading direction, and every
 space but the ordinary one.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- Unicode's own classes of characters exist in patterns alone
const WITHOUT_A_SHAPE = /[\p{C}\p{Zl}\p{Zp}]|(?! )\p{Zs}/gu;

/**
 Base in which Unicode numbers its characters.
 */
const HEXADECIMAL = 16;

/**
 Writes out what cannot be seen.

 @param text - text some program chose

 @returns the text with each such character as its number, such as `\u{202e}`
 */
function visible(text: string,): string {
  return text.replaceAll(
    WITHOUT_A_SHAPE,
    function writeOut(character,): string {
      /**
       Number of the character.
       */
      const number = character.codePointAt(0,) ?? 0;
      return `\\u{${number.toString(HEXADECIMAL,)}}`;
    },
  );
}

/**
 Names the shell the shared quoting knows for a shell that started sudo.

 @param shell - the shell that started sudo; none when it is unknown

 @returns the shell name the shared quoting uses, POSIX for sh, dash and an unknown shell
 */
function quotingShellOf(shell?: Shell,): ShellName {
  if ((shell === 'pwsh') || (shell === 'powershell'))
    return 'pwsh';
  if (shell === 'fish')
    return 'fish';
  if (shell === 'zsh')
    return 'zsh';
  return 'bash';
}

/**
 Writes one word the way the shell that started sudo would read it, so that where a word ends can be seen.

 @param word - one argument of a command

 @param shell - the shell that started sudo; none when it is unknown, quoted as a POSIX shell

 @returns the word, in quotes when it needs them

 @throws ShellArgumentError when the word holds a NUL character, which no process argument can hold
 */
function quoted({
  word,
  shell,
}: {
  readonly word: string;
  readonly shell?: Shell;
},): string {
  if (PLAIN_WORD.test(word,))
    return word;
  return shellQuoteForShell({
    value: word,
    shell: quotingShellOf(shell,),
  },);
}

/**
 Cuts a command that is too long in its middle, and says how much is missing.

 @param command - the command

 @returns the command, or its start and its end
 */
function cut(command: string,): string {
  /**
   Whole characters, so that none is cut in half.
   */
  const characters = Array.from(command,);
  /**
   How many do not fit.
   */
  const missing = characters.length - SHOWN_FROM_THE_START
    - SHOWN_FROM_THE_END;
  if (missing <= 0)
    return command;
  /**
   What is shown of its start.
   */
  const start = characters
    .slice(
    0,
    SHOWN_FROM_THE_START,
    )
    .join('',);
  /**
   What is shown of its end.
   */
  const end = characters
    .slice(-SHOWN_FROM_THE_END,)
    .join('',);
  return `${start} [… ${String(missing,)} characters not shown …] ${end}`;
}

/**
 Words the notice of one request.

 @param words - what sudo was asked to run

 @param program - who asks

 @param folder - where the request comes from

 @param shell - the shell that started sudo, whose quoting the command follows

 @returns the bold line and the text under it, both plain text

 @throws ShellArgumentError when a word holds a NUL character, which no process argument can hold

 @example
 ```ts
 noticeText({ words: ['pacman', '--sync', 'vim',], program: 'claude', folder: '/home/me', },);
 // { title: 'claude is asking for sudo', body: 'sudo pacman --sync vim\nFolder: /home/me\n…', }
 ```
 */
export function noticeText({
  words,
  program,
  folder,
  shell,
}: SudoRequest,): {
  readonly title: string;
  readonly body: string;
} {
  /**
   The command as it would be typed.
   */
  const command = [
    'sudo',
    ...words.map(function quoteWord(word,): string {
      return quoted({
        word,
        ...(shell === undefined ? {} : { shell, }),
      },);
    },),
  ]
    .join(' ',);
  /**
   One line for each thing said about the request.
   */
  const lines = [
    cut(visible(command,),),
    ...(folder === undefined ? [] : [`Folder: ${visible(folder,)}`,]),
    'Not expected? Do not touch the key or type your password.',
  ];
  return {
    title: `${program === undefined ? 'A program that has ended' : visible(program,)} is asking for sudo`,
    body: lines.join('\n',),
  };
}
