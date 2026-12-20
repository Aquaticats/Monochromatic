/**
 Both module systems must reach the same surface.

 `import { Readable } from 'readable-stream'` is the ESM spelling of the CommonJS destructuring the shim
 already serves, and Node builds a CommonJS module's ESM named exports from static
 `module.exports.<name> =` writes alone. A property the entry copies in a loop therefore never reaches the
 module namespace, so a static import of that property fails at link time while `require` answers it.
 The cases read the published entry as a namespace, link one static import per name `node:stream` itself
 answers to inside a child process, and compare every binding against `node:stream`'s own, so a name the
 entry stops declaring fails here instead of in a consumer's first import.
 The declaration case compiles a disposable consumer through both module systems,
 so the declared surface matches the runtime constructor and every copied static.
 The deep-import case requires each exported `lib/_stream_*.js` path through a disposable consumer's `node_modules`
 link, so no case depends on the package resolving its own name through `createRequire`.

 @module
 */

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
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/** Published entry point, at the URL a consumer's `import 'readable-stream'` resolves to. */
const ENTRY_URL = new URL('index.cjs', import.meta.url,);

/** CommonJS loader anchored at this test, so the ESM surface is compared against a plain `require` of the entry. */
const requireFromHere = createRequire(import.meta.url,);

/** Ceiling for a child process that starts Node and links `node:stream`; a hang must fail the case, not the suite. */
const CHILD_DEADLINE_MS = 60_000;

/** Text the linking child prints once its import statement resolved, so a silent early exit cannot pass the case. */
const LINKED_MARKER = 'linked';

/** Subprocess adapter that keeps Node's declared `execFile` promise contract. */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/** `execFile` as a promise, so a case awaits the child's output instead of a callback. */
const execFileAsync = promisifyExecFile(execFile,);

/** A module's exports read by name, which no module namespace type allows without an index signature. */
type NamedSurface = Record<string, unknown>;

/** `node:stream`, the module the entry re-exports and therefore the surface it has to answer to. */
const NODE_STREAM = await import('node:stream',);

/** Names `node:stream` answers to ESM importers, minus the default binding every module also carries. */
const NODE_STREAM_NAMES = Object.keys(NODE_STREAM,)
  .filter((name) => name !== 'default',)
  .toSorted();

/** `node:stream`'s CommonJS module object, the value the shim's export mirrors and the `Stream` alias points at. */
const NODE_STREAM_SURFACE = NODE_STREAM.default as unknown as NamedSurface;

/** The entry as Node's ESM loader builds it from the entry's static writes. */
const ENTRY_NAMESPACE = (await import('./index.cjs',)) as unknown as NamedSurface;

/** The entry as `require` returns it, the shape every CommonJS consumer of `readable-stream` destructures. */
const REQUIRED_ENTRY = requireFromHere('./index.cjs',) as unknown as NamedSurface;

/** The package manifest, whose `exports` map names every path a consumer can require by package name. */
const MANIFEST = JSON.parse(
  await readFile(new URL('package.json', import.meta.url,), 'utf8',),
) as { name: string; exports: Record<string, unknown> };

/**
 Deep paths the manifest exports, which are the `lib/_stream_*.js` subpaths upstream `readable-stream` served and
 `winston-transport`'s `modern.js` reached.
 */
const DEEP_PATH_KEYS = Object.keys(MANIFEST.exports,)
  .filter((key) => key.startsWith('./lib/',),)
  .toSorted();

/**
 Class each exported deep path must answer with, keyed by the subpath consumers write.

 Spelling differs from the class name for `passthrough`, so this table cannot be derived from the keys.
 */
const DEEP_PATH_CLASSES: Record<string, unknown> = {
  './lib/_stream_writable.js': NODE_STREAM_SURFACE.Writable,
  './lib/_stream_readable.js': NODE_STREAM_SURFACE.Readable,
  './lib/_stream_transform.js': NODE_STREAM_SURFACE.Transform,
  './lib/_stream_duplex.js': NODE_STREAM_SURFACE.Duplex,
  './lib/_stream_passthrough.js': NODE_STREAM_SURFACE.PassThrough,
};

/**
 Source a child process runs: one static import of every name, which Node resolves at link time, before any
 statement in the source runs.

 Derived from `node:stream`'s own namespace so no hand-written list can fall behind what a consumer imports.
 */
const LINKING_SOURCE = [
  `import { ${NODE_STREAM_NAMES.join(', ',)} } from ${JSON.stringify(ENTRY_URL.href,)};`,
  `console.log(${JSON.stringify(LINKED_MARKER,)});`,
].join('\n',);

/** Fixture directory and its async dispose, removed when the case ends. */
type ConsumerFixture = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/** Directory the package's own files live in, used as the fixture's installed copy of the shim. */
const PACKAGE_DIRECTORY = import.meta.dirname;

/** Workspace `tsrs` compiler, so a fixture consumer type-checks through the version the package declares. */
const COMPILER_PATH = join(
  dirname(createRequire(import.meta.url,).resolve('tsrs/package.json',),),
  'bin',
  'tsrs',
);

/** Node's type declarations, linked beside the fixture so `types: ["node"]` resolves there. */
const NODE_TYPES_DIRECTORY = resolve(PACKAGE_DIRECTORY, '../../../node_modules/@types',);

/** Fixture tsconfig: both module systems in one program, with the package's resolution strictness. */
const CONSUMER_TSCONFIG = {
  compilerOptions: {
    esModuleInterop: true,
    module: 'nodenext',
    moduleResolution: 'nodenext',
    noEmit: true,
    skipLibCheck: true,
    strict: true,
    target: 'esnext',
    types: ['node',],
    verbatimModuleSyntax: true,
  },
  include: ['import-consumer.mts', 'require-consumer.cts',],
} as const;

/** Require-side consumer source; `import = require` is the typed CommonJS load. */
const REQUIRE_CONSUMER_SOURCE = `import Shim = require(${JSON.stringify(MANIFEST.name,)});

type ExpectedShim = typeof import('node:stream').Readable & typeof import('node:stream');

const readable: import('node:stream').Readable = new Shim({ objectMode: true, });
const readResult: unknown = readable.read();
const writable: typeof import('node:stream').Writable = Shim.Writable;
const readableClass: typeof import('node:stream').Readable = Shim.Readable;
const declared: ExpectedShim = Shim;
const roundTripped: typeof Shim = declared;
console.log(readResult, writable, readableClass, roundTripped);
`;

/** Import-side consumer source; the default and named bindings consumers use. */
const IMPORT_CONSUMER_SOURCE = `import Shim, { Readable as NamedReadable, Writable as NamedWritable } from ${JSON.stringify(MANIFEST.name,)};

type ExpectedShim = typeof import('node:stream').Readable & typeof import('node:stream');

const readable: import('node:stream').Readable = new Shim({ objectMode: true, });
const readResult: unknown = readable.read();
const writable: typeof import('node:stream').Writable = NamedWritable;
const readableClass: typeof import('node:stream').Readable = NamedReadable;
const viaDefault: typeof import('node:stream').Writable = Shim.Writable;
const declared: ExpectedShim = Shim;
const roundTripped: typeof Shim = declared;
console.log(readResult, writable, readableClass, viaDefault, roundTripped);
`;

/**
 Creates a disposable consumer package that resolves the shim by its manifest name, as a workspace consumer does.

 @returns Fixture root and an async dispose that removes it
 */
async function makeConsumerFixture(): Promise<ConsumerFixture> {
  const path = await mkdtemp(join(scratchRoot(), 'readable-stream-shim-consumer-',),);
  const packageLink = join(path, 'node_modules', ...MANIFEST.name.split('/',),);
  await mkdir(dirname(packageLink,), { recursive: true, },);
  await Promise.all([
    symlink(PACKAGE_DIRECTORY, packageLink, 'dir',),
    symlink(NODE_TYPES_DIRECTORY, join(path, 'node_modules', '@types',), 'dir',),
    writeFile(
      join(path, 'package.json',),
      `${JSON.stringify({ name: 'readable-stream-shim-consumer', private: true, type: 'module', }, undefined, 2,)}\n`,
      'utf8',
    ),
    writeFile(
      join(path, 'tsconfig.json',),
      `${JSON.stringify(CONSUMER_TSCONFIG, undefined, 2,)}\n`,
      'utf8',
    ),
    writeFile(join(path, 'require-consumer.cts',), REQUIRE_CONSUMER_SOURCE, 'utf8',),
    writeFile(join(path, 'import-consumer.mts',), IMPORT_CONSUMER_SOURCE, 'utf8',),
  ],);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { force: true, recursive: true, },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'ESM named exports',
      children: [
        it({
          name: 'declares every name node:stream answers to, so a static import of any of them resolves',
          fn: async () => {
            const undeclared = NODE_STREAM_NAMES.filter((name) => !(name in ENTRY_NAMESPACE),);

            expect(undeclared,).toEqual([],);
          },
        },),
        it({
          name: 'binds each declared name to the value node:stream exposes under it',
          fn: async () => {
            const diverged = NODE_STREAM_NAMES.filter(
              (name) => ENTRY_NAMESPACE[name] !== NODE_STREAM_SURFACE[name],
            );

            expect(diverged,).toEqual([],);
          },
        },),
        it({
          name: 'defaults to and constructs the Readable constructor the README documents, through both loaders',
          fn: async () => {
            expect(ENTRY_NAMESPACE.default,).toBe(NODE_STREAM_SURFACE.Readable,);
            expect(REQUIRED_ENTRY,).toBe(NODE_STREAM_SURFACE.Readable,);

            const EsmReadable = ENTRY_NAMESPACE.default as unknown as new(options?: object,) => object;
            const RequiredReadable = REQUIRED_ENTRY as unknown as new(options?: object,) => object;

            expect(new EsmReadable({ objectMode: true, },),).toBeInstanceOf(NODE_STREAM.Readable,);
            expect(new RequiredReadable({ objectMode: true, },),).toBeInstanceOf(NODE_STREAM.Readable,);
          },
        },),
      ],
    },),
    describe({
      name: 'link time',
      children: [
        it({
          name: 'links one static named import per name node:stream answers to',
          fn: async () => {
            const { stdout, } = await execFileAsync(
              process.execPath,
              ['--input-type=module', '--eval', LINKING_SOURCE,],
              { timeout: CHILD_DEADLINE_MS, },
            );

            expect(stdout.trim(),).toBe(LINKED_MARKER,);
          },
        },),
      ],
    },),
    describe({
      name: 'CommonJS surface',
      children: [
        it({
          name: 'keeps the destructured reads, the Stream module alias, and the constructable default',
          fn: async () => {
            expect(REQUIRED_ENTRY.Writable,).toBe(NODE_STREAM_SURFACE.Writable,);
            expect(REQUIRED_ENTRY.pipeline,).toBe(NODE_STREAM_SURFACE.pipeline,);
            expect(REQUIRED_ENTRY.Stream,).toBe(NODE_STREAM_SURFACE.Stream,);

            const ReadableConstructor = REQUIRED_ENTRY as unknown as new(options?: object,) => object;

            expect(new ReadableConstructor({},),).toBeInstanceOf(NODE_STREAM.Readable,);
          },
        },),
      ],
    },),
    describe({
      name: 'declaration',
      children: [
        it({
          name: 'types a constructable Readable carrying every node:stream property for require and import consumers',
          fn: async () => {
            await using consumer = await makeConsumerFixture();
            const { stderr, stdout, } = await execFileAsync(
              process.execPath,
              [COMPILER_PATH, '--noEmit', '--project', join(consumer.path, 'tsconfig.json',),],
              { cwd: consumer.path, timeout: CHILD_DEADLINE_MS, },
            );

            expect(stdout.trim(),).toBe('',);
            expect(stderr.trim(),).toBe('',);
          },
        },),
      ],
    },),
    describe({
      name: 'deep imports',
      children: [
        it({
          name: 'serves every lib/_stream_*.js subpath the manifest exports, with the class node:stream has',
          fn: async () => {
            await using consumer = await makeConsumerFixture();
            const requireFromConsumer = createRequire(join(consumer.path, 'package.json',),);

            expect(Object.keys(DEEP_PATH_CLASSES,).toSorted(),).toEqual(DEEP_PATH_KEYS,);
            for (const [subpath, expected, ] of Object.entries(DEEP_PATH_CLASSES,)) {
              const resolved: unknown = requireFromConsumer(`${MANIFEST.name}/${subpath.slice(2,)}`,);

              expect(resolved,).toBe(expected,);
            }
          },
        },),
      ],
    },),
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
