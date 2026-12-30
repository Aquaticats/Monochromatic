/**
 Tests that the recording image reference comes from one checkout's build inputs
 and that two checkouts with different Containerfiles build in turn without
 replacing each other's image.
 */

import {
  spawn,
} from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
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
  defaultRecordingImage,
  RECORDING_IMAGE_REPOSITORY,
  recordingImageBuildPlan,
  recordingImageBuilderArguments,
} from '../dist/final/node/index.mjs';

/**
 Repository root holding the shared image builder this test runs for both checkouts.
 */
const repositoryRoot = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Length of the SHA-256 hex digest in a recording image tag.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Hex digits of a SHA-256 digest.
 */
const HEX_DIGITS = '0123456789abcdef';

/**
 Fixture padding value for checksums that are not the subject of this test.
 */
const FIXTURE_CHECKSUM = 'a'.repeat(
  SHA256_HEX_LENGTH,
);

/**
 Stand-in for the CachyOS image resolver in each fixture checkout.
 */
const FAKE_CACHYOS_RESOLVER = "process.stdout.write('CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest\\n');\n";

/**
 Stand-in for `podman` that keeps built images in a JSON state file named by `FAKE_PODMAN_STATE`.
 */
const FAKE_PODMAN = `#!/usr/bin/env node
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
const stateFile = process.env.FAKE_PODMAN_STATE ?? '';
const args = process.argv.slice(2);
const state = existsSync(stateFile)
  ? JSON.parse(readFileSync(stateFile, 'utf8'))
  : { images: {}, nextId: 1 };
if (args[0] === 'image' && args[1] === 'exists') {
  process.exit(Object.hasOwn(state.images, args[2] ?? '') ? 0 : 1);
}
if (args[0] === 'image' && args[1] === 'inspect') {
  const format = args[3] ?? '';
  const image = args[4] ?? '';
  const entry = state.images[image];
  if (entry === undefined) {
    console.error('image not known: ' + image);
    process.exit(1);
  }
  if (format === '{{.Id}}') {
    console.log(entry.id);
    process.exit(0);
  }
  const labelName = format.split('"')[1] ?? '';
  console.log(entry.labels[labelName] ?? '');
  process.exit(0);
}
if (args[0] === 'build') {
  const tag = args[args.indexOf('--tag') + 1] ?? '';
  const label = args[args.indexOf('--label') + 1] ?? '';
  const separator = label.indexOf('=');
  const labels = {};
  if (separator !== -1) labels[label.slice(0, separator)] = label.slice(separator + 1);
  state.images[tag] = {
    id: 'sha256:' + String(state.nextId).padStart(64, '0'),
    labels,
  };
  state.nextId += 1;
  writeFileSync(stateFile, JSON.stringify(state));
  process.exit(0);
}
console.error('fake podman: unknown arguments ' + args.join(' '));
process.exit(2);
`;

/**
 Lock document with the three linux-x64 artifacts and Rust version the image build reads.
 */
const LOCK_DOCUMENT = JSON.stringify({
  tools: {
    node: {
      artifacts: {
        'linux-x64': {
          url: 'https://example.invalid/node.tar.gz',
          sha256: FIXTURE_CHECKSUM,
        },
      },
    },
    asciinema: {
      artifacts: {
        'linux-x64': {
          url: 'https://example.invalid/asciinema',
          sha256: FIXTURE_CHECKSUM,
        },
      },
    },
    pwsh: {
      artifacts: {
        'linux-x64': {
          url: 'https://example.invalid/pwsh.tar.gz',
          sha256: FIXTURE_CHECKSUM,
        },
      },
    },
    rust: {
      version: 'nightly-fixture',
    },
  },
},);

/**
 pnpm lock holding the two node modules whose tarballs the image installs.
 */
const PNPM_LOCK = [
  'packages:',
  '',
  '  node-pty@1.1.0:',
  '    resolution: {integrity: sha512-fixture-pty, tarball: https://example.invalid/node-pty.tgz}',
  '',
  '  node-addon-api@7.1.1:',
  '    resolution: {integrity: sha512-fixture-addon, tarball: https://example.invalid/node-addon-api.tgz}',
  '',
].join('\n',);

/**
 Whether a character is a lowercase hexadecimal digit.

 @param character - character to inspect

 @returns whether the character is in `0` to `9` or `a` to `f`
 */
function isLowercaseHexDigit(character: string,): boolean {
  return HEX_DIGITS.includes(character,);
}

/**
 Writes one fixture checkout with its own Containerfile and the lock files the build reads.

 @param root - fixture checkout root
 @param containerfileText - Containerfile text of this checkout
 */
async function writeCheckout({
  root,
  containerfileText,
}: {
  readonly root: string;
  readonly containerfileText: string;
},): Promise<void> {
  /**
   Recorder package folder inside the fixture checkout.
   */
  const packageDirectory = join(
    root,
    'package',
    'terminal-recording',
    'recorder',
  );
  await mkdir(
    join(packageDirectory, 'node_modules',),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'package',
      'test-harness',
      'core-matrix',
      'src',
      'bin',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(packageDirectory, 'Containerfile',),
    containerfileText,
    'utf8',
  );
  await writeFile(
    join(root, 'chromapm.lock.json',),
    LOCK_DOCUMENT,
    'utf8',
  );
  await writeFile(
    join(root, 'pnpm-lock.yaml',),
    PNPM_LOCK,
    'utf8',
  );
  await writeFile(
    join(
      root,
      'package',
      'test-harness',
      'core-matrix',
      'src',
      'bin',
      'cachyos-image.ts',
    ),
    FAKE_CACHYOS_RESOLVER,
    'utf8',
  );
}

/**
 Runs the repository's shared image builder for one fixture build plan.

 @param plan - build plan of one fixture checkout
 @param podmanDirectory - directory holding the fake podman first on PATH
 * @param stateFile - JSON state the fake podman reads and writes
 */
async function runSharedBuilder({
  plan,
  podmanDirectory,
  stateFile,
}: {
  readonly plan: Awaited<ReturnType<typeof recordingImageBuildPlan>>;
  readonly podmanDirectory: string;
  readonly stateFile: string;
},): Promise<void> {
  /**
   Shared image builder program in the repository.
   */
  const sharedBuilder = join(
    repositoryRoot,
    'package/test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts',
  );
  /**
   Builder child process.
   */
  const child = spawn(
    process.execPath,
    [
      sharedBuilder,
      ...recordingImageBuilderArguments({
        plan,
        boundingFlags: [],
      },),
    ],
    {
      cwd: plan.contextDirectory,
      env: {
        ...process.env,
        PATH: `${podmanDirectory}:${dirname(process.execPath,)}`,
        FAKE_PODMAN_STATE: stateFile,
      },
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  /**
   Combined output reported when the builder fails.
   */
  const output: string[] = [];
  child.stdout.setEncoding('utf8',);
  child.stderr.setEncoding('utf8',);
  child.stdout.on(
    'data',
    function onStdout(chunk: string,): void {
      output.push(chunk,);
    },
  );
  child.stderr.on(
    'data',
    function onStderr(chunk: string,): void {
      output.push(chunk,);
    },
  );
  /**
   Outcome of the builder child.
   */
  const outcome = Promise.withResolvers<{
    readonly code: number | null;
  }>();
  child.once(
    'error',
    function onError(error,): void {
      outcome.resolve({ code: null, },);
      output.push(String(error,),);
    },
  );
  child.once(
    'close',
    function onClose(code,): void {
      outcome.resolve({ code, },);
    },
  );
  /**
   Finished builder child.
   */
  const finished = await outcome.promise;
  if (finished.code !== 0) {
    throw new Error(
      `shared image builder failed with status ${String(finished.code,)}: ${output.join('',)}`,
    );
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: recordingImageBuildPlan.name,
      children: [
        it({
          name: 'gives two checkouts with different Containerfiles separate tags and builds each in turn without replacing the other',
          timeout: 60_000,
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'recording-image-checkouts-',),
            );
            /**
             First fixture checkout.
             */
            const firstRoot = join(directory.path, 'first',);
            /**
             Second fixture checkout.
             */
            const secondRoot = join(directory.path, 'second',);
            await writeCheckout({
              root: firstRoot,
              containerfileText: 'FROM cachyos\nLABEL checkout="first"\n',
            },);
            await writeCheckout({
              root: secondRoot,
              containerfileText: 'FROM cachyos\nLABEL checkout="second"\n',
            },);
            /**
             First checkout's build plan.
             */
            const firstPlan = await recordingImageBuildPlan({
              repositoryRoot: firstRoot,
            },);
            /**
             Second checkout's build plan.
             */
            const secondPlan = await recordingImageBuildPlan({
              repositoryRoot: secondRoot,
            },);
            expect(firstPlan.reference.startsWith(`${RECORDING_IMAGE_REPOSITORY}:`),).toBe(true,);
            expect(secondPlan.reference.startsWith(`${RECORDING_IMAGE_REPOSITORY}:`),).toBe(true,);
            expect(firstPlan.reference,).not.toBe(secondPlan.reference,);
            /**
             Tag text of the first checkout.
             */
            const firstTag = firstPlan.reference.slice(
              RECORDING_IMAGE_REPOSITORY.length + 1,
            );
            expect(firstTag,).toHaveLength(SHA256_HEX_LENGTH,);
            expect(firstTag.split('',).every(isLowercaseHexDigit,),).toBe(true,);
            expect(await defaultRecordingImage({ checkoutRoot: firstRoot, },),).toBe(
              firstPlan.reference,
            );
            expect(await defaultRecordingImage({ checkoutRoot: secondRoot, },),).toBe(
              secondPlan.reference,
            );
            /**
             Directory holding the fake podman first on PATH.
             */
            const podmanDirectory = join(directory.path, 'bin',);
            await mkdir(podmanDirectory, { recursive: true, },);
            /**
             Fake podman executable path.
             */
            const fakePodmanPath = join(podmanDirectory, 'podman',);
            await writeFile(fakePodmanPath, FAKE_PODMAN, 'utf8',);
            await chmod(fakePodmanPath, 0o755,);
            /**
             State file the fake podman records images in.
             */
            const stateFile = join(directory.path, 'fake-podman-state.json',);
            await runSharedBuilder({
              plan: firstPlan,
              podmanDirectory,
              stateFile,
            },);
            await runSharedBuilder({
              plan: secondPlan,
              podmanDirectory,
              stateFile,
            },);
            /**
             Images the fake podman recorded, by tag.
             */
            const state = JSON.parse(
              await readFile(stateFile, 'utf8',),
            ) as {
              readonly images: Readonly<Record<
                string,
                {
                  readonly id: string
                }
              >>
            };
            expect(Object.hasOwn(state.images, firstPlan.reference,),).toBe(true,);
            expect(Object.hasOwn(state.images, secondPlan.reference,),).toBe(true,);
            expect(
              Object.hasOwn(state.images, `${RECORDING_IMAGE_REPOSITORY}:latest`,),
            ).toBe(false,);
            expect(state.images[firstPlan.reference]?.id,).not.toBe(
              state.images[secondPlan.reference]?.id,
            );
          },
        },),
      ],
    },),
  ],
},);
