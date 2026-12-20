/**
 Runtime and declaration behavior of the node-domexception shim.

 The runtime export is `globalThis.DOMException` itself. The declaration must let a TypeScript consumer use the
 constructor as the DOMException constructor: assigning an instance to `globalThis.DOMException`, reading `code`, and
 reading the static error-code constants. The declaration case compiles a disposable consumer through both module
 systems, so a declaration that types construction as plain `Error` fails here instead of in a consumer.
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

import ShimDOMException from './index.cjs';

//region Fixtures

/** Ceiling for a child process that starts Node or the workspace compiler; a hang must fail the case, not the suite. */
const CHILD_DEADLINE_MS = 60_000;

/** Fixture directory and its async dispose, removed when the case ends. */
type ConsumerFixture = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/** The package manifest, whose `name` a consumer imports through its `node_modules` link. */
const MANIFEST = JSON.parse(
  await readFile(new URL('package.json', import.meta.url,), 'utf8',),
) as { name: string };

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

/** Subprocess adapter that keeps Node's declared `execFile` promise contract. */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/** `execFile` as a promise, so a case awaits the child's output instead of a callback. */
const execFileAsync = promisifyExecFile(execFile,);

/** Fixture tsconfig: both module systems with the DOM declarations the platform constructor has. */
const CONSUMER_TSCONFIG = {
  compilerOptions: {
    esModuleInterop: true,
    lib: ['esnext', 'dom',],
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

/** Import-side consumer source; the default binding an ESM consumer writes. */
const IMPORT_CONSUMER_SOURCE = `import ShimDOMException from ${JSON.stringify(MANIFEST.name,)};

const asDom: globalThis.DOMException = new ShimDOMException('message', 'Name');
const code: number = new ShimDOMException('message').code;
const name: string = new ShimDOMException('message').name;
const message: string = new ShimDOMException('message').message;
const sized: number = ShimDOMException.INDEX_SIZE_ERR;
const domStringSized: number = ShimDOMException.DOMSTRING_SIZE_ERR;
const constructorType: typeof globalThis.DOMException = ShimDOMException;
const roundTripped: typeof ShimDOMException = globalThis.DOMException;
console.log(asDom, code, name, message, sized, domStringSized, constructorType, roundTripped);
`;

/** Require-side consumer source; `import = require` is the typed CommonJS load. */
const REQUIRE_CONSUMER_SOURCE = `import ShimDOMException = require(${JSON.stringify(MANIFEST.name,)});

const asDom: globalThis.DOMException = new ShimDOMException('message', 'Name');
const code: number = new ShimDOMException('message').code;
const constructorType: typeof globalThis.DOMException = ShimDOMException;
const roundTripped: typeof ShimDOMException = globalThis.DOMException;
console.log(asDom, code, constructorType, roundTripped);
`;

/**
 Creates a disposable consumer package that resolves the shim by its manifest name, as a workspace consumer does.

 @returns Fixture root and an async dispose that removes it
 */
async function makeConsumerFixture(): Promise<ConsumerFixture> {
  const path = await mkdtemp(join(scratchRoot(), 'node-domexception-shim-consumer-',),);
  const packageLink = join(path, 'node_modules', ...MANIFEST.name.split('/',),);
  await mkdir(dirname(packageLink,), { recursive: true, },);
  await Promise.all([
    symlink(PACKAGE_DIRECTORY, packageLink, 'dir',),
    symlink(NODE_TYPES_DIRECTORY, join(path, 'node_modules', '@types',), 'dir',),
    writeFile(
      join(path, 'package.json',),
      `${JSON.stringify({ name: 'node-domexception-shim-consumer', private: true, type: 'module', }, undefined, 2,)}\n`,
      'utf8',
    ),
    writeFile(
      join(path, 'tsconfig.json',),
      `${JSON.stringify(CONSUMER_TSCONFIG, undefined, 2,)}\n`,
      'utf8',
    ),
    writeFile(join(path, 'import-consumer.mts',), IMPORT_CONSUMER_SOURCE, 'utf8',),
    writeFile(join(path, 'require-consumer.cts',), REQUIRE_CONSUMER_SOURCE, 'utf8',),
  ],);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { force: true, recursive: true, },);
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'runtime export',
      children: [
        it({
          name: 'is the platform DOMException constructor itself',
          fn: async () => {
            expect(ShimDOMException,).toBe(globalThis.DOMException,);
          },
        },),
        it({
          name: 'constructs a DOMException carrying name, message, code and the static error-code constants',
          fn: async () => {
            const error = new ShimDOMException('bad message', 'BadThingsError',);

            expect(error,).toBeInstanceOf(globalThis.DOMException,);
            expect(error.name,).toBe('BadThingsError',);
            expect(error.message,).toBe('bad message',);
            expect(Reflect.get(error, 'code',),).toBe(0,);
            expect(ShimDOMException.INDEX_SIZE_ERR,).toBe(globalThis.DOMException.INDEX_SIZE_ERR,);
            expect(ShimDOMException.DOMSTRING_SIZE_ERR,).toBe(globalThis.DOMException.DOMSTRING_SIZE_ERR,);
          },
        },),
      ],
    },),
    describe({
      name: 'declaration',
      children: [
        it({
          name: 'types construction as DOMException with code and statics for require and import consumers',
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
          timeout: CHILD_DEADLINE_MS,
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
