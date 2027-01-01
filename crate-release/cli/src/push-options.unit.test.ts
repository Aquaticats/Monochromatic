import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CrateReleaseError } from './error.ts';
import { parsePushArguments } from './push-options.ts';

/**
 The required options of a push.
 */
const required: readonly string[] = [
  '--repo',
  'Aquaticats/Monochromatic',
  '--branch',
  'release/crate-a-0.1.1',
  '--scratch-dir',
  '/runner/temp',
];

/**
 Parse with a fixed root.

 @param argv - arguments after the script path

 @returns the parsed options
 */
function parse(argv: readonly string[]) {
  return parsePushArguments({ argv, root: '/repo' });
}

/**
 Run an action that must throw and return what it threw.

 @param action - call under test

 @returns the thrown value
 */
function thrownBy(action: () => unknown): unknown {
  try {
    action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Expect a parse to be refused with a message that holds the given text.

 @param argv - arguments after the script path

 @param mention - text the message must hold
 */
function expectRefusal({
  argv,
  mention,
}: {
  readonly argv: readonly string[];
  readonly mention: string;
}): void {
  const caught = thrownBy(() => parse(argv));
  expect(caught).toBeInstanceOf(CrateReleaseError);
  expect((caught as Error).message).toContain(mention);
}

/**
 Take an option and its value out of a command line.

 @param argv - the command line

 @param name - the option to remove

 @returns the command line without the option and its value
 */
function without({
  argv,
  name,
}: {
  readonly argv: readonly string[];
  readonly name: string;
}): readonly string[] {
  const at = argv.indexOf(name);
  return argv.filter(function keep(_value, index) {
    return (index !== at) && (index !== (at + 1));
  });
}

await describe({
  name: '',
  children: [
    describe({
      name: parsePushArguments.name,
      children: [
        it({
          name: 'reads the required options',
          fn: async () => {
            expect(parse(required)).toEqual({
              root: '/repo',
              repo: 'Aquaticats/Monochromatic',
              branch: 'release/crate-a-0.1.1',
              scratchDirectory: '/runner/temp',
            });
          },
        }),
        it({
          name: 'lets --root name the checkout, and does not look for the default root then',
          fn: async () => {
            const options = parsePushArguments({
              argv: [...required, '--root', '/other'],
              root: function unreadable(): never {
                throw new Error('the root must not be searched');
              },
            });
            expect(options.root).toBe('/other');
          },
        }),
        ...['--repo', '--branch', '--scratch-dir'].map(function missingCase(name) {
          return it({
            name: `refuses a missing ${name}`,
            fn: async () => {
              expectRefusal({ argv: without({ argv: required, name }), mention: name });
            },
          });
        }),
        it({
          name: 'refuses a repository that is not owner/name',
          fn: async () => {
            expectRefusal({
              argv: ['--repo', 'o', ...without({ argv: required, name: '--repo' })],
              mention: '--repo',
            });
          },
        }),
        ...['main', 'feat/release/x', 'release'].map(function notReleaseBranch(branch) {
          return it({
            name: `refuses to push to ${branch}, which is no release branch`,
            fn: async () => {
              expectRefusal({
                argv: ['--branch', branch, ...without({ argv: required, name: '--branch' })],
                mention: 'release/',
              });
            },
          });
        }),
        it({
          name: 'refuses a branch that starts with a hyphen',
          fn: async () => {
            expectRefusal({
              argv: ['--branch', '-main', ...without({ argv: required, name: '--branch' })],
              mention: '--branch',
            });
          },
        }),
        it({
          name: 'reads --commit-output as the workflow output file the created commit is recorded in',
          fn: async () => {
            expect(parse([...required, '--commit-output', '/runner/temp/output']).commitOutputFile).toBe('/runner/temp/output');
          },
        }),
        it({
          name: 'refuses --commit-output that is not an absolute path without NUL',
          fn: async () => {
            for (const value of ['output', '', 'relative/output', '/tmp/a\0b'])
              expectRefusal({ argv: [...required, '--commit-output', value], mention: '--commit-output' });
          },
        }),
        it({
          name: 'refuses a scratch directory that is not absolute, because the request file would land in the checkout',
          fn: async () => {
            expectRefusal({
              argv: ['--scratch-dir', 'tmp', ...without({ argv: required, name: '--scratch-dir' })],
              mention: '--scratch-dir',
            });
          },
        }),
        it({
          name: 'refuses a positional argument, because the command takes options only',
          fn: async () => {
            expectRefusal({ argv: [...required, 'extra'], mention: 'options only' });
          },
        }),
        it({
          name: 'refuses an unknown option and names it',
          fn: async () => {
            expectRefusal({ argv: [...required, '--force'], mention: '--force' });
          },
        }),
      ],
    }),
  ],
},);
