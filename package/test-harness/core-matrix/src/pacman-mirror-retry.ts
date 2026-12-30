/**
 A `pacman` wrapper that tries the next mirror first when a mirror handed out a database list whose signature is
 invalid, or did not hand out a package file or its signature.

 Pacman downloads each database list and its `.sig` from the same mirror and checks the signature after every download
 has finished, so an invalid signature ends `alpm_db_update` without asking another server. Pacman retries a package
 file from another server on an HTTP error, but creates the `.sig` payload from the URL that delivered the package and
 gives that payload no server list, so a missing signature ends the transaction without asking another server. The
 images this repository builds start from CachyOS, whose mirrorlist holds many servers. The wrapper reads the
 mirrorlist files in `/etc/pacman.d`, moves each first active `Server` line after the last one, and runs pacman again a
 small fixed number of times. A retry carries two extra `--refresh` flags, so pacman reads every sync database again
 from the new mirror instead of keeping one mirror's databases beside another's packages. Signature checking stays in
 force: the wrapper never changes `/etc/pacman.conf`, never accepts an invalid signature and never retries a failure
 whose output does not name a mirror response that did not hand out files.

 See `doc/troubleshooting/pacman-refresh-invalid-database-signature-does-not-try-another-mirror.md`.
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  directoryNamed,
  findRoot,
} from '@monochromatic-dev/fs-path-core/ts';

//region Constants

/**
 How many times a failed mirror attempt is made again after the first, for an invalid database signature or a package
 file or signature a mirror did not hand out.

 Three retries give four attempts in all, enough to step past a broken mirror while keeping a build that meets only bad
 mirrors bounded.
 */
export const PACMAN_MIRROR_RETRY_COUNT = 3;

/**
 Where the wrapper is mounted in every build container, ahead of `/usr/bin/pacman` on the image's `PATH`.
 */
export const PACMAN_MIRROR_RETRY_MOUNT_DESTINATION = '/usr/local/bin/pacman';

/**
 Name of the wrapper file in its mounted directory and in the directory a caller asks the wrapper command to write it into.
 */
export const PACMAN_MIRROR_RETRY_WRAPPER_FILE_NAME = 'pacman';

/**
 Permissions of the wrapper file: readable and executable by the build container's user.
 */
const WRAPPER_FILE_MODE = 0o755;

/**
 Default `pacman` binary the wrapper runs.
 */
const DEFAULT_PACMAN_BINARY = '/usr/bin/pacman';

/**
 Default directory whose `*mirrorlist` files hold the `Server` lines the wrapper rotates.
 */
const DEFAULT_MIRROR_DIRECTORY = '/etc/pacman.d';

/**
 Directory below the nearest `node_modules` where a build's wrapper directory is created.
 */
const WRAPPER_PARENT_SEGMENTS: readonly string[] = [
  '.monochromatic',
  'container-image-build',
];

//endregion Constants

//region Script text

/**
 Quotes a value for a shell single-quoted word.

 @param value - text to quote

 @returns the value as one single-quoted shell word

 @example
 ```ts
 shellSingleQuoted("a'b"); // "'a'\\''b'"
 ```
 */
function shellSingleQuoted(value: string,): string {
  return `'${value.replaceAll(
    '\'',
    `'\\''`,
  )}'`;
}

/**
 Options of the wrapper script text.
 */
export type PacmanMirrorRetryScriptOptions = {
  /**
   The real `pacman` program the wrapper runs; defaults to `/usr/bin/pacman`.
   */
  readonly pacmanBinary?: string;
  /**
   Directory whose `*mirrorlist` files the wrapper rotates; defaults to `/etc/pacman.d`.
   */
  readonly mirrorDirectory?: string;
  /**
   How many retries follow the first attempt; defaults to {@link PACMAN_MIRROR_RETRY_COUNT}.
   */
  readonly retryCount?: number;
};

/**
 Text of the `pacman` wrapper installed into a build container.

 @param pacmanBinary - the real `pacman` program the wrapper runs; defaults to `/usr/bin/pacman`

 @param mirrorDirectory - directory whose `*mirrorlist` files the wrapper rotates; defaults to `/etc/pacman.d`

 @param retryCount - how many retries follow the first attempt; defaults to {@link PACMAN_MIRROR_RETRY_COUNT}

 @returns POSIX shell script text for the wrapper

 @example
 ```ts
 const script = pacmanMirrorRetryScript();
 ```
 */
export function pacmanMirrorRetryScript(
  {
    pacmanBinary = DEFAULT_PACMAN_BINARY,
    mirrorDirectory = DEFAULT_MIRROR_DIRECTORY,
    retryCount = PACMAN_MIRROR_RETRY_COUNT,
  }: PacmanMirrorRetryScriptOptions = {},
): string {
  return String.raw`#!/bin/sh
set -u

real_pacman=${shellSingleQuoted(pacmanBinary,)}
mirror_directory=${shellSingleQuoted(mirrorDirectory,)}
mirror_retry_limit=${String(retryCount,)}

requested_refresh() {
  for argument in "$@"; do
    case "$argument" in
      --refresh)
        return 0
        ;;
      --)
        break
        ;;
      --*)
        ;;
      -*y*)
        return 0
        ;;
    esac
  done
  return 1
}

has_invalid_signature_sync_failure() {
  printf '%s\n' "$1" | grep --quiet -- 'failed to synchronize all databases' || return 1
  printf '%s\n' "$1" | grep --quiet -- ': signature from ".*" is invalid' || return 1
  return 0
}

has_mirror_retrieval_failure() {
  printf '%s\n' "$1" | grep --quiet -- \
    'failed retrieving file .* from .* : The requested URL returned error: [0-9][0-9][0-9]' || return 1
  if printf '%s\n' "$1" | grep --quiet -- 'failed to retrieve some files'; then
    return 0
  fi
  printf '%s\n' "$1" | grep --quiet -- 'failed to synchronize all databases'
}

rotate_one_mirror_list() {
  target_mirror_file=$1
  rotated_text=$(awk '
    /^[[:space:]]*Server[[:space:]]*=/ {
      server_count++
      if (server_count == 1) {
        first_server = $0
        next
      }
    }
    { print }
    END {
      if (server_count > 1) {
        print first_server
        exit 0
      }
      exit 1
    }
  ' "$target_mirror_file") || return 1
  printf '%s\n' "$rotated_text" > "$target_mirror_file"
  return 0
}

rotate_mirror_lists() {
  any_mirror_rotated=0
  for mirror_file in "$mirror_directory"/*mirrorlist; do
    [ -f "$mirror_file" ] || continue
    if rotate_one_mirror_list "$mirror_file"; then
      any_mirror_rotated=1
    fi
  done
  [ "$any_mirror_rotated" -eq 1 ]
}

retries=0
while :; do
  status=0
  output=$("$real_pacman" "$@" 2>&1) || status=$?
  if [ -n "$output" ]; then
    printf '%s\n' "$output"
  fi
  if [ "$status" -eq 0 ]; then
    exit 0
  fi
  if has_invalid_signature_sync_failure "$output"; then
    if ! requested_refresh "$@"; then
      exit "$status"
    fi
    failure_reason='refresh failed with an invalid signature'
  elif has_mirror_retrieval_failure "$output"; then
    failure_reason='could not retrieve files from a mirror'
  else
    exit "$status"
  fi
  if [ "$retries" -ge "$mirror_retry_limit" ]; then
    exit "$status"
  fi
  if ! rotate_mirror_lists; then
    printf 'pacman %s, and no mirror list has another server to try\n' "$failure_reason" >&2
    exit "$status"
  fi
  retries=$((retries + 1))
  printf 'pacman %s; retrying with another mirror first (retry %s of %s)\n' \
    "$failure_reason" "$retries" "$mirror_retry_limit" >&2
  # Two refresh flags force pacman to read every sync database again from the next mirror.
  set -- --refresh --refresh "$@"
done
`;
}

//endregion Script text

//region Wrapper directory

/**
 Names that place one wrapper file in a build directory and mount it into a container.
 */
export type PacmanMirrorRetryWrapperPlacement = {
  /**
   Name of the wrapper file inside the directory the caller says to write it into.
   */
  readonly fileName: string;
  /**
   Path inside the build container the wrapper file is mounted at.
   */
  readonly mountDestination: string;
};

/**
 Builds the `--volume` value that mounts one wrapper file at {@link PACMAN_MIRROR_RETRY_MOUNT_DESTINATION} read-only.

 @param scriptPath - absolute path of the wrapper file on the host

 @returns the podman volume word `<scriptPath>:<mount destination>:ro`

 @example
 ```ts
 pacmanMirrorRetryVolumeArgument('/tmp/pacman'); // '/tmp/pacman:/usr/local/bin/pacman:ro'
 ```
 */
export function pacmanMirrorRetryVolumeArgument(scriptPath: string,): string {
  return `${scriptPath}:${PACMAN_MIRROR_RETRY_MOUNT_DESTINATION}:ro`;
}

/**
 Writes the executable `pacman` wrapper into one existing directory for a build to mount.

 This lets another language's build place the same wrapper without copying its script text.

 @param directory - directory the wrapper file is written into

 @returns the wrapper's file name and the path a container mounts it at

 @throws Error when the wrapper file cannot be written

 @example
 ```ts
 await writePacmanMirrorRetryWrapper({ directory: '/tmp/context' });
 // { fileName: 'pacman', mountDestination: '/usr/local/bin/pacman' }
 ```
 */
export async function writePacmanMirrorRetryWrapper(
  { directory, }: { readonly directory: string; },
): Promise<PacmanMirrorRetryWrapperPlacement> {
  await writeFile(
    join(
      directory,
      PACMAN_MIRROR_RETRY_WRAPPER_FILE_NAME,
    ),
    pacmanMirrorRetryScript(),
    {
      encoding: 'utf8',
      mode: WRAPPER_FILE_MODE,
    },
  );
  return {
    fileName: PACMAN_MIRROR_RETRY_WRAPPER_FILE_NAME,
    mountDestination: PACMAN_MIRROR_RETRY_MOUNT_DESTINATION,
  };
}

/**
 A wrapper directory removed when its scope ends.
 */
export type PacmanMirrorRetryWrapper = AsyncDisposable & {
  /**
   Absolute path of the directory holding the wrapper.
   */
  readonly directory: string;
  /**
   Absolute path of the wrapper file to mount into a build.
   */
  readonly scriptPath: string;
};

/**
 Creates a directory holding the executable `pacman` wrapper for one image build.

 @param cwd - directory from which to find the nearest ancestor `node_modules`, defaults to the process working directory

 @returns the wrapper directory and its script path, disposed by removing the directory

 @throws Error when the wrapper directory or file cannot be created

 @example
 ```ts
 await using wrapper = await createPacmanMirrorRetryWrapper();
 ```
 */
export async function createPacmanMirrorRetryWrapper(
  { cwd = process.cwd(), }: { readonly cwd?: string; } = {},
): Promise<PacmanMirrorRetryWrapper> {
  /**
   Repository directory holding the nearest ancestor `node_modules`.
   */
  const projectRoot = await findRoot({
    marker: directoryNamed('node_modules',),
    cwd,
  },);
  /**
   Directory under which this build's wrapper directory is created.
   */
  const parentDirectory = join(
    projectRoot,
    'node_modules',
    ...WRAPPER_PARENT_SEGMENTS,
  );
  await mkdir(
    parentDirectory,
    { recursive: true, },
  );
  /**
   Private directory holding this build's wrapper file.
   */
  const directory = await mkdtemp(join(
    parentDirectory,
    'pacman-mirror-retry-',
  ),);
  /**
   Path of the wrapper file mounted into the build container.
   */
  const scriptPath = join(
    directory,
    PACMAN_MIRROR_RETRY_WRAPPER_FILE_NAME,
  );
  try {
    await writeFile(
      scriptPath,
      pacmanMirrorRetryScript(),
      {
        encoding: 'utf8',
        mode: WRAPPER_FILE_MODE,
      },
    );
  }
  catch (error) {
    await rm(
      directory,
      {
        force: true,
        recursive: true,
      },
    );
    throw error;
  }
  return {
    directory,
    scriptPath,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        directory,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

//endregion Wrapper directory
