import { existsSync, } from 'node:fs';
import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { createRequire, } from 'node:module';
import { dirname, join, } from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Fixtures

/**
 Folder holding this test and the entry point it loads.
 */
const packageFolder = import.meta.dirname;

/**
 Repository root: this package sits at `package/pnpm-override/stub-throwing`, three folders below it.
 */
const repositoryRoot = join(
  packageFolder,
  '..',
  '..',
  '..',
);

/**
 Ceiling for a child that starts the workspace compiler, so a hang fails this
 case instead of the suite.
 */
const COMPILER_DEADLINE_MS = 60_000;

/**
 Workspace `tsrs` compiler, so the fixture is checked by the version the package
 declares.
 */
const COMPILER_PATH = join(
  dirname(createRequire(import.meta.url,).resolve('tsrs/package.json',),),
  'bin',
  'tsrs',
);

/**
 Adapter keeping Node's declared `execFile` promise contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Promised `execFile`, so one case awaits the compiler instead of a callback.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Prefix the install hook prints on every substitution line, which the refusal repeats so an install log and a failed
 import name the same policy decision.
 */
const BLOCKLIST_PREFIX = '[blocked-dep]';

/**
 Repository file holding the per-package entry whose `throw` action substituted this package.
 The refusal names it so a reader searching for their blocked package lands on the table that lists it.
 */
const POLICY_TABLE_FILE = '.pnpmfile.policies.json';

/**
 Action whose entry in the policy table substitutes this package for the blocked dependency.
 */
const THROW_ACTION = 'throw';

/**
 Phrase the refusal uses to point a reader at the install log, the only record that names the dependency this shared
 stub replaced and the policy reason for it.
 */
const INSTALL_LOG_PHRASE = 'pnpm install log';

/**
 Words that name what the install log identifies: the blocked dependency the shared stub replaced.
 */
const BLOCKED_DEPENDENCY_PHRASE = 'blocked dependency';

/**
 Repository files that hold no per-package entry for a throwing substitution: the `readPackage` hook that applies
 the policy table, and the `overrides` block that owns removal cases.
 Searching either for a `throw`-policy package finds nothing, so the refusal must not send a reader there.
 */
const MECHANISM_FILES = [
  '.pnpmfile.mjs',
  'pnpm-workspace.yaml',
] as const;

/**
 Prefix of a repo-wide doc path, which repository rule DPL keeps under `doc/`.
 */
const REPOSITORY_DOC_PREFIX = 'doc/';

/**
 CommonJS loader anchored at this test, for the entry point in this package's own folder.
 */
const requireFromHere = createRequire(import.meta.url,);

/** A CommonJS loader a test calls by specifier. */
type CommonJsLoader = (specifier: string,) => unknown;

/** Fixture directory and its async dispose, removed when the case ends. */
type ConsumerFixture = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable consumer package whose `node_modules` links this package by its manifest name.

 @param packageName - Published name the consumer requires

 @returns Fixture root and an async dispose that removes it
 */
async function makeConsumerFixture(packageName: string,): Promise<ConsumerFixture> {
  const path = await mkdtemp(join(scratchRoot(), 'stub-throwing-consumer-',),);
  const packageLink = join(path, 'node_modules', ...packageName.split('/',),);
  await mkdir(dirname(packageLink,), { recursive: true, },);
  await symlink(packageFolder, packageLink, 'dir',);
  await writeFile(
    join(path, 'package.json',),
    `${JSON.stringify({ name: 'stub-throwing-consumer', private: true, type: 'module', }, undefined, 2,)}\n`,
    'utf8',
  );
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { force: true, recursive: true, },);
    },
  };
}

/**
 Fixture folder and its async dispose for the declaration-gate probe.
 */
type DeclarationGateFixture = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable copy of this package's tsconfig with a broken declaration
 appended, so a compiler run proves whether the config checks declarations.

 @returns fixture folder and its async dispose
 */
async function makeBrokenDeclarationFixture(): Promise<DeclarationGateFixture> {
  const path = await mkdtemp(join(scratchRoot(), 'stub-throwing-declaration-gate-',),);
  const declaration = await readFile(join(packageFolder, 'index.d.cts',), 'utf8',);
  await Promise.all([
    symlink(join(repositoryRoot, 'node_modules',), join(path, 'node_modules',), 'dir',),
    writeFile(
      join(path, 'tsconfig.json',),
      `${JSON.stringify({
        extends: join(packageFolder, 'tsconfig.json',),
        compilerOptions: { noEmit: true, },
        include: ['index.d.cts',],
      }, undefined, 2,)}\n`,
      'utf8',
    ),
    writeFile(
      join(path, 'index.d.cts',),
      `${declaration}\ndeclare const probeBad: string = 42;\n`,
      'utf8',
    ),
  ],);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { force: true, recursive: true, },);
    },
  };
}

/**
 Compiler diagnostic streams a rejected child process carries.

 @param caught - error the child process rejection handed back

 @returns combined standard output and standard error text
 */
function compilerOutput(caught: unknown,): string {
  if (((typeof caught) !== 'object') || (caught === null)) return '';
  const stdout = ('stdout' in caught) ? caught.stdout : undefined;
  const stderr = ('stderr' in caught) ? caught.stderr : undefined;
  const stdoutText = ((typeof stdout) === 'string') ? stdout : '';
  const stderrText = ((typeof stderr) === 'string') ? stderr : '';
  return `${stdoutText}${stderrText}`;
}

/**
 Loads a specifier through a CommonJS loader and hands back what it threw,
 so each case asserts on the error itself.

 @param options - Loader and specifier to load

 @returns What loading threw, or `undefined` when it returned
 */
function loadError({ load = requireFromHere, specifier, }: {
  readonly load?: CommonJsLoader;
  readonly specifier: string;
},): unknown {
  try {
    load(specifier,);
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Text of the refusal the entry point throws.

 @returns Message of the thrown error

 @throws Error when loading did not throw, so the stub no longer refuses the blocked package
 */
function refusalMessage(): string {
  const error = loadError({ specifier: './index.cjs', },);
  if (Error.isError(error,))
    return error.message;
  throw new Error('Loading ./index.cjs did not throw, so the stub no longer refuses the blocked package.',);
}

/**
 Fields of this package's manifest that the cases derive their expected values from.
 */
type PackageManifest = {
  /** Published name a consumer imports, which the refusal names as the substitute. */
  readonly name: string;

  /** Folder this package publishes from, which the policy reference cross-references. */
  readonly repository: { readonly directory: string; };
};

/**
 Reads this package's own manifest,
 so the expected name and folder come from the package instead of a copy that drifts from it.

 @returns Fields the cases assert on

 @example
 ```ts
 const manifest = await readManifest();
 ```
 */
async function readManifest(): Promise<PackageManifest> {
  return JSON.parse(await readFile(join(packageFolder, 'package.json',), 'utf8',),) as PackageManifest;
}

/**
 One entry of the policy table, keyed by the npm package name the install hook rewrites.
 */
type PolicyEntry = {
  /** Substitution the hook applies: `throw` lands this package, `silent` lands the silent stub. */
  readonly action: string;
};

/**
 Whether a policy-table key names a package rather than carrying a comment.

 @param key - Key as the table spells it

 @returns `true` for a package name, `false` for a table comment
 */
function isPackageKey(key: string,): boolean {
  return !(key.startsWith('//',));
}

/**
 Reads the repository's policy table, the data the install hook indexes by package name.
 Keys beginning with `//` are the table's own comments, which are not package entries.

 @returns Every named package's policy entry

 @example
 ```ts
 const table = await readPolicyTable();
 ```
 */
async function readPolicyTable(): Promise<Record<string, PolicyEntry>> {
  const raw = await readFile(join(repositoryRoot, POLICY_TABLE_FILE,), 'utf8',);
  return JSON.parse(raw,) as Record<string, PolicyEntry>;
}

/**
 Reads the repository-relative doc path the refusal sends a reader to,
 taken from the message so the case follows the reference a reader would follow.
 The path stands as its own whitespace-separated token in the message.

 @param message - Text of the refusal

 @returns Path as the message spells it

 @throws Error when the message names no doc path, quoting the message
 */
function namedDocPath(message: string,): string {
  const docPath = message.split(' ',).find((token) => token.startsWith(REPOSITORY_DOC_PREFIX,),);
  if (docPath === undefined)
    throw new Error(`The refusal names no doc path: ${message}`,);
  return docPath;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region Loading

    describe({
      name: 'load',
      children: [
        it({
          name: 'throws an Error instead of exporting the blocked package',
          fn: async () => {
            expect(loadError({ specifier: './index.cjs', },),).toBeInstanceOf(Error,);
          },
        },),
        it({
          name: 'throws the same refusal when a consumer resolves the package name through the exports map',
          fn: async () => {
            const manifest = await readManifest();
            await using consumer = await makeConsumerFixture(manifest.name,);
            const consumerRequire = createRequire(join(consumer.path, 'package.json',),);
            const byName = loadError({ load: consumerRequire, specifier: manifest.name, },);
            expect(byName,).toBeInstanceOf(Error,);
            expect((byName as Error).message,).toBe(refusalMessage(),);
          },
        },),
      ],
    },),
    //endregion Loading

    //region Declaration gate

    describe({
      name: 'declaration gate',
      children: [
        it({
          name: 'fails on a broken declaration under the package tsconfig',
          fn: async () => {
            await using fixture = await makeBrokenDeclarationFixture();
            let caught: unknown;
            try {
              await execFileAsync(
                process.execPath,
                [COMPILER_PATH, '--noEmit', '--project', join(fixture.path, 'tsconfig.json',), '--pretty', 'false',],
                { cwd: fixture.path, timeout: COMPILER_DEADLINE_MS, },
              );
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            const output = compilerOutput(caught,);
            expect(output,).toContain('index.d.cts',);
            expect(output,).toContain('TS2322',);
          },
          timeout: COMPILER_DEADLINE_MS,
        },),
      ],
    },),

    //endregion Declaration gate

    //region Refusal message

    describe({
      name: 'refusal message',
      children: [
        it({
          name: 'starts with the blocklist prefix the install hook prints',
          fn: async () => {
            expect(refusalMessage().startsWith(BLOCKLIST_PREFIX,),).toBe(true,);
          },
        },),
        it({
          name: 'names the policy table holding the blocklist entry, which lists the throwing substitution',
          fn: async () => {
            const message = refusalMessage();
            expect(message,).toContain(POLICY_TABLE_FILE,);
            const policyTablePath = join(repositoryRoot, POLICY_TABLE_FILE,);
            expect(existsSync(policyTablePath,),).toBe(true,);
            const table = await readPolicyTable();
            const throwEntries = Object.entries(table,)
              .filter(([key,],) => isPackageKey(key,))
              .filter(([, entry],) => entry.action === THROW_ACTION);
            expect(throwEntries.length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'tells a reader that the pnpm install log names the blocked dependency and the policy reason',
          fn: async () => {
            const message = refusalMessage();
            expect(message,).toContain(INSTALL_LOG_PHRASE,);
            expect(message,).toContain(BLOCKED_DEPENDENCY_PHRASE,);
          },
        },),
        it({
          name: 'sends no reader to the hook or the overrides block, which carry no entry for this substitution',
          fn: async () => {
            const message = refusalMessage();
            for (const mechanismFile of MECHANISM_FILES)
              expect(message,).not.toContain(mechanismFile,);
          },
        },),
        it({
          name: 'describes itself the way the README does, naming the same policy table and the same doc',
          fn: async () => {
            const message = refusalMessage();
            const readme = await readFile(join(packageFolder, 'README.md',), 'utf8',);
            expect(readme,).toContain(POLICY_TABLE_FILE,);
            expect(readme,).toContain(namedDocPath(message,),);
          },
        },),
        it({
          name: 'names this package as the substitute',
          fn: async () => {
            const manifest = await readManifest();
            expect(refusalMessage(),).toContain(manifest.name,);
          },
        },),
        it({
          name: 'points at a doc under doc/ that exists and cross-references this package folder',
          fn: async () => {
            const docPath = namedDocPath(refusalMessage(),);
            const docFile = join(repositoryRoot, docPath,);
            expect(existsSync(docFile,),).toBe(true,);
            const manifest = await readManifest();
            expect(await readFile(docFile, 'utf8',),).toContain(manifest.repository.directory,);
          },
        },),
      ],
    },),
    //endregion Refusal message
    describe({
      name: 'workspace compiler',
      children: [
        it({
          name: 'resolves to the workspace tsrs compiler',
          fn: async () => {
            const { stdout, } = await execFileAsync(
              process.execPath,
              [COMPILER_PATH, '--version',],
              { encoding: 'utf8', },
            );
            expect(stdout,).toContain('tsrs ',);
          },
        },),
      ],
    },),
  ],
},);
