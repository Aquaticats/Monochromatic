import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { pathDependencyRequirements } from './path-dependency-requirements.ts';

/**
 What the manifest requires of crate `a` through a path.

 @param lines - manifest lines

 @returns the requirements
 */
function required(lines: readonly string[]): readonly string[] {
  return pathDependencyRequirements({
    text: lines.join('\n'),
    crateName: 'a',
  });
}

await describe({
  name: '',
  children: [
    describe({
      name: pathDependencyRequirements.name,
      children: [
        ...[
          {
            name: 'reads the requirement of an inline table that has a path',
            lines: ['[dependencies]', 'a = { path = "../a", version = "=0.1.0" }'],
            found: ['=0.1.0'],
          },
          {
            name: 'reads it whatever the order of the keys and the spacing',
            lines: ['[dev-dependencies]', '  a={version="=0.1.0",features=["x"],path="../a"}'],
            found: ['=0.1.0'],
          },
          {
            name: 'reads the requirement of a table of its own that has a path',
            lines: ['[dependencies.a]', 'path = "../a"', 'version = "=0.2.0"', '', '[features]'],
            found: ['=0.2.0'],
          },
          {
            name: 'reads each of several',
            lines: [
              '[dependencies]',
              'a = { path = "../a", version = "=1.0.0" }',
              '[build-dependencies.a]',
              'version = "=2.0.0"',
              'path = "../a"',
            ],
            found: ['=1.0.0', '=2.0.0'],
          },
          {
            name: 'leaves a dependency without a path, which Cargo takes from the registry',
            lines: ['[dependencies]', 'a = { version = "=0.1.0" }', '[dependencies.a]', 'version = "=0.1.0"'],
            found: [],
          },
          {
            name: 'leaves a path dependency that requires no version',
            lines: ['[dependencies]', 'a = { path = "../a" }', '[dependencies.a]', 'path = "../a"'],
            found: [],
          },
          {
            name: 'leaves another crate, a longer name that starts alike among them',
            lines: ['[dependencies]', 'ab = { path = "../ab", version = "=0.1.0" }', 'b = { path = "../a", version = "=0.1.0" }'],
            found: [],
          },
          {
            name: 'does not read a path or version out of another table',
            lines: ['[dependencies.a]', 'features = []', '[package]', 'path = "../a"', 'version = "=9.0.0"'],
            found: [],
          },
          {
            name: 'leaves a commented line',
            lines: ['# a = { path = "../a", version = "=0.1.0" }'],
            found: [],
          },
        ].map(function requirementCase({
          name,
          lines,
          found,
        }) {
          return it({
            name,
            fn: async () => {
              expect(required(lines)).toEqual(found);
            },
          });
        }),
      ],
    }),
  ],
});
