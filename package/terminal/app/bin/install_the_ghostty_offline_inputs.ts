// Source checkout and Zig package installation for `fetch-ghostty-offline-inputs.ts`.

import {
  mkdir,
  readFile,
  readdir,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { fetchDownloadWithRetries, } from '../../../download-retry/core/src/index.ts';
import {
  sha256Of,
  verifyArchive,
  type OfflineInputsManifest,
  type PinnedPackage,
} from './ghostty-offline-inputs.ts';
import {
  pathExists,
  runCaptured,
  runInherited,
} from './run_a_ghostty_fetch_command.ts';

/**
 Reads the source tree's HEAD, answering empty when it has no readable HEAD yet.

 @param source - source tree folder

 @returns the HEAD commit id, empty when unreadable
 */
async function headOrEmpty(source: string,): Promise<string> {
  try {
    /**
     HEAD commit id printed by Git.
     */
    const head: string = await runCaptured({
      program: 'git',
      args: [
        '-C',
        source,
        'rev-parse',
        'HEAD',
      ],
    },);
    return head.trim();
  }
  catch (error) {
    console.error(
      'The source tree has no readable HEAD yet:',
      error,
    );
    return '';
  }
}

/**
 Put Ghostty at the pinned commit in the offline scratch root's source folder, and prove it by asking Git for HEAD.

 @param root - offline scratch root

 @param manifest - the parsed manifest whose commit is checked out

 @throws when the checked-out source does not stand at the pinned commit

 @internal
 */
export async function prepareSource({
  root,
  manifest,
}: {
  readonly root: string;
  readonly manifest: OfflineInputsManifest;
},): Promise<void> {
  /**
   Ghostty source folder inside the scratch root.
   */
  const source = join(
    root,
    'source',
  );
  /**
   Path of the source tree's Git directory.
   */
  const sourceGitDirectory = join(
    source,
    '.git',
  );
  if (!(await pathExists(sourceGitDirectory,))) {
    await rm(
      source,
      {
        recursive: true,
        force: true,
      },
    );
    await mkdir(
      root,
      { recursive: true, },
    );
    await runInherited({
      program: 'git',
      args: [
        'clone',
        '--config',
        'core.longpaths=true',
        '--filter=blob:none',
        '--no-checkout',
        manifest.ghosttyRepository,
        source,
      ],
    },);
  }
  /**
   Initial HEAD commit id of the source tree.
   */
  const initial: string = await headOrEmpty(source,);
  if (initial !== manifest.ghosttyCommit) {
    await runInherited({
      program: 'git',
      args: [
        '-C',
        source,
        'checkout',
        manifest.ghosttyCommit,
      ],
    },);
    /**
     HEAD commit id after checkout.
     */
    const current: string = (await runCaptured({
      program: 'git',
      args: [
        '-C',
        source,
        'rev-parse',
        'HEAD',
      ],
    },)).trim();
    if (current !== manifest.ghosttyCommit) {
      throw new Error(`Ghostty source is at ${current}, not the pinned ${manifest.ghosttyCommit}.`,);
    }
  }
}

/**
 Downloads one archive, verifies and records it.

 @param pinned - manifest entry of the package

 @param archiveFile - cache path of the archive

 @throws when the archive address fails or the bytes do not match the pin

 @example
 ```ts
 await fetchArchive({ pinned, archiveFile: 'target/ghostty-offline/archives/one.tar.gz' },);
 ```
 */
export async function fetchArchive({
  pinned,
  archiveFile,
}: {
  readonly pinned: PinnedPackage;
  readonly archiveFile: string;
},): Promise<void> {
  /**
   Network response of the archive address.
   */
  const response = await fetchDownloadWithRetries({ url: pinned.archive, },);
  if (!response.ok) {
    throw new Error(`${pinned.name}: ${pinned.archive} answered ${response.status}.`,);
  }
  /**
   Downloaded archive bytes.
   */
  const bytes = new Uint8Array(await response.arrayBuffer(),);
  verifyArchive({
    bytes,
    pinned,
  },);
  await writeFile(
    archiveFile,
    bytes,
  );
}

/**
 Download one archive, verify its SHA-256 against the pin, and extract it to packages/<zig hash>.

 Zig names a package directory by the `.hash` of its zon file and reads it without hashing it again in system mode,
 so the pinned SHA-256 is the integrity check of this step. As a second, independent check the archive is also given
 to `zig fetch`, which prints the content hash that upstream's zon file declares.

 @param root - offline scratch root

 @param pinned - manifest entry of the package to install

 @throws when a download fails its pin, `zig fetch` disagrees with the manifest, or extraction yields nothing

 @internal
 */
export async function installPackage({
  root,
  pinned,
}: {
  readonly root: string;
  readonly pinned: PinnedPackage;
},): Promise<void> {
  /**
   Archive cache folder.
   */
  const archives = join(
    root,
    'archives',
  );
  await mkdir(
    archives,
    { recursive: true, },
  );
  /**
   Last path segment of the archive address.
   */
  const archiveName = pinned.archive
    .split('/',)
    .at(-1,);
  if (archiveName === undefined) {
    throw new Error(`${pinned.name}: ${pinned.archive} names no archive file.`,);
  }
  /**
   Cache path of the package archive.
   */
  const archiveFile = join(
    archives,
    archiveName,
  );
  /**
   Cached archive bytes, when a cache file exists.
   */
  const cachedBytes = (await pathExists(archiveFile,)) ? await readFile(archiveFile,) : undefined;
  if ((cachedBytes === undefined) || (sha256Of(cachedBytes,) !== pinned.sha256)) {
    await fetchArchive({
      pinned,
      archiveFile,
    },);
  }
  /**
   Scratch folder of the Zig content-hash cross-check.
   */
  const scratch = join(
    root,
    'zig-cross-check',
  );
  await mkdir(
    scratch,
    { recursive: true, },
  );
  /**
   Content hash printed by `zig fetch`.
   */
  const printed: string = (await runCaptured({
    program: 'zig',
    args: [
      'fetch',
      archiveFile,
    ],
    environment: {
      ...process.env,
      ZIG_GLOBAL_CACHE_DIR: scratch,
    },
  },)).trim();
  if (printed !== pinned.zigHash) {
    throw new Error(
      `${pinned.name}: zig computes the content hash ${printed} for the verified archive, but the manifest records ${pinned.zigHash}.`,
    );
  }
  /**
   Destination directory of the extracted package.
   */
  const destination = join(
    root,
    'packages',
    pinned.zigHash,
  );
  if (await pathExists(destination,)) {
    return;
  }
  /**
   Partial directory the archive extracts into before rename.
   */
  const partial = `${destination}.partial`;
  await rm(
    partial,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    partial,
    { recursive: true, },
  );
  await runInherited({
    program: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--strip-components=1',
      '--file',
      archiveFile,
      '--directory',
      partial,
    ],
  },);
  /**
   Entries extracted from the archive.
   */
  const extracted: readonly string[] = await readdir(partial,);
  if (extracted.length === 0) {
    throw new Error(`${pinned.name}: the archive extracted to nothing.`,);
  }
  await rename(
    partial,
    destination,
  );
}
