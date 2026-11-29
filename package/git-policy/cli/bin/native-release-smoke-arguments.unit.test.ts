/**
 Controls for how the release smoke command is called: one way in and one only, each naming one path.

 A call that names neither way in, both of them, an unknown option or a bare word is no answer about a build, so the
 command refuses it as a misuse (`NativeReleaseSmokeUsageError`) and not as a refused release. The command line is the
 module under test and not the whole program: importing the program would run its checks against `/w`.
 */
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { commandLine, } from './native-release-smoke-arguments.ts';

await describe({
  name: commandLine.name,
  children: [
    it({
      name: 'reads the executable the build made from `--binary`',
      fn: async () => {
        expect(commandLine(['--binary', '/w/bin/monochromatic-git-policy-cli',],),).toStrictEqual({
          kind: 'binary',
          path: '/w/bin/monochromatic-git-policy-cli',
        },);
      },
    },),
    it({
      name: 'reads the release archive from `--archive`',
      fn: async () => {
        expect(commandLine([
          '--archive',
          '/w/dist/monochromatic-git-policy-cli-0.6.1-alpha.55-x86_64-unknown-linux-gnu.tar.gz',
        ],),).toStrictEqual({
          kind: 'archive',
          path: '/w/dist/monochromatic-git-policy-cli-0.6.1-alpha.55-x86_64-unknown-linux-gnu.tar.gz',
        },);
      },
    },),
    it({
      name: 'reads the release the build must report from `--version`',
      fn: async () => {
        expect(commandLine([
          '--binary',
          '/w/bin/monochromatic-git-policy-cli',
          '--version',
          '0.6.1-alpha.55',
        ],),).toStrictEqual({
          kind: 'binary',
          path: '/w/bin/monochromatic-git-policy-cli',
          expectedVersion: '0.6.1-alpha.55',
        },);
      },
    },),
    it({
      name: 'refuses a call that names no way in, or both, and no build was read',
      fn: async () => {
        /**
         Every call this refuses, each one before anything is started.
         */
        const misuses: readonly (readonly string[])[] = [
          [],
          ['--binary', '/w/bin/monochromatic-git-policy-cli', '--archive', '/w/dist/a.tar.gz',],
          ['--binary', '/w/bin/monochromatic-git-policy-cli', '--binary', '/w/bin/second',],
        ];
        for (const misuse of misuses) {
          /**
           What the call refused with.
           */
          let caught: unknown;
          try {
            commandLine(misuse,);
          }
          catch (error) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('NativeReleaseSmokeUsageError',);
          expect((caught as Error).message,).toContain('name one of --binary and --archive, and one only',);
        }
      },
    },),
    it({
      name: 'refuses the release word twice, so no call answers about two releases',
      fn: async () => {
        /**
         What the repeated word refused with.
         */
        let caught: unknown;
        try {
          commandLine([
            '--binary',
            '/w/bin/monochromatic-git-policy-cli',
            '--version',
            '0.6.1-alpha.55',
            '--version',
            '0.6.1-alpha.56',
          ],);
        }
        catch (error) {
          caught = error;
        }
        expect((caught as Error).name,).toBe('NativeReleaseSmokeUsageError',);
        expect((caught as Error).message,).toContain('name --version at most once',);
      },
    },),
    it({
      name: 'refuses an option it does not know and a bare word, printing how it is called',
      fn: async () => {
        /**
         Every call this refuses as an unknown word.
         */
        const unknown: readonly (readonly string[])[] = [
          ['--exe', '/w/bin/monochromatic-git-policy-cli',],
          ['/w/bin/monochromatic-git-policy-cli',],
        ];
        for (const misuse of unknown) {
          /**
           What the call refused with.
           */
          let caught: unknown;
          try {
            commandLine(misuse,);
          }
          catch (error) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('NativeReleaseSmokeUsageError',);
          expect((caught as Error).message,).toContain('usage: native-release-smoke.ts',);
        }
      },
    },),
  ],
},);
