/**
 Controls for what the Oxlint package check builds before a package is linted: import scanning, own and dependency
 output needs, and the build task each package declares.

 Every fixture is written under the harness scratch root and removed when the case ends.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildTaskNameOf,
  importSpecifiersOf,
  oxlintBuildNeeds,
  runBuildTask,
  type OxlintBuildNeeds,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixture workspace

/**
 A fixture checkout holding one package per case.
 */
type Fixture = {
  /**
   Fixture root.
   */
  readonly root: string;
  /**
   Writes one file under the fixture root.
   */
  readonly write: (path: string, text: string) => Promise<void>;
  /**
   Removes the fixture root.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a fixture checkout under the harness scratch root.

 @returns the fixture, declared with `await using`
 */
async function createFixture(): Promise<Fixture> {
  /**
   The fixture's own folder.
   */
  const root = await mkdtemp(join(scratchRoot(), 'oxlint-build-needs-',),);
  await chmod(root, 0o700,);
  return {
    root,
    async write(path: string, text: string,): Promise<void> {
      await mkdir(join(root, path, '..',), { recursive: true, },);
      await writeFile(join(root, path,), text,);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(root, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one package manifest with the export map a workspace package carries.

 @param fixture - the fixture checkout
 @param folder - repository-relative package folder
 @param name - package name
 */
async function writePackage({
  fixture,
  folder,
  name,
}: {
  readonly fixture: Fixture;
  readonly folder: string;
  readonly name: string;
},): Promise<void> {
  await fixture.write(`${folder}/package.json`, `${JSON.stringify({
    name,
    type: 'module',
    exports: {
      '.': {
        types: './dist/final/node/index.d.mts',
        default: './dist/final/node/index.mjs',
      },
      './ts': './src/index.ts',
    },
  }, null, 2,)}\n`,);
}

//endregion Fixture workspace

await describe({
  name: '',
  children: [
    describe({
      name: importSpecifiersOf.name,
      children: [
        it({
          name: 'reads static, re-export and dynamic imports and skips comments, strings, templates and patterns',
          fn: async () => {
            /**
             Source holding every import form beside text that only looks like one.
             */
            const text = [
              "import { a, } from './a.ts';",
              "export * from './b.ts';",
              "const loaded = await import('./c.ts');",
              "import './side-effect.ts';",
              "// import './comment-line.ts';",
              "/* from './comment-block.ts' */",
              "const text = \"import x from './string.ts'\";",
              "const template = `import x from './template.ts'`;",
              String.raw`const pattern = /from '\.\/regex.ts'/u;`,
              `const expression = \`\${await import('./inside-template.ts')}\`;`,
              "function load() { return import('./d.ts'); }",
            ].join('\n',);
            expect(importSpecifiersOf({ text, },),).toStrictEqual([
              './a.ts',
              './b.ts',
              './c.ts',
              './side-effect.ts',
              './inside-template.ts',
              './d.ts',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: oxlintBuildNeeds.name,
      children: [
        it({
          name: 'finds own built output, a missing generated module, and a dependency whose published target is built output',
          fn: async () => {
            await using fixture = await createFixture();
            await writePackage({
              fixture,
              folder: 'package/a/core',
              name: '@monochromatic-dev/a-core',
            },);
            await fixture.write('package/a/core/src/index.ts', 'export const one = 1;\n',);
            await fixture.write('package/a/core/dist/final/node/index.mjs', 'export const one = 1;\n',);
            await fixture.write('package/a/own/package.json', '{"name":"@monochromatic-dev/a-own","type":"module"}\n',);
            await fixture.write('package/a/own/src/index.ts', "import { one, } from '../dist/final/node/index.mjs';\n",);
            await fixture.write('package/a/generated/package.json', '{"name":"@monochromatic-dev/a-generated","type":"module"}\n',);
            await fixture.write('package/a/generated/src/index.ts', "import { facts, } from './generated/facts.generated.ts';\n",);
            await fixture.write('package/a/dependency/package.json', '{"name":"@monochromatic-dev/a-dependency","type":"module"}\n',);
            await fixture.write('package/a/dependency/src/index.ts', "import { one, } from '@monochromatic-dev/a-core';\n",);
            await fixture.write('package/a/source-only/package.json', '{"name":"@monochromatic-dev/a-source-only","type":"module"}\n',);
            await fixture.write('package/a/source-only/src/local.ts', 'export const local = 2;\n',);
            await fixture.write('package/a/source-only/src/index.ts', "import { one, } from '@monochromatic-dev/a-core/ts';\nimport { local, } from './local.ts';\n",);
            await fixture.write('package/a/text-only/package.json', '{"name":"@monochromatic-dev/a-text-only","type":"module"}\n',);
            await fixture.write('package/a/text-only/src/index.ts', "// import x from '../dist/final/node/index.mjs';\nconst words = \"from '../dist/final/node/index.mjs'\";\n",);

            /**
             Reads one fixture package's need.

             @param folder - repository-relative package folder

             @returns its build need
             */
            async function needsOf(folder: string,): Promise<OxlintBuildNeeds> {
              return await oxlintBuildNeeds({
                folder,
                cwd: fixture.root,
              },);
            }

            expect(await needsOf('package/a/own',),).toStrictEqual({
              ownOutput: true,
              generatedSource: false,
              dependencyFolders: [],
            },);
            expect(await needsOf('package/a/generated',),).toStrictEqual({
              ownOutput: false,
              generatedSource: true,
              dependencyFolders: [],
            },);
            expect(await needsOf('package/a/dependency',),).toStrictEqual({
              ownOutput: false,
              generatedSource: false,
              dependencyFolders: ['package/a/core',],
            },);
            expect(await needsOf('package/a/source-only',),).toStrictEqual({
              ownOutput: false,
              generatedSource: false,
              dependencyFolders: [],
            },);
            expect(await needsOf('package/a/text-only',),).toStrictEqual({
              ownOutput: false,
              generatedSource: false,
              dependencyFolders: [],
            },);
          },
        },),
        it({
          name: 'returns no needs for a package folder that does not exist',
          fn: async () => {
            await using fixture = await createFixture();
            expect(await oxlintBuildNeeds({
              folder: 'package/absent/core',
              cwd: fixture.root,
            },),).toStrictEqual({
              ownOutput: false,
              generatedSource: false,
              dependencyFolders: [],
            },);
          },
        },),
      ],
    },),
    describe({
      name: buildTaskNameOf.name,
      children: [
        it({
          name: 'reports a needed build as unavailable when the package has no Pants BUILD file',
          fn: async () => {
            await using fixture = await createFixture();
            await fixture.write('package/a/nobuild/mise.toml', '[tasks.build]\nextends = "build"\n',);
            await fixture.write('package/a/nobuild/src/index.ts', "import { one, } from '../dist/final/node/index.mjs';\n",);
            expect(await runBuildTask({
              folder: 'package/a/nobuild',
              cwd: fixture.root,
            },),).toStrictEqual({
              status: 1,
              stdout: '',
              unavailable: 'it needs a build and has no Pants BUILD file',
            },);
          },
        },),
        it({
          name: 'picks build for imported generated source, build:js when JavaScript output is imported, build for a plain build, and nothing for a Cargo or buildless package',
          fn: async () => {
            await using fixture = await createFixture();
            await fixture.write('package/a/generated/mise.toml', '[tasks.build]\nextends = "build"\n[tasks."build:js"]\nextends = "build:js"\n',);
            await fixture.write('package/a/generated/src/index.ts', "import { facts, } from './facts.generated.ts';\n",);
            await fixture.write('package/a/js/mise.toml', '[tasks.build]\nextends = "build"\n[tasks."build:js"]\nextends = "build:js"\n',);
            await fixture.write('package/a/js/src/index.ts', "import { one, } from '../dist/final/node/index.mjs';\n",);
            await fixture.write('package/a/plain/mise.toml', '[tasks.build]\nextends = "build"\n',);
            await fixture.write('package/a/plain/src/index.ts', "import { one, } from '../dist/final/node/index.mjs';\n",);
            await fixture.write('package/a/cargo/mise.toml', '[tasks.build]\nextends = "build"\n',);
            await fixture.write('package/a/cargo/Cargo.toml', '[package]\nname = "a-cargo"\n',);
            await fixture.write('package/a/cargo/src/index.ts', "import { one, } from '../dist/final/node/index.mjs';\n",);
            await fixture.write('package/a/none/mise.toml', '[tasks.lint:oxlint]\nextends = "lint:oxlint"\n',);
            await fixture.write('package/a/none/src/index.ts', 'export const none = 1;\n',);

            expect(await buildTaskNameOf({
              folder: 'package/a/generated',
              cwd: fixture.root,
            },),).toStrictEqual({
              present: true,
              value: 'build',
            },);
            expect(await buildTaskNameOf({
              folder: 'package/a/js',
              cwd: fixture.root,
            },),).toStrictEqual({
              present: true,
              value: 'build:js',
            },);
            expect(await buildTaskNameOf({
              folder: 'package/a/plain',
              cwd: fixture.root,
            },),).toStrictEqual({
              present: true,
              value: 'build',
            },);
            expect(await buildTaskNameOf({
              folder: 'package/a/cargo',
              cwd: fixture.root,
            },),).toStrictEqual({ present: false, },);
            expect(await buildTaskNameOf({
              folder: 'package/a/none',
              cwd: fixture.root,
            },),).toStrictEqual({ present: false, },);
          },
        },),
      ],
    },),
  ],
},);
