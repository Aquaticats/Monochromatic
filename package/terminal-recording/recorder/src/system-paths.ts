/**
 Staging scenario system paths and building their container mounts.

 Standalone files are written under the staged input folder and bind-mounted
 read-only. A declared directory is a temporary writable filesystem mounted by
 Podman; its declared files are written into it before recording starts, so no
 root-created files land in the host staging folder.
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import type {
  ScenarioSystemPath,
} from './scenario-system-paths.ts';

/**
 Mode of a writable system directory temporary filesystem.
 */
const WRITABLE_SYSTEM_DIRECTORY_MODE = '1777';

/**
 Host path of one declared standalone system file inside the staged input folder.

 @param inputDirectory - staged input folder mounted read-only in the container

 @param path - normalized absolute container path

 @returns the host path holding its staged content

 @example
 ```ts
 const host = stagedSystemPath({ inputDirectory: '/stage/input', path: '/etc/example.conf' });
 ```
 */
export function stagedSystemPath({
  inputDirectory,
  path,
}: {
  readonly inputDirectory: string;
  readonly path: string;
},): string {
  return join(
    inputDirectory,
    'system',
    ...path.slice(1,)
      .split('/'),
  );
}

/**
 Whether a path lies under a declared directory entry.

 @param path - normalized absolute path

 @param directories - declared directory paths

 @returns whether one directory is a proper ancestor of the path

 @example
 ```ts
 hasDirectoryAncestor({ path: '/run/a', directories: ['/run'] }); // true
 ```
 */
export function hasDirectoryAncestor({
  path,
  directories,
}: {
  readonly path: string;
  readonly directories: readonly string[];
},): boolean {
  return directories.some(function isAncestor(directory,): boolean {
    return path.startsWith(`${directory}/`,);
  },);
}

/**
 Declared directory paths among a scenario's system path entries.

 @param entries - validated system path declarations

 @returns the directory paths in declaration order
 */
function directoryPathsOf(entries: readonly ScenarioSystemPath[],): readonly string[] {
  return entries
    .filter(function isDirectory(entry,): boolean {
      return entry.directory === true;
    },)
    .map(function directoryPath(entry,): string {
      return entry.path;
    },);
}

/**
 Stages every standalone system file under the input system folder.

 Directory entries are temporary filesystems made by Podman, and their files
 are placed inside the container before recording starts.

 @param inputDirectory - staged input folder mounted read-only in the container

 @param entries - validated system path declarations

 @example
 ```ts
 await stageSystemPaths({ inputDirectory: '/stage/input', entries });
 ```
 */
export async function stageSystemPaths({
  inputDirectory,
  entries,
}: {
  readonly inputDirectory: string;
  readonly entries: readonly ScenarioSystemPath[];
},): Promise<void> {
  /**
   Declared directory paths.
   */
  const directories = directoryPathsOf(entries,);
  await Promise.all(entries.map(async function stagesFile(entry,): Promise<void> {
    if (entry.directory === true)
      return;
    /**
     Whether a declared directory entry mounts this path.
     */
    const liesUnderDirectory = hasDirectoryAncestor({
      path: entry.path,
      directories,
    },);
    if (liesUnderDirectory)
      return;
    /**
     Host path of this standalone file.
     */
    const hostPath = stagedSystemPath({
      inputDirectory,
      path: entry.path,
    },);
    await mkdir(
      dirname(hostPath,),
      { recursive: true, },
    );
    await writeFile(
      hostPath,
      entry.content ?? '',
      {
        encoding: 'utf8',
        mode: 0o644,
      },
    );
  },),);
}

/**
 Writes every declared file beneath a directory entry into the running container.

 The directory is a temporary filesystem mounted writable, so the files belong
 to the throwaway container and disappear with it.

 @param entries - validated system path declarations

 @param rootDirectory - filesystem root receiving the declared paths

 @example
 ```ts
 await placeSystemDirectoryFiles({ entries });
 ```
 */
export async function placeSystemDirectoryFiles({
  entries,
  rootDirectory = '/',
}: {
  readonly entries: readonly ScenarioSystemPath[];
  readonly rootDirectory?: string;
},): Promise<void> {
  /**
   Declared directory paths.
   */
  const directories = directoryPathsOf(entries,);
  await Promise.all(entries.map(async function placesFile(entry,): Promise<void> {
    if (entry.directory === true)
      return;
    /**
     Whether a declared directory entry mounts this path.
     */
    const liesUnderDirectory = hasDirectoryAncestor({
      path: entry.path,
      directories,
    },);
    if (!liesUnderDirectory)
      return;
    /**
     Destination path inside the declared directory.
     */
    const destination = join(
      rootDirectory,
      entry.path,
    );
    await mkdir(
      dirname(destination,),
      { recursive: true, },
    );
    await writeFile(
      destination,
      entry.content ?? '',
      {
        encoding: 'utf8',
        mode: 0o644,
      },
    );
  },),);
}

/**
 Builds the Podman arguments for every top-level system path entry.

 A declared directory becomes a writable temporary filesystem with mode 1777,
 and standalone files are bind-mounted read-only.

 @param stagingDirectory - staging folder holding the input directory

 @param entries - validated system path declarations

 @returns Podman `--tmpfs` and `--volume` arguments in declaration order

 @example
 ```ts
 const args = systemMountArguments({
   stagingDirectory: '/cache/staging',
   entries: [
     { path: '/etc/example.conf', content: 'a=1\n' },
     { path: '/run', directory: true },
   ],
 });
 ```
 */
export function systemMountArguments({
  stagingDirectory,
  entries,
}: {
  readonly stagingDirectory: string;
  readonly entries: readonly ScenarioSystemPath[];
},): readonly string[] {
  /**
   Declared directory paths.
   */
  const directories = directoryPathsOf(entries,);
  /**
   Input folder holding staged system paths on the host.
   */
  const inputDirectory = join(
    stagingDirectory,
    'input',
  );
  /**
   Podman arguments for each mounted entry.
   */
  const args: string[] = [];
  for (const entry of entries) {
    if (entry.directory === true) {
      args.push(
        '--tmpfs',
        `${entry.path}:rw,mode=${WRITABLE_SYSTEM_DIRECTORY_MODE}`,
      );
      continue;
    }
    /**
     Whether a declared directory entry already mounts this path.
     */
    const liesUnderDirectory = hasDirectoryAncestor({
      path: entry.path,
      directories,
    },);
    if (liesUnderDirectory)
      continue;
    /**
     Host path of this standalone file.
     */
    const hostPath = stagedSystemPath({
      inputDirectory,
      path: entry.path,
    },);
    args.push(
      '--volume',
      `${hostPath}:${entry.path}:ro`,
    );
  }
  return args;
}
