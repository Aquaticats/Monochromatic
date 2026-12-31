/**
 Podman build arguments of the recording image, read from one checkout.
 */

import {
  execFile,
} from 'node:child_process';
import {
  join,
} from 'node:path';
import {
  promisify,
} from 'node:util';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  readRecordingImageLockInputs,
} from './recording-image-locked-inputs.ts';

/**
 Repository path of the CachyOS base image resolver command.
 */
const CACHYOS_RESOLVER_PATH =
  'package/test-harness/core-matrix/src/bin/cachyos-image.ts';

/**
 Image name the CachyOS resolver logs with its refusal.
 */
const CACHYOS_IMAGE_NAME = 'terminal-recording';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 `execFile` with a promise result, which never goes through a shell.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Asks the repository's CachyOS resolver for this host's base image build argument.

 @param repositoryRoot - checkout root holding the resolver command

 @returns `CACHYOS_IMAGE=<image>` for the host CPU level

 @example
 ```ts
 const baseImageArgument = await resolveBaseImageArgument('/repo');
 ```
 */
async function resolveBaseImageArgument(repositoryRoot: string,): Promise<string> {
  /**
   Resolver command inside the checkout.
   */
  const resolverPath = join(
    repositoryRoot,
    CACHYOS_RESOLVER_PATH,
  );
  try {
    /**
     Finished resolver run with both output streams captured.
     */
    const finished = await execFileAsync(
      process.execPath,
      [
        resolverPath,
        '--image-name',
        CACHYOS_IMAGE_NAME,
        '--build-argument',
      ],
      { encoding: 'utf8', },
    );
    /**
     Trimmed base image argument.
     */
    const argument = finished.stdout
      .trim();
    if (argument.length === 0) {
      throw new RecordingEnvironmentError(
        `${resolverPath} printed no base image argument`,
      );
    }
    return argument;
  }
  catch (error) {
    if (error instanceof RecordingEnvironmentError)
      throw error;
    throw new RecordingEnvironmentError(
      `cannot resolve the CachyOS base image: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Builds the `podman build` arguments from one checkout's lock files and base image.

 @param repositoryRoot - checkout root holding both lock files and the resolver

 @returns build arguments passed after `--` to the shared image builder

 @example
 ```ts
 const buildArguments = await recordingImageBuildArguments({ repositoryRoot: '/repo' });
 ```
 */
export async function recordingImageBuildArguments({
  repositoryRoot,
}: {
  readonly repositoryRoot: string;
},): Promise<readonly string[]> {
  /**
   Locked inputs read from this checkout.
   */
  const locked = await readRecordingImageLockInputs(repositoryRoot,);
  /**
   Locked inputs unpacked for the build argument list.
   */
  const {
    artifacts: {
      node: nodeArtifact,
      asciinema: asciinemaArtifact,
      pwsh: pwshArtifact,
    },
    nodePty,
    nodeAddonApi,
    rustToolchain,
  } = locked;
  /**
   CachyOS base image build argument for this host.
   */
  const baseImageArgument = await resolveBaseImageArgument(repositoryRoot,);
  return [
    '--http-proxy=false',
    '--build-arg',
    baseImageArgument,
    '--build-arg',
    `NODE_ARCHIVE_URL=${nodeArtifact.url}`,
    '--build-arg',
    `NODE_ARCHIVE_SHA256=${nodeArtifact.sha256}`,
    '--build-arg',
    `ASCIINEMA_URL=${asciinemaArtifact.url}`,
    '--build-arg',
    `ASCIINEMA_SHA256=${asciinemaArtifact.sha256}`,
    '--build-arg',
    `PWSH_ARCHIVE_URL=${pwshArtifact.url}`,
    '--build-arg',
    `PWSH_ARCHIVE_SHA256=${pwshArtifact.sha256}`,
    '--build-arg',
    `NODE_PTY_URL=${nodePty.tarball}`,
    '--build-arg',
    `NODE_PTY_INTEGRITY=${nodePty.integrity}`,
    '--build-arg',
    `NODE_ADDON_API_URL=${nodeAddonApi.tarball}`,
    '--build-arg',
    `NODE_ADDON_API_INTEGRITY=${nodeAddonApi.integrity}`,
    '--build-arg',
    `RUST_TOOLCHAIN_VERSION=${rustToolchain}`,
  ];
}
