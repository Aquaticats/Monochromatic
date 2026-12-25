/**
 Starts `forbidden-strings-test-container` as its Pants tasks do, with stand-ins for Cargo, Podman, Git and rustc, on
 a disposable copy of the repository: no dependency is vendored, no image built and no container started. A person
 reads its exit status and the evidence folder it leaves, so both are read here.

 @module
 */

import assert from 'node:assert/strict';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { test, } from 'node:test';

import {
  type Ending,
  makeRepositoryCopy,
  recordedIn,
  type RepositoryCopy,
  SCANNER,
  startIn,
  writeInto,
  writeStandIns,
} from './repository-copy-for-started-command-tests.ts';

/**
 Git version the fixture image has to report (`snapshot-image.ts`).
 */
const REQUIRED_GIT = 'git version 2.56.0';

/**
 Made-up commit the stand-in Git names.
 */
const HEAD = 'stand-in-head';

/**
 Made-up image the stand-in build writes.
 */
const IMAGE = 'sha256:stand-in-image';

/**
 Exit status Cargo ends with when a test fails.
 */
const TESTS_FAILED = 101;

/**
 Cargo command of the debug tests, which the image runs when no option is given.
 */
const DEBUG_TESTS = [
  'cargo',
  'test',
  '--offline',
  '--locked',
  '--all-targets',
  '--all-features',
  '--',
  '--test-threads=1',
] as const;

/**
 Folder of a copy that holds the build contexts.
 */
const CONTEXTS = `${SCANNER}/node_modules/.monochromatic/forbidden-strings`;

/**
 What a manifest of the evidence holds, as far as these tests read it.
 */
type Manifest = {
  readonly command: readonly string[];
  readonly image: string;
  readonly head: string;
  readonly version: string;
  readonly sources: readonly { readonly path: string; }[];
  readonly tools: Readonly<Record<string, string>>;
};

/**
 What a stand-in recorded: the program, its verb, then its arguments or what it was given.
 */
type Start = readonly unknown[];

/**
 What the stand-in Podman saw of one build.
 */
type Build = {
  readonly network: boolean;
  readonly containerfile: string;
  readonly mapping: string;
};

/**
 Stand-ins for the four programs the command starts. Cargo writes the source mapping `cargo vendor` prints; Podman
 writes the image id, keeps the Containerfile it was given, answers the Git check and ends the verification container
 with `status`.

 @param status - exit status of the verification container

 @returns program bodies by name
 */
function standInsFor(status: number,): Readonly<Record<string, string>> {
  return {
    cargo: `record(['cargo', ...args])
const vendor = args.at(-1)
fs.mkdirSync(vendor, { recursive: true })
process.stdout.write('[source.vendored-sources]\\ndirectory = ' + JSON.stringify(vendor) + '\\n')`,
    git: `record(['git', ...args])
process.stdout.write('${HEAD}\\n')`,
    rustc: `record(['rustc', ...args])
const sysroot = require('node:path').join(process.env.HOME, 'sysroot')
if (args.includes('sysroot')) process.stdout.write(sysroot + '\\n')
else process.stdout.write('rustc stand-in\\n')`,
    podman: `if (args[0] === 'build') {
  const context = args.at(-1)
  record(['podman', 'build', {
    network: args.includes('--network=none'),
    containerfile: fs.readFileSync(context + '/Containerfile', 'utf8'),
    mapping: fs.readFileSync(context + '/cargo-config/config.toml', 'utf8'),
  }])
  fs.writeFileSync(args[args.indexOf('--iidfile') + 1], '${IMAGE}\\n')
} else if (args.at(-1) === '--version') {
  record(['podman', 'git-version', args.at(-3)])
  process.stdout.write('${REQUIRED_GIT}\\n')
} else {
  record(['podman', 'run', args.at(-1)])
  process.stdout.write('the container ran\\n')
  process.exitCode = ${String(status,)}
}`,
  };
}

/**
 Run the command on a fresh copy.

 @param options - command-line arguments

 @param status - exit status of the verification container

 @returns the copy, the stand-ins' record and how the command ended
 */
async function verify({
  options,
  status,
}: {
  readonly options: readonly string[];
  readonly status: number;
},): Promise<{
  readonly copy: RepositoryCopy;
  readonly record: string;
  readonly ended: Ending;
}> {
  /**
   The disposable repository.
   */
  const copy = await makeRepositoryCopy('test-container',);
  /**
   The command's whole `PATH`.
   */
  const programs = join(copy.root, 'programs',);
  /**
   Record of the stand-ins' starts.
   */
  const record = join(copy.root, 'asked.jsonl',);
  await Promise.all([
    writeInto({
      path: join(copy.root, 'sysroot/bin/rustc',),
      content: 'stand-in',
    },),
    writeInto({
      path: join(copy.root, 'sysroot/lib/stand-in.so',),
      content: 'stand-in',
    },),
    writeStandIns({
      folder: programs,
      record,
      bodies: standInsFor(status,),
    },),
  ],);
  /**
   How the command ended.
   */
  const ended = await startIn({
    repository: copy.root,
    script: 'bin/test-container.ts',
    args: options,
    programs,
  },);
  return {
    copy,
    record,
    ended,
  };
}

/**
 The one evidence folder of a copy.

 @param root - root of the copy

 @returns the folder
 */
async function evidenceOf(root: string,): Promise<string> {
  /**
   Folder of all evidence folders.
   */
  const verification = join(root, SCANNER, 'target/verification',);
  /**
   The evidence folders, of which there must be one.
   */
  const [name = '', ...others] = await readdir(verification,);
  assert.notEqual(name, '',);
  assert.deepEqual(others, [],);
  return join(verification, name,);
}

/**
 The manifest of an evidence folder.

 @param evidence - evidence folder

 @returns the manifest
 */
async function manifestOf(evidence: string,): Promise<Manifest> {
  return JSON.parse(await readFile(join(evidence, 'manifest.json',), 'utf8',),) as Manifest;
}

/**
 The exit record of an evidence folder.

 @param evidence - evidence folder

 @returns the parsed file
 */
async function exitOf(evidence: string,): Promise<unknown> {
  return JSON.parse(await readFile(join(evidence, 'exit.json',), 'utf8',),);
}

void test('the debug tests run in the built image and leave their evidence, and the build context goes', async () => {
  const { copy, record, ended, } = await verify({
    options: [],
    status: 0,
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 0, ended.stderr,);
  const evidence = await evidenceOf(copy.root,);
  assert.ok(ended.stdout.includes(`Scanner test evidence: ${evidence}\n`,), ended.stdout,);
  const manifest = await manifestOf(evidence,);
  assert.deepEqual(manifest.command, DEBUG_TESTS,);
  assert.equal(manifest.image, IMAGE,);
  assert.equal(manifest.head, HEAD,);
  assert.equal(manifest.version, REQUIRED_GIT,);
  assert.ok(manifest.sources.some(function isScannerSource(source,): boolean {
    return source.path === `${SCANNER}/src/lib.rs`;
  },),);
  assert.deepEqual(await exitOf(evidence,), {
    status: 0,
    signal: null,
  },);
  assert.equal(await readFile(join(evidence, 'stdout.log',), 'utf8',), 'the container ran\n',);
  const asked = await recordedIn(record,) as readonly Start[];
  assert.deepEqual(
    asked.map(function programAndVerb(start,): string {
      return start.slice(0, 2,)
        .join(' ',);
    },),
    ['cargo vendor', 'podman build', 'podman git-version', 'git -C', 'podman run',],
  );
  const build = asked[1]?.[2] as Build;
  assert.equal(build.network, true,);
  assert.ok(build.containerfile.includes(`CMD ${JSON.stringify(DEBUG_TESTS,)}\n`,), build.containerfile,);
  assert.ok(build.mapping.includes('directory = "/work/vendor"',), build.mapping,);
  assert.equal(asked[4]?.[2], IMAGE,);
  assert.deepEqual(await readdir(join(copy.root, CONTEXTS,),), [],);
},);

void test('a failing release run fails, keeps its status in the evidence and still removes the build context', async () => {
  const { copy, record, ended, } = await verify({
    options: ['--release',],
    status: TESTS_FAILED,
  },);
  await using _cleanup = copy;
  const evidence = await evidenceOf(copy.root,);
  assert.equal(ended.status, 1,);
  assert.ok(
    ended.stderr.includes(`ScannerVerificationError: Verification exited ${String(TESTS_FAILED,)}; inspect ${evidence}.`,),
    ended.stderr,
  );
  assert.deepEqual(await exitOf(evidence,), {
    status: TESTS_FAILED,
    signal: null,
  },);
  const manifest = await manifestOf(evidence,);
  assert.deepEqual(manifest.command, ['cargo', 'test', '--release', ...DEBUG_TESTS.slice(2,),],);
  assert.equal((await recordedIn(record,)).at(-1,)?.toString(), ['podman', 'run', IMAGE,].toString(),);
  assert.deepEqual(await readdir(join(copy.root, CONTEXTS,),), [],);
},);

void test('the Clippy run carries the host toolchain into the image', async () => {
  const { copy, record, ended, } = await verify({
    options: ['--clippy',],
    status: 0,
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 0, ended.stderr,);
  const evidence = await evidenceOf(copy.root,);
  assert.ok(ended.stdout.includes(`Scanner clippy evidence: ${evidence}\n`,), ended.stdout,);
  const manifest = await manifestOf(evidence,);
  assert.deepEqual(manifest.command.slice(0, 2,), ['cargo', 'clippy',],);
  assert.equal(manifest.tools.rustc, 'rustc stand-in',);
  const asked = await recordedIn(record,) as readonly Start[];
  const build = asked.find(function isBuild([program, verb,],): boolean {
    return (program === 'podman') && (verb === 'build');
  },)?.[2] as Build;
  assert.ok(build.containerfile.includes('COPY toolchain /toolchain\n',), build.containerfile,);
},);

void test('an unknown or second option is refused before anything is started or written', async () => {
  await Promise.all([['--debug',], ['--clippy', '--release',],].map(async function refused(options,) {
    const { copy, record, ended, } = await verify({
      options,
      status: 0,
    },);
    await using _cleanup = copy;
    assert.equal(ended.status, 1,);
    assert.ok(
      ended.stderr.includes('ScannerVerificationError: Only --clippy or --release is accepted.',),
      ended.stderr,
    );
    assert.deepEqual(await recordedIn(record,), [],);
    await assert.rejects(readdir(join(copy.root, SCANNER, 'target',),), { code: 'ENOENT', },);
  },),);
},);
