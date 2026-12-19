// Fetch task of the libghostty offline inputs: `pants --no-pantsd export-codegen //package/terminal/app:fetch.ghostty-offline-inputs`.
// What: it leaves target/ghostty-offline/source (Ghostty at the commit libghostty-vt-sys pins), target/ghostty-offline/packages/<zig hash>
// (every Zig package the library build needs, each from an archive whose SHA-256 the manifest pins) and, last,
// target/ghostty-offline/ready. libghostty-vt-sys then reads them through GHOSTTY_SOURCE_DIR and GHOSTTY_ZIG_SYSTEM_DIR
// and downloads nothing while Cargo compiles; the closure check of monochromatic-lint sets both variables itself.
// Why: Zig's own downloader cannot connect on this host, and a build-time download had no checksum of this repository.
// Run from the package directory. The task is idempotent: a finished set of unchanged pins is left alone, and the
// ready marker counts only while the source tree and package directories it promises are still there.

import {
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  missingInputs,
  parseManifest,
  promisedInputPaths,
  readyMarkerFor,
  readyMarkerIsCurrent,
  type OfflineInputsManifest,
} from './ghostty-offline-inputs.ts';
import {
  installPackage,
  prepareSource,
} from './install_the_ghostty_offline_inputs.ts';
import {
  lockedGhosttyCommit,
  pathExists,
} from './run_a_ghostty_fetch_command.ts';

/**
 Checked-in manifest file of the offline inputs.
 */
const manifestFile = 'ghostty-offline-inputs.json';

/**
 Scratch root the fetch leaves its inputs under.
 */
const root = resolve(
  'target',
  'ghostty-offline',
);

/**
 Fetches the offline inputs when the manifest or the files on disk call for it, and writes the ready marker.

 @throws when the locked crate's commit or any pin disagrees with the manifest
 */
async function main(): Promise<void> {
  /**
   Exact text of the checked-in manifest.
   */
  const manifestText: string = await readFile(
    manifestFile,
    'utf8',
  );
  /**
   Checked manifest of the offline inputs.
   */
  const manifest: OfflineInputsManifest = parseManifest(manifestText,);
  /**
   Commit libghostty-vt-sys builds in this lock.
   */
  const locked: string = await lockedGhosttyCommit();
  if (locked !== manifest.ghosttyCommit) {
    throw new Error(
      `libghostty-vt-sys builds Ghostty ${locked}, but ${manifestFile} pins ${manifest.ghosttyCommit}. Re-derive the Zig packages for ${locked} (every url and hash in the build.zig.zon files that \`zig build -Demit-lib-vt=true\` reads), pin each archive's SHA-256, and update the manifest.`,
    );
  }
  /**
   Ready marker path of the offline inputs.
   */
  const marker = join(
    root,
    'ready',
  );
  /**
   Marker text the current pins expect.
   */
  const expected = readyMarkerFor(manifestText,);
  /**
   Marker text on disk, absent when no marker exists.
   */
  const markerText = (await pathExists(marker,)) ? await readFile(
    marker,
    'utf8',
  ) : undefined;
  /**
   Promised relative paths of the finished fetch.
   */
  const promised: readonly string[] = promisedInputPaths(manifest,);
  /**
   Whether each promised relative path exists under the scratch root.
   */
  const presence: readonly (readonly [
    string,
    boolean
  ])[] = await Promise.all(
    promised.map(async function promisedPresence(relativePath: string,): Promise<readonly [
      string,
      boolean
    ]> {
      /**
       Whether the promised relative path exists.
       */
      const here: boolean = await pathExists(
        join(
          root,
          relativePath,
        ),
      );
      return [
        relativePath,
        here,
      ];
    },),
  );
  /**
   Promised relative paths that exist on disk.
   */
  const present: ReadonlySet<string> = new Set(
    presence
      .filter(function found([, here,]: readonly [
        string,
        boolean
      ],): boolean {
        return here;
      },)
      .map(function pathOf([relativePath,]: readonly [
        string,
        boolean
      ],): string {
        return relativePath;
      },),
  );
  /**
   Promised paths the finished fetch would leave absent.
   */
  const missing: readonly string[] = missingInputs({
    manifest,
    isPresent: function presentOnDisk(relativePath: string,): boolean {
      return present.has(relativePath,);
    },
  },);
  if (
    readyMarkerIsCurrent({
      ...(markerText === undefined ? {} : { markerText, }),
      expectedMarkerText: expected,
    },)
      && (missing.length === 0)
  ) {
    console.error('The libghostty offline inputs are current for these pins.',);
    return;
  }
  if (missing.length > 0) {
    console.error(`The offline inputs are missing ${missing.join(', ',)}, so they are fetched again.`,);
  }
  await rm(
    marker,
    { force: true, },
  );
  await prepareSource({
    root,
    manifest,
  },);
  await rm(
    join(
      root,
      'packages',
    ),
    {
      recursive: true,
      force: true,
    },
  );
  for (const pinned of manifest.packages) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- packages share the archive folder and Zig cache; installing one at a time keeps their order and avoids cache races
    await installPackage({
      root,
      pinned,
    },);
  }
  await writeFile(
    marker,
    expected,
  );
  console.error(
    `The libghostty offline inputs are ready in ${root} (${manifest.packages
      .length} packages, Ghostty ${manifest.ghosttyCommit}).`,
  );
}

if (import.meta.main) {
  await main();
}
