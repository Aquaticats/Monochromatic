import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { shellQuote, } from '../dist/final/node/shell-quote.mjs';
import {
  NOT_ONE_OF_THE_SHELLS,
  shellNameOfPerson,
  shellNameOfProgram,
} from '../dist/final/node/shell-of-the-person.mjs';
import { ADVERSARIAL, } from './fixture.shell-quote-adversarial.ts';

/**
 Shell the word is quoted for, taken from the parameter of the quoting function.
 */
type ShellName = Parameters<typeof shellQuote>[0]['shell'];

/**
 The four real shells the quoting is written for.
 */
const SHELLS: readonly ShellName[] = ['bash', 'fish', 'pwsh', 'zsh',];

await describe({
  name: shellQuote.name,
  children: [
    it({
      name: 'prints a value of safe characters as it is for bash, zsh and fish, quotes it for PowerShell 7, and prints an empty value as two quotes for every shell',
      fn: async () => {
        for (const shell of SHELLS) {
          expect(shellQuote({ value: '', shell, },),).toBe('\'\'',);
          if (shell === 'pwsh') {
            expect(shellQuote({ value: 'fr-par-fr1', shell, },),).toBe('\'fr-par-fr1\'',);
            expect(shellQuote({ value: '/run/wg-quicker/interface-0123.json', shell, },),).toBe('\'/run/wg-quicker/interface-0123.json\'',);
            continue;
          }
          expect(shellQuote({ value: 'fr-par-fr1', shell, },),).toBe('fr-par-fr1',);
          expect(shellQuote({ value: '/run/wg-quicker/interface-0123.json', shell, },),).toBe('/run/wg-quicker/interface-0123.json',);
        }
      },
    },),
    it({
      name: 'quotes PowerShell 7 with the doubled single-quote characters it ends a single-quoted text at, never as a bare word',
      fn: async () => {
        expect(shellQuote({ value: 'plain', shell: 'pwsh', },),).toBe('\'plain\'',);
        expect(shellQuote({ value: 'a@b', shell: 'pwsh', },),).toBe('\'a@b\'',);
        expect(shellQuote({ value: `it's`, shell: 'pwsh', },),).toBe('\'it\'\'s\'',);
        expect(shellQuote({ value: 'a\u2018b\u2019c\u201Ad\u201Be', shell: 'pwsh', },),)
          .toBe('\'a\u2018\u2018b\u2019\u2019c\u201A\u201Ad\u201B\u201Be\'',);
      },
    },),
    it({
      name: 'quotes fish inside single quotes with only a backslash and a single quote escaped',
      fn: async () => {
        expect(shellQuote({ value: `it's`, shell: 'fish', },),).toBe(String.raw`'it\'s'`);
        expect(shellQuote({ value: 'trailing\\', shell: 'fish', },),).toBe(String.raw`'trailing\\'`);
      },
    },),
    it({
      name: 'writes a control character with the escapes of the shell, so no printed line holds a control character or a line break',
      fn: async () => {
        expect(shellQuote({ value: 'a\nb', shell: 'bash', },),).toBe(String.raw`$'a\nb'`);
        expect(shellQuote({ value: 'a\nb', shell: 'zsh', },),).toBe(String.raw`$'a\nb'`);
        expect(shellQuote({ value: 'a\nb', shell: 'fish', },),).toBe(String.raw`'a'\x0a'b'`);
        expect(shellQuote({ value: 'a\nb', shell: 'pwsh', },),).toBe('"a`nb"');
        for (const value of ADVERSARIAL) {
          for (const shell of SHELLS) {
            /**
             What is printed for the value in this shell.
             */
            const printed = shellQuote({ value, shell, },);
            expect(Array.from(printed,).some((character,) => {
              /**
               Code point of the character.
               */
              const code = character.codePointAt(0,) ?? 0;
              return (code < 0x20) || ((code >= 0x7F) && (code <= 0x9F));
            },),).toBe(false,);
          }
        }
      },
    },),
    it({
      name: 'refuses a NUL character, which no shell argument can hold',
      fn: async () => {
        for (const shell of SHELLS) {
          expect(() => shellQuote({ value: 'a\0b', shell, },),).toThrow('NUL',);
        }
      },
    },),
  ],
},);

await describe({
  name: '',
  children: [
    describe({
      name: shellNameOfProgram.name,
      children: [
        it({
          name: 'names each of the four shells from a program name or a path, and nothing for another program',
          fn: async () => {
            expect(shellNameOfProgram({ name: 'bash', },),).toBe('bash',);
            expect(shellNameOfProgram({ name: '/usr/bin/zsh', },),).toBe('zsh',);
            expect(shellNameOfProgram({ name: '/usr/bin/fish', },),).toBe('fish',);
            expect(shellNameOfProgram({ name: String.raw`C:\Program Files\PowerShell\7\pwsh.exe`, },),).toBe('pwsh',);
            expect(shellNameOfProgram({ name: 'node', },),).toBe(NOT_ONE_OF_THE_SHELLS,);
            expect(shellNameOfProgram({ name: 'powershell.exe', },),).toBe(NOT_ONE_OF_THE_SHELLS,);
          },
        },),
      ],
    }),
    describe({
      name: shellNameOfPerson.name,
      children: [
        it({
          name: 'takes the nearest ancestor process that is one of the four shells, over the SHELL variable',
          fn: async () => {
            expect(shellNameOfPerson({ ancestorNames: ['sudo', 'fish', 'bash',], shellVariable: '/bin/zsh', },),).toBe('fish',);
            expect(shellNameOfPerson({ ancestorNames: ['pants', 'node',], shellVariable: '/usr/bin/pwsh', },),).toBe('pwsh',);
          },
        },),
        it({
          name: 'falls back to the POSIX spelling when no shell is found, including for a shell that is not PowerShell 7',
          fn: async () => {
            expect(shellNameOfPerson({ ancestorNames: [], shellVariable: '/bin/sh', },),).toBe('bash',);
            expect(shellNameOfPerson({ ancestorNames: ['powershell.exe',], },),).toBe('bash',);
          },
        },),
      ],
    }),
  ],
},);
