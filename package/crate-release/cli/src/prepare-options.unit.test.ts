import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { parseCrateRegistry } from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import { parsePrepareArguments } from './prepare-options.ts';

/**
 A crate with a GitHub release and a library.
 */
const registry = parseCrateRegistry(JSON.stringify({
  tool: {
    crateDir: 'package/tool/cli',
    scope: 'tool/cli',
    checkBins: ['tool'],
    githubRelease: { builds: { 'x86_64-unknown-linux-gnu': 'ubuntu-24.04' } },
  },
  library: {
    crateDir: 'package/library/core',
    scope: 'library/core',
  },
}));

/**
 A made-up object name.
 */
const commit = 'a'.repeat(40);

/**
 A made-up object name of the branch head.
 */
const head = 'b'.repeat(40);

/**
 The options the release job passes.
 */
const required: readonly string[] = [
  '--crate',
  'tool',
  '--to',
  '0.1.1',
  '--commit',
  commit,
  '--branch',
  'main',
  '--branch-head',
  head,
  '--repo',
  'o/r',
  '--output',
  '/runner/temp/output',
];

/**
 Parse with a fixed root and the test registry.

 @param argv - arguments after the script path

 @returns the parsed options
 */
function parse(argv: readonly string[]) {
  return parsePrepareArguments({
    argv,
    root: '/work',
    registry: () => registry,
  });
}

/**
 Run a parse that must throw and hand back what it threw.

 @param argv - arguments after the script path

 @returns the thrown value
 */
function thrownBy(argv: readonly string[]): unknown {
  try {
    parse(argv);
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Expect a parse to be refused with a message that holds a text.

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
  const caught = thrownBy(argv);
  expect(caught).toBeInstanceOf(CrateReleaseError);
  expect((caught as Error).message).toContain(mention);
}

/**
 Replace the value of one option.

 @param name - option

 @param value - new value

 @returns the command line with it
 */
function withValue({
  name,
  value,
}: {
  readonly name: string;
  readonly value: string;
}): readonly string[] {
  return required.map(function replace(word, index) {
    return required[index - 1] === name ? value : word;
  });
}

await describe({
  name: '',
  children: [
    describe({
      name: parsePrepareArguments.name,
      children: [
        it({
          name: 'reads the release the job is asked for, with whether the crate has a GitHub release from the registry',
          fn: async () => {
            expect(parse(required)).toEqual({
              subject: {
                root: '/work',
                repo: 'o/r',
                crate: 'tool',
                version: '0.1.1',
                hasGithubRelease: true,
              },
              commit,
              branch: {
                name: 'main',
                head,
              },
              outputFile: '/runner/temp/output',
            });
            expect(parse(withValue({ name: '--crate', value: 'library' })).subject.hasGithubRelease).toBe(false);
          },
        }),
        ...(['--commit', '--branch-head'] as const).map(function fullName(name) {
          return it({
            name: `refuses a ${name} that is not a full object name, which a checkout and a comparison need`,
            fn: async () => {
              expectRefusal({ argv: withValue({ name, value: 'abc1234' }), mention: name });
              expectRefusal({ argv: withValue({ name, value: 'main' }), mention: name });
            },
          });
        }),
        ...['--crate', '--to', '--commit', '--branch', '--branch-head', '--repo', '--output'].map(function missing(name) {
          return it({
            name: `refuses a missing ${name}`,
            fn: async () => {
              const at = required.indexOf(name);
              expectRefusal({
                argv: required.filter(function keep(_word, index) {
                  return (index !== at) && (index !== (at + 1));
                }),
                mention: name,
              });
            },
          });
        }),
        it({
          name: 'refuses a version that is no release version, a crate the registry lacks and an output that is not absolute',
          fn: async () => {
            expectRefusal({ argv: withValue({ name: '--to', value: 'v1' }), mention: '--to' });
            expectRefusal({ argv: withValue({ name: '--crate', value: 'nope' }), mention: 'tool' });
            expectRefusal({ argv: withValue({ name: '--output', value: 'output' }), mention: '--output' });
            expectRefusal({ argv: [...required, 'extra'], mention: 'options only' });
          },
        }),
      ],
    }),
  ],
},);
