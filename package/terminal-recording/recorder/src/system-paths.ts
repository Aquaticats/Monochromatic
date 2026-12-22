/**
 Staging scenario system paths and building their container mounts.

 Files are written under the staged input folder and bind-mounted read-only.
 A directory entry is bind-mounted read-write from a host staging directory
 that holds every declared file beneath it, so a root program can replace those
 files with a rename while the host staging folder remains a plain folder.
 */

import {
  chmod,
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
 Mode of a writable system directory bind-mounted into the recording container.
 */
const WRITABLE_SYSTEM_DIRECTORY_MODE = 0o777;

/**
 Host path of one declared system path inside the staged input folder.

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
 hasDirectoryAncestor('/run/a', ['/run']); // true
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
 Stages every declared file and directory under the input system folder.

 A declared directory is created with mode 0777, so the recorded root program
 can create and rename files in it; files stay 0644 and are readable by
 everyone.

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
  if (entries.length === 0)
    return;
  await Promise.all(entries.map(async function stagesDirectory(entry,): Promise<void> {
    if (entry.directory !== true)
      return;
    /**
     Host path of this directory entry.
     */
    const hostPath = stagedSystemPath({
      inputDirectory,
      path: entry.path,
    },);
    await mkdir(
      hostPath,
      { recursive: true, },
    );
    await chmod(
      hostPath,
      WRITABLE_SYSTEM_DIRECTORY_MODE,
    );
  },),);
  await Promise.all(entries.map(async function stagesFile(entry,): Promise<void> {
    if (entry.directory === true)
      return;
    /**
     Host path of this file entry.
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
 Builds the Podman volume arguments for every top-level system path entry.

 A declared directory owns every declared file beneath it, so only the
 directory is mounted; standalone files are mounted read-only.

 @param stagingDirectory - staging folder holding the input directory

 @param entries - validated system path declarations

 @returns Podman `--volume` arguments in declaration order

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
  const directories = entries
    .filter(function isDirectory(entry,): boolean {
      return entry.directory === true;
    },)
    .map(function directoryPath(entry,): string {
      return entry.path;
    },);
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
    /**
     Whether a declared directory entry already mounts this path.
     */
    const liesUnderDirectory = hasDirectoryAncestor({
      path: entry.path,
      directories,
    },);
    if (liesUnderDirectory) {
      continue;
    }
    /**
     Host path of this entry.
     */
    const hostPath = stagedSystemPath({
      inputDirectory,
      path: entry.path,
    },);
    args.push(
      '--volume',
      `${hostPath}:${entry.path}:${entry.directory === true ? 'rw' : 'ro'}`,
    );
  }
  return args;
}
