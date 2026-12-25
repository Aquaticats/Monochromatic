// Starts `forbidden-strings-test-container` as its Pants tasks do, with stand-ins for Cargo, Podman, Git and rustc.
// What: the command runs on a disposable copy of the repository; no dependency is vendored, no image built and no
// container started.
// Why: a person reads its exit status and the evidence folder it leaves, so both are read here.
import assert from 'node:assert/strict';
import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { test } from 'node:test';
import {
  makeRepositoryCopy,
  recordedIn,
  SCANNER,
  startIn,
  writeInto,
  writeStandIns,
} from './repository-copy-for-started-command-tests.ts';

/** Git version the fixture image has to report (`snapshot-image.ts`). */
const REQUIRED_GIT = 'git version 2.56.0';

/** Made-up commit the stand-in Git names. */
const HEAD = 'stand-in-head';

/** Made-up image the stand-in build writes. */
const IMAGE = 'sha256:stand-in-image';

/** Exit status Cargo ends with when a test fails. */
const TESTS_FAILED = 101;

/**
 * Stand-ins for the four programs the command starts. Cargo writes the source mapping `cargo vendor` prints; Podman
 * writes the image id, keeps the Containerfile it was given, answers the Git check and ends the verification
 * container with `status`.
 */
function standInsFor(status: number): Readonly<Record<string, string>> {
  return {
    cargo: `record(['cargo', ...args])
const vendor = args.at(-1)
fs.mkdirSync(vendor, { recursive: true })
process.stdout.write('[source.vendored-sources]\\ndirectory = ' + JSON.stringify(vendor) + '\\n')`,
    git: `record(['git', ...args])
process.stdout.write('${HEAD}\\n')`,
    rustc: `record(['rustc', ...args])
const path = require('node:path')
const sysroot = path.join(process.env.HOME, 'sysroot')
if (args.includes('sysroot')) process.stdout.write(sysroot + '\\n')
else process.stdout.write('rustc stand-in\\n')`,
    podman: `if (args[0] === 'build') {
  const context = args.at(-1)
  record(['podman', 'build', { network: args.includes('--network=none'), containerfile: fs.readFileSync(context + '/Containerfile', 'utf8'), mapping: fs.readFileSync(context + '/cargo-config/config.toml', 'utf8') }])
  fs.writeFileSync(args[args.indexOf('--iidfile') + 1], '${IMAGE}\\n')
} else if (args.at(-1) === '--version') {
  record(['podman', 'git-version', args.at(-3)])
  process.stdout.write('${REQUIRED_GIT}\\n')
} else {
  record(['podman', 'run', args.at(-1)])
  process.stdout.write('the container ran\\n')
  process.exitCode = ${status}
}`,
  };
}

/** Run the command on a fresh copy and read what it left. */
async function verify({ options, status }: { readonly options: readonly string[]; readonly status: number }) {
  const copy = await makeRepositoryCopy('test-container');
  const programs = join(copy.root, 'programs');
  const record = join(copy.root, 'asked.jsonl');
  await writeInto({ path: join(copy.root, 'sysroot/bin/rustc'), content: 'stand-in' });
  await writeInto({ path: join(copy.root, 'sysroot/lib/stand-in.so'), content: 'stand-in' });
  await writeStandIns({ folder: programs, record, bodies: standInsFor(status) });
  const ended = await startIn({ repository: copy.root, script: 'bin/test-container.ts', args: options, programs });
  return { copy, record, ended };
}

/** The one evidence folder of a copy. */
async function evidenceOf(root: string): Promise<string> {
  const verification = join(root, SCANNER, 'target/verification');
  const [name, ...others] = await readdir(verification);
  assert.deepEqual(others, []);
  assert.ok(name !== undefined);
  return join(verification, name);
}

/** The JSON of one evidence file. */
async function evidenceJson({ evidence, file }: { readonly evidence: string; readonly file: string }) {
  return JSON.parse(await readFile(join(evidence, file), 'utf8'));
}

void test('the debug tests run in the built image and leave their evidence, and the build context goes', async () => {
  const { copy, record, ended } = await verify({ options: [], status: 0 });
  await using _cleanup = copy;
  assert.equal(ended.status, 0, ended.stderr);
  const evidence = await evidenceOf(copy.root);
  assert.ok(ended.stdout.includes(`Scanner test evidence: ${evidence}\n`), ended.stdout);
  const command = ['cargo', 'test', '--offline', '--locked', '--all-targets', '--all-features', '--', '--test-threads=1'];
  const manifest = await evidenceJson({ evidence, file: 'manifest.json' });
  assert.deepEqual(manifest.command, command);
  assert.equal(manifest.image, IMAGE);
  assert.equal(manifest.head, HEAD);
  assert.equal(manifest.version, REQUIRED_GIT);
  assert.ok(manifest.sources.some(function isScannerSource(source: { readonly path: string }) {
    return source.path === `${SCANNER}/src/lib.rs`;
  }));
  assert.deepEqual(await evidenceJson({ evidence, file: 'exit.json' }), { status: 0, signal: null });
  assert.equal(await readFile(join(evidence, 'stdout.log'), 'utf8'), 'the container ran\n');
  const asked = await recordedIn(record) as readonly [string, string, ...unknown[]][];
  assert.deepEqual(asked.map(function programAndVerb([program, verb]) {
    return `${program} ${verb}`;
  }), ['cargo vendor', 'podman build', 'podman git-version', 'git -C', 'podman run']);
  const build = asked[1]?.[2] as { network: boolean; containerfile: string; mapping: string };
  assert.equal(build.network, true);
  assert.ok(build.containerfile.includes(`CMD ${JSON.stringify(command)}\n`), build.containerfile);
  assert.ok(build.mapping.includes('directory = "/work/vendor"'), build.mapping);
  assert.equal(asked[4]?.[2], IMAGE);
  assert.deepEqual(await readdir(join(copy.root, SCANNER, 'node_modules/.monochromatic/forbidden-strings')), []);
});

void test('a failing release run fails, keeps its status in the evidence and still removes the build context', async () => {
  const { copy, record, ended } = await verify({ options: ['--release'], status: TESTS_FAILED });
  await using _cleanup = copy;
  const evidence = await evidenceOf(copy.root);
  assert.equal(ended.status, 1);
  assert.ok(
    ended.stderr.includes(`ScannerVerificationError: Verification exited ${TESTS_FAILED}; inspect ${evidence}.`),
    ended.stderr,
  );
  assert.deepEqual(await evidenceJson({ evidence, file: 'exit.json' }), { status: TESTS_FAILED, signal: null });
  const manifest = await evidenceJson({ evidence, file: 'manifest.json' });
  assert.deepEqual(manifest.command.slice(0, 3), ['cargo', 'test', '--release']);
  assert.equal((await recordedIn(record)).length, 5);
  assert.deepEqual(await readdir(join(copy.root, SCANNER, 'node_modules/.monochromatic/forbidden-strings')), []);
});

void test('the Clippy run carries the host toolchain into the image', async () => {
  const { copy, record, ended } = await verify({ options: ['--clippy'], status: 0 });
  await using _cleanup = copy;
  assert.equal(ended.status, 0, ended.stderr);
  const evidence = await evidenceOf(copy.root);
  assert.ok(ended.stdout.includes(`Scanner clippy evidence: ${evidence}\n`), ended.stdout);
  const manifest = await evidenceJson({ evidence, file: 'manifest.json' });
  assert.deepEqual(manifest.command.slice(0, 2), ['cargo', 'clippy']);
  assert.equal(manifest.tools.rustc, 'rustc stand-in');
  const asked = await recordedIn(record) as readonly [string, string, ...unknown[]][];
  const build = asked.find(function isBuild([program, verb]) {
    return program === 'podman' && verb === 'build';
  })?.[2] as { containerfile: string };
  assert.ok(build.containerfile.includes('COPY toolchain /toolchain\n'), build.containerfile);
});

void test('an unknown or second option is refused before anything is started or written', async () => {
  for (const options of [['--debug'], ['--clippy', '--release']]) {
    const { copy, record, ended } = await verify({ options, status: 0 });
    await using _cleanup = copy;
    assert.equal(ended.status, 1);
    assert.ok(
      ended.stderr.includes('ScannerVerificationError: Only --clippy or --release is accepted.'),
      ended.stderr,
    );
    assert.deepEqual(await recordedIn(record), []);
    await assert.rejects(readdir(join(copy.root, SCANNER, 'target')), { code: 'ENOENT' });
  }
});
