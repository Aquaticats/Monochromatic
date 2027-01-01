/**
 The sandbox dependency manifest builder, its writer and its checker.
 */


/* oxlint-disable stylistic/indentation -- single-pass manifest helper: the rule and its justification are in README.md, section Lint suppressions. */
/* oxlint-disable typescript/method-signature-style -- single-pass manifest helper: the rule and its justification are in README.md, section Lint suppressions. */
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildSandboxManifest,
  checkSandboxDeps,
  parseLockImporters,
  runCli,
  sandboxDepsText,
  writeSandboxDeps,
} from '../dist/final/node/index.mjs';

/**
 Write a file under a fixture root, creating parent folders.

 @param root - fixture repository root

 @param relativePath - file path relative to the root

 @param text - file contents
 */
async function writeFixtureFile(root: string, relativePath: string, text: string,): Promise<void> {
  /**
   Value used by this step.
   */
  const absolute = join(root, relativePath,);
  await mkdir(join(absolute, '..',), { recursive: true, },);
  await writeFile(absolute, text,);
}

/**
 Build one disposable repository with a lockfile.

 @param lockText - pnpm-lock.yaml contents, omitted for no lockfile

 @returns fixture root
 */
async function makeFixture(lockText?: string,): Promise<{
  readonly root: string;
  [Symbol.asyncDispose](): Promise<void>;
}> {
  /**
   Value used by this step.
   */
  const directory = await mkdtempDisposable(join(scratchRoot(), 'pants-build-',),);
  /**
   Value used by this step.
   */
  const root = directory.path;
  await writeFixtureFile(root, 'pants.toml', '[GLOBAL]\npants_version = "2.33.2"\n',);
  if (lockText !== undefined) {
    await writeFixtureFile(root, 'pnpm-lock.yaml', lockText,);
  }
  return {
    root,
    async [Symbol.asyncDispose](): Promise<void> {
      await directory[Symbol.asyncDispose]();
    },
  };
}

/**
 Lockfile with a root store dependency and two workspace links.
 */
const LOCK_TEXT = `lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      '@demo/dep':
        specifier: 1.2.3
        version: 1.2.3
  package/demo/ts:
    dependencies:
      '@monochromatic-dev/config-typescript':
        specifier: 'workspace:*'
        version: link:../../config/typescript
    devDependencies:
      '@demo/tool':
        specifier: 2.0.0
        version: 2.0.0
  package/config/typescript:
    dependencies: {}
`;

await describe({
  name: '',
  children: [
    describe({
      name: parseLockImporters.name,
      children: [
        it({
          name: 'reads each importer direct dependency versions and links',
          fn: async () => {
            /**
             Value used by this step.
             */
            const importers = parseLockImporters(LOCK_TEXT,);
            expect([...importers.keys()],).toStrictEqual([
              '.',
              'package/demo/ts',
              'package/config/typescript',
            ],);
            expect(importers.get('.',)
              ?.get('@demo/dep',),).toStrictEqual({ version: '1.2.3', },);
            expect(importers.get('package/demo/ts',)
              ?.get('@monochromatic-dev/config-typescript',),).toStrictEqual({
              version: 'link:../../config/typescript',
            },);
            expect(importers.get('package/demo/ts',)
              ?.get('@demo/tool',),).toStrictEqual({ version: '2.0.0', },);
          },
        },),
        it({
          name: 'reads nothing from a lockfile without importers',
          fn: async () => {
            expect(parseLockImporters('lockfileVersion: \'9.0\'\npackages: {}\n',).size,).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: buildSandboxManifest.name,
      children: [
        it({
          name: 'returns null without a lockfile',
          fn: async () => {
            await using fixture = await makeFixture();
            expect(buildSandboxManifest(fixture.root,),).toBeNull();
          },
        },),
        it({
          name: 'builds workspace links and store packages in sorted order',
          fn: async () => {
            await using fixture = await makeFixture(LOCK_TEXT,);
            expect(buildSandboxManifest(fixture.root,),).toStrictEqual({
              packages: {
                '.': {
                  '@demo/dep': {
                    kind: 'store',
                    version: '1.2.3',
                  },
                },
                'package/config/typescript': {},
                'package/demo/ts': {
                  '@demo/tool': {
                    kind: 'store',
                    version: '2.0.0',
                  },
                  '@monochromatic-dev/config-typescript': {
                    kind: 'workspace',
                    path: 'package/config/typescript',
                  },
                },
              },
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'writer and checker',
      children: [
        it({
          name: 'writes the manifest from the lockfile alone',
          fn: async () => {
            await using fixture = await makeFixture(LOCK_TEXT,);
            expect(writeSandboxDeps(fixture.root,),).toBe(true,);
            /**
             Value used by this step.
             */
            const text = await readFile(join(fixture.root, 'sandbox-deps.json',), 'utf8',);
            expect(text,).toBe(sandboxDepsText(fixture.root,),);
            expect(JSON.parse(text,),).toStrictEqual(buildSandboxManifest(fixture.root,),);
          },
        },),
        it({
          name: 'writes nothing without a lockfile',
          fn: async () => {
            await using fixture = await makeFixture();
            expect(writeSandboxDeps(fixture.root,),).toBe(false,);
            expect(await readdir(fixture.root,),).not.toContain('sandbox-deps.json',);
          },
        },),
        it({
          name: 'passes when the manifest matches the lockfile',
          fn: async () => {
            await using fixture = await makeFixture(LOCK_TEXT,);
            expect(writeSandboxDeps(fixture.root,),).toBe(true,);
            expect(checkSandboxDeps({ rootDir: fixture.root, },),).toStrictEqual({
              checked: 1,
              differences: [],
            },);
            expect(runCli(['--check', '--root', fixture.root,],),).toBe(0,);
          },
        },),
        it({
          name: 'names a missing or differing manifest and exits 1',
          fn: async () => {
            await using fixture = await makeFixture(LOCK_TEXT,);
            expect(checkSandboxDeps({ rootDir: fixture.root, },).differences,).toStrictEqual([
              'missing: sandbox-deps.json',
            ],);
            expect(runCli(['--check', '--root', fixture.root,],),).toBe(1,);
            await writeFixtureFile(fixture.root, 'sandbox-deps.json', '{}\n',);
            expect(checkSandboxDeps({ rootDir: fixture.root, },).differences,).toStrictEqual([
              'differs: sandbox-deps.json',
            ],);
            await rm(join(fixture.root, 'sandbox-deps.json',),);
          },
        },),
        it({
          name: 'checks nothing without a lockfile and writes only with --write',
          fn: async () => {
            await using fixture = await makeFixture();
            expect(runCli(['--check', '--root', fixture.root,],),).toBe(0,);
            expect(runCli(['--write', '--sandbox-deps-only', '--root', fixture.root,],),).toBe(0,);
            expect(await readdir(fixture.root,),).not.toContain('sandbox-deps.json',);
          },
        },),
        it({
          name: 'refuses conflicting or missing modes',
          fn: async () => {
            expect(runCli(['--write', '--check',],),).toBe(2,);
            expect(runCli(['--sandbox-deps-only',],),).toBe(2,);
            expect(runCli([],),).toBe(2,);
          },
        },),
      ],
    },),
  ],
},);
