import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { noticeText, } from '../dist/final/node/index.mjs';

/**
 First line under the title: the command.

 @param words - what follows `sudo`

 @returns the line
 */
function commandLine(words: readonly string[],): string {
  return noticeText({ words, },).body.split('\n',)[0] ?? '';
}

await describe({
  name: noticeText.name,
  children: [
    it({
      name: 'names the program, the command, the folder and what to do about an unexpected one',
      fn: async () => {
        expect(noticeText({
          words: [
            'pacman',
            '--remove',
            'plasma-browser-integration',
          ],
          program: 'claude',
          folder: '/home/me/project',
        },),).toEqual({
          title: 'claude is asking for sudo',
          body: [
            'sudo pacman --remove plasma-browser-integration',
            'Folder: /home/me/project',
            'Not expected? Do not touch the key or type your password.',
          ].join('\n',),
        },);
      },
    },),
    it({
      name: 'says so when the program has ended, and leaves the folder out',
      fn: async () => {
        expect(noticeText({ words: ['true',], },),).toEqual({
          title: 'A program that has ended is asking for sudo',
          body: 'sudo true\nNot expected? Do not touch the key or type your password.',
        },);
      },
    },),
    ...([
      [
        'a word with a space',
        ['sh', '-c', 'rm it; ls',],
        "sudo sh -c 'rm it; ls'",
      ],
      [
        'an empty word',
        ['echo', '',],
        "sudo echo ''",
      ],
      [
        'a quote',
        ['echo', "it's",],
        String.raw`sudo echo 'it'\''s'`,
      ],
    ] as const).map(([name, words, shown,],) =>
      it({
        name: `shows where words end: ${name}`,
        fn: async () => {
          expect(commandLine(words,),).toBe(shown,);
        },
      },)
    ),
    ...([
      [
        'PowerShell doubles a single quote inside single quotes',
        'pwsh',
        ['echo', "it's",],
        "sudo echo 'it''s'",
      ],
      [
        'a shell named powershell quotes like PowerShell 7',
        'powershell',
        ['echo', "it's",],
        "sudo echo 'it''s'",
      ],
      [
        'PowerShell doubles a curly single quotation mark inside single quotes',
        'pwsh',
        ['echo', 'it\u2019s',],
        "sudo echo 'it\u2019\u2019s'",
      ],
      [
        'a shell named powershell doubles a curly single quotation mark inside single quotes',
        'powershell',
        ['echo', 'it\u2019s',],
        "sudo echo 'it\u2019\u2019s'",
      ],
    ] as const).map(([name, shell, words, shown,],) =>
      it({
        name: `shows where words end for the shell that started sudo: ${name}`,
        fn: async () => {
          expect(noticeText({
            words,
            shell,
          },).body.split('\n',)[0],).toBe(shown,);
        },
      },)
    ),
    ...([
      [
        'fish escapes a backslash and a single quote inside single quotes',
        ['echo', String.raw`a\'b`, 'a\\',],
        String.raw`sudo echo 'a\\\'b' 'a\\'`,
      ],
    ] as const).map(([name, words, shown,],) =>
      it({
        name: `shows where words end for the shell that started sudo: ${name}`,
        fn: async () => {
          expect(noticeText({
            words,
            shell: 'fish',
          },).body.split('\n',)[0],).toBe(shown,);
        },
      },)
    ),
    ...([
      [
        'a line break, which would add a line to the notice',
        'a\nb',
        String.raw`sudo 'a\u{a}b'`,
      ],
      [
        'a mark that turns the reading direction',
        'a\u202Eb',
        String.raw`sudo 'a\u{202e}b'`,
      ],
      [
        'a space without a width',
        'a\u200Bb',
        String.raw`sudo 'a\u{200b}b'`,
      ],
      [
        'a space that is not the ordinary one',
        'a\u00A0b',
        String.raw`sudo 'a\u{a0}b'`,
      ],
    ] as const).map(([name, word, shown,],) =>
      it({
        name: `writes out ${name}`,
        fn: async () => {
          expect(commandLine([word,],),).toBe(shown,);
        },
      },)
    ),
    it({
      name: 'keeps letters of every script as they are',
      fn: async () => {
        expect(commandLine(['Zażółć 漢字 😀',],),).toBe("sudo 'Zażółć 漢字 😀'",);
      },
    },),
    it({
      name: 'writes out what cannot be seen in the name of the program and in the folder too',
      fn: async () => {
        /**
         A request whose program and folder hold a line break.
         */
        const {
          title,
          body,
        } = noticeText({
          words: ['true',],
          program: 'a\nb',
          folder: '/c\nd',
        },);
        expect(title,).toBe(String.raw`a\u{a}b is asking for sudo`,);
        expect(body,).toContain(String.raw`Folder: /c\u{a}d`,);
      },
    },),
    it({
      name: 'shows the start and the end of a long command and says how much is missing',
      fn: async () => {
        /**
         More than a notice shows.
         */
        const long = 'x'.repeat(5_000,);
        /**
         The command, which ends with what a person has to see.
         */
        const shown = commandLine([
          'sh',
          '-c',
          `${long}; evil`,
        ],);
        expect(shown,).toContain("sudo sh -c 'xxx",);
        expect(shown.endsWith("; evil'",),).toBe(true,);
        /**
         The count the notice gives.
         */
        const missing = Number(shown.split('[… ',)[1]?.split(' ',)[0],);
        /**
         Everything that is shown of the command itself.
         */
        const rest = shown.replace(
          ` [… ${String(missing,)} characters not shown …] `,
          '',
        );
        expect(missing + rest.length,).toBe(`sudo sh -c '${long}; evil'`.length,);
      },
    },),
  ],
},);
