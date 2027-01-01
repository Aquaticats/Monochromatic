#!/usr/bin/env node
/**
 Builds this package's local asg container image when it is missing or its
 Containerfile or base image changed.
 
 The image build takes about two and a half minutes on two CPUs, so the asg
 crate build is a separate cached layer in `Containerfile`.
 */
import {
  execFile,
} from 'node:child_process';
import {
  resolve,
} from 'node:path';
import {
  promisify,
} from 'node:util';

import {
  imageBuildLimitArguments,
} from '@monochromatic-dev/container-limit-core/ts';

import {
  ASG_IMAGE,
} from '../src/asg.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`; see
 `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 `execFile` with a promise result, which never goes through a shell.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Bytes in one kilobyte for output buffer sizing.
 */
const KILOBYTE_BYTES = 1_024;

/**
 Bytes in one mebibyte for output buffer sizing.
 */
const MEGABYTE_BYTES = KILOBYTE_BYTES * KILOBYTE_BYTES;

/**
 Size of the image build output buffer in mebibytes.
 */
const BUILD_OUTPUT_BUFFER_MEGABYTES = 8;

/**
 Output buffer size of the image build helper.
 */
const BUILD_OUTPUT_BUFFER_BYTES = BUILD_OUTPUT_BUFFER_MEGABYTES * MEGABYTE_BYTES;

/**
 Bound of the image build: this image built under 3 GiB and two CPUs in
 146 seconds; the same bound is passed to the build helper below.
 */
const ASG_IMAGE_BUILD_BOUNDS = {
  memory: '3g',
  cpus: 2,
} as const;

/**
 Package directory that holds `Containerfile`.
 */
const packageDirectory = resolve(
  import.meta.dirname,
  '..',
);

/**
 Repository root, read from the package's location.
 */
const repositoryRoot = resolve(
  packageDirectory,
  '..',
  '..',
  '..',
);

/**
 Base image build argument printed by the repository's CachyOS resolver.
 */
const {
  stdout: cachyosOutput,
} = await execFileAsync(
  'node',
  [
    resolve(
      repositoryRoot,
      'package/test-harness/core-matrix/src/bin/cachyos-image.ts',
    ),
    '--image-name',
    'terminal-recording-readme-images',
    '--build-argument',
  ],
  { encoding: 'utf8', },
);

/**
 Trimmed base image build argument.
 */
const cachyosArgument = cachyosOutput
  .trim();

/**
 Base image name after its `CACHYOS_IMAGE=` prefix.
 */
const baseImage = cachyosArgument.slice(cachyosArgument.indexOf('=',) + 1,);

/**
 Build helper that skips an image whose inputs label is current.
 */
const helperPath = resolve(
  repositoryRoot,
  'package/test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts',
);

/**
 Bounding flags derived from the build memory and CPU limits.
 */
const boundingFlags = imageBuildLimitArguments(ASG_IMAGE_BUILD_BOUNDS,)
  .map(function boundingFlag(flag: string,): string {
    return `--bounding-flag=${flag}`;
  },);

/**
 Finished image build helper invocation.
 */
const finished = await execFileAsync(
  'node',
  [
    helperPath,
    '--image',
    ASG_IMAGE,
    '--containerfile',
    resolve(
      packageDirectory,
      'Containerfile',
    ),
    '--context',
    packageDirectory,
    '--base-image',
    baseImage,
    ...boundingFlags,
    '--',
    '--build-arg',
    cachyosArgument,
  ],
  {
    cwd: packageDirectory,
    encoding: 'utf8',
    env: {
      ...process.env,
      TMPDIR: '/dev/shm',
    },
    maxBuffer: BUILD_OUTPUT_BUFFER_BYTES,
  },
);
process.stdout
  .write(finished.stdout,);
process.stderr
  .write(finished.stderr,);
