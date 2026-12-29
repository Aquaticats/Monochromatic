// The build context the gate image reads: locked binaries, the two crates and their cleanup.

import {
  chmod,
  mkdir,
  readFile,
  readdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  capture,
  run,
} from './the-gate-builds-child-programs.ts';
import {
  type Artifact,
  binaryNameOf,
  firstWordOf,
  isArtifact,
  isRecord,
  LOCKED_PLATFORM,
  NO_PATH,
  pathExists,
} from './the-gate-builds-values.ts';

//region Constants

/**
 The mode an installed locked binary is given so the Containerfile can run it.
 */
const BINARY_FILE_MODE = 0o755;

//endregion Constants

//region Paths

/**
 The directory this script's files live under.

 @returns the absolute repository root

 @example
 ```ts
 repoRoot();
 ```
 */
export function repoRoot(): string {
  return join(
    import.meta.dirname,
    '..',
    '..',
    '..',
  );
}

/**
 This package's own directory, the absolute path the build context reads.

 @returns the absolute package folder

 @example
 ```ts
 packageDir();
 ```
 */
export function packageDir(): string {
  return import.meta.dirname;
}

//endregion Paths

//region Locked artifacts

/**
 The lock row's linux-x64 artifact, or an error naming the row.

 @param row - the lock row name

 @returns the artifact the lock row holds for this platform

 @throws Error when the lock names no artifact for the row

 @example
 ```ts
 await artifactFor({ row: 'cargo:monochromatic-lint' });
 ```
 */
export async function artifactFor({ row, }: { readonly row: string },): Promise<Artifact> {
  /**
   What the lock's JSON text parsed to.
   */
  const parsed: unknown = JSON.parse(await readFile(
    join(
      repoRoot(),
      'chromapm.lock.json',
    ),
    'utf8',
  ),);
  if ((!isRecord(parsed,)) || (!isRecord(parsed.tools)))
    throw new Error('chromapm.lock.json holds no tools record',);
  /**
   The tools record of the lock.
   */
  const { tools, } = parsed;
  /**
   The lock row's own record, absent when the lock holds no such row.
   */
  const tool = tools[row];
  if ((!isRecord(tool,)) || (!isRecord(tool.artifacts)))
    throw new Error(`chromapm.lock.json holds no artifacts for ${row}`,);
  /**
   The row's artifact for this platform.
   */
  const artifact = tool.artifacts[LOCKED_PLATFORM];
  if (!isArtifact(artifact,))
    throw new Error(`chromapm.lock.json has no ${LOCKED_PLATFORM} artifact for ${row}`,);
  return artifact;
}

/**
 Fetch one locked binary into the context and verify it.

 @param context - the build context folder

 @param row - the lock row to fetch

 @throws Error when the fetch, the digest check or the install fails

 @example
 ```ts
 await fetchBinary({ context: '/work/context', row: 'cargo:monochromatic-lint' });
 ```
 */
export async function fetchBinary({
  context,
  row,
}: {
  readonly context: string;
  readonly row: string;
},): Promise<void> {
  /**
   The lock row's artifact and its expected digest.
   */
  const artifact = await artifactFor({ row, },);
  /**
   The binary name this lock row installs.
   */
  const bin = binaryNameOf({ row, },);
  /**
   Where the fetched archive is written before extraction.
   */
  const archive = join(
    context,
    `${bin}.tar.gz`,
  );
  await run({
    command: 'curl',
    args: [
      '--fail',
      '--silent',
      '--show-error',
      '--location',
      '--output',
      archive,
      artifact.url,
    ],
  },);
  /**
   The first word of `sha256sum`'s answer, which is the digest it read.
   */
  const listed = firstWordOf({ text: await capture({
    command: 'sha256sum',
    args: [archive,],
  },), },);
  if (listed !== artifact.sha256)
    throw new Error(`${row}: sha256 ${String(listed,)} is not the lock's ${artifact.sha256}`,);
  await run({
    command: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      context,
    ],
  },);
  await rm(archive,);
  /**
   The binary inside the extracted archive.
   */
  const installed = await findBinary({
    context,
    bin,
  },);
  if (installed === NO_PATH)
    throw new Error(`${row}: the archive holds no ${bin}`,);
  await chmod(
    installed,
    BINARY_FILE_MODE,
  );
  /**
   The path the Containerfile copies the binary from.
   */
  const expected = join(
    context,
    bin,
  );
  if (installed !== expected)
    await run({
      command: 'mv',
      args: [
        installed,
        expected,
      ],
    },);
  console.log(`${bin}: ${(await capture({
    command: expected,
    args: ['--version',],
  },)).trim()}`,);
}

/**
 The binary inside the extracted archive, which the release names a directory.

 @param context - the build context folder

 @param bin - the binary name to find

 @returns the binary's path, or {@link NO_PATH} when the archive holds none

 @example
 ```ts
 await findBinary({ context: '/work/context', bin: 'file-enforcer' });
 ```
 */
async function findBinary({
  context,
  bin,
}: {
  readonly context: string;
  readonly bin: string;
},): Promise<string | typeof NO_PATH> {
  /**
   The binary directly inside the context folder.
   */
  const direct = join(
    context,
    bin,
  );
  /**
   Whether the binary stands directly in the context folder.
   */
  const directExists = await pathExists({ path: direct, },);
  if (directExists)
    return direct;
  /**
   Every entry of the context folder, read once so the nested candidates are known before any is checked.
   */
  const entries = await readdir(
    context,
    { withFileTypes: true, },
  );
  /**
   The candidate binary path inside every nested folder.
   */
  const candidates = entries
    .filter(function isFolder(entry: { readonly isDirectory: () => boolean },): boolean {
      return entry.isDirectory();
    },)
    .map(function nestedBinary(entry: { readonly name: string },): string {
      return join(
        context,
        entry.name,
        bin,
      );
    },);
  /**
   Each candidate path that exists, or {@link NO_PATH} when it does not.
   */
  const present = await Promise.all(candidates.map(async function candidateOrAbsent(
    candidate: string,
  ): Promise<string | typeof NO_PATH> {
    return (await pathExists({ path: candidate, },)) ? candidate : NO_PATH;
  },),);
  /**
   The first nested candidate path that exists.
   */
  const found = present.find(function isFound(value: string | typeof NO_PATH,): boolean {
    return value !== NO_PATH;
  },);
  if (found === undefined)
    return NO_PATH;
  return found;
}

/**
 Copy the two crates the Containerfile's `deps/` layers read.

 @param context - the build context folder

 @throws Error when one of the copies fails

 @example
 ```ts
 await copyCrates({ context: '/work/context' });
 ```
 */
export async function copyCrates({ context, }: { readonly context: string },): Promise<void> {
  /**
   This package's own folder, the source of both crates.
   */
  const source = packageDir();
  await mkdir(
    join(
      context,
      'deps',
      'subject',
    ),
    {
      recursive: true,
      mode: 0o700,
    },
  );
  await mkdir(
    join(
      context,
      'deps',
      'sidecar',
    ),
    {
      recursive: true,
      mode: 0o700,
    },
  );
  await run({
    command: 'rsync',
    args: [
      '--archive',
      '--exclude',
      'target',
      `${source}/`,
      join(
        context,
        'deps',
        'subject',
        '',
      ),
    ],
  },);
  await run({
    command: 'rsync',
    args: [
      '--archive',
      '--exclude',
      'target',
      `${source}.fuzz/`,
      join(
        context,
        'deps',
        'sidecar',
        '',
      ),
    ],
  },);
}

/**
 The cleanup of the gate build context, which removes the folder unless the run kept it.

 @param context - the build context folder

 @param keep - whether the run asked to keep the context

 @returns an async disposable that removes the context when the block ends

 @example
 ```ts
 await using cleanup = contextCleanup({ context, keep: false });
 ```
 */
export function contextCleanup({
  context,
  keep,
}: {
  readonly context: string;
  readonly keep: boolean;
},): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      if (!keep)
        await rm(
          context,
          {
            recursive: true,
            force: true,
          },
        );
    },
  };
}

//endregion Locked artifacts
