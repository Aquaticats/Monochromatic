// Pure rules of the libghostty offline inputs: which pins the manifest must hold, what a download must match, and how a
// pin is read from the crate that owns it. The fetch task (fetch-ghostty-offline-inputs.ts) performs the effects.
// Why: libghostty-vt-sys otherwise clones Ghostty and lets `zig build` download Zig packages while Cargo compiles. Zig
// verifies its own content hash, but its downloader cannot connect on this host (see doc/troubleshooting/
// zig-downloader-cannot-connect.md), and nothing in the repository recorded an archive checksum.

import { createHash, } from 'node:crypto';

/**
 One Zig package that the Ghostty library build needs, pinned by the SHA-256 of its archive.
 */
export type PinnedPackage = {
  readonly name: string;
  /**
   The `.url` of the package in a build.zig.zon file of Ghostty or of one of its packages.
   */
  readonly source: string;
  /**
   The https address of the archive that is downloaded.
   */
  readonly archive: string;
  readonly sha256: string;
  /**
   The `.hash` of the package in the zon file, which names the directory Zig reads the package from.
   */
  readonly zigHash: string;
};

/**
 The checked-in manifest of the inputs.
 */
export type OfflineInputsManifest = {
  readonly ghosttyRepository: string;
  readonly ghosttyCommit: string;
  readonly packages: readonly PinnedPackage[];
};

/**
 Grammar of a full 40-digit commit id.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed lowercase 40-digit hex commit grammar; anchored linear match
const commitPattern = /^[0-9a-f]{40}$/u;

/**
 Grammar of a lowercase SHA-256 digest.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed lowercase 64-digit hex digest grammar; anchored linear match
const sha256Pattern = /^[0-9a-f]{64}$/u;

/**
 Grammar of the const GHOSTTY_COMMIT line in libghostty-vt-sys's build script.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed Rust const line grammar from the crate's build.rs; one anchored linear match
const pinnedCommitInBuildScript = /const GHOSTTY_COMMIT: &str = "(?<commit>[0-9a-f]{40})";/u;

/**
 Whether a value is a plain non-array object.

 @param value - value to check

 @returns true when the value can be read as a string-keyed record
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Validate parsed manifest text and return it typed.

 Every archive must be https and carry a SHA-256, and every Ghostty pin must be a full commit, so no input can be
 fetched without a checksum or by a movable name.

 @param text - the manifest file's text.

 @returns The manifest.

 @throws Error naming the first field that breaks a rule.

 @example
 ```ts
 parseManifest(readFileSync('ghostty-offline-inputs.json', 'utf8',));
 ```
 */
export function parseManifest(text: string,): OfflineInputsManifest {
  /**
   Parsed JSON value before its shape is checked.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isRecord(parsed,)) {
    throw new Error('The manifest must be a JSON object.',);
  }
  /**
   Repository address field read from the manifest.
   */
  const {ghosttyRepository} = parsed;
  if (((typeof ghosttyRepository) !== 'string') || (!ghosttyRepository.startsWith('https://',))) {
    throw new Error('ghosttyRepository must be an https address.',);
  }
  /**
   Ghostty commit field read from the manifest.
   */
  const {ghosttyCommit} = parsed;
  if (((typeof ghosttyCommit) !== 'string') || (!commitPattern.test(ghosttyCommit,))) {
    throw new Error('ghosttyCommit must be a full 40-digit commit id.',);
  }
  /**
   Package list field read from the manifest.
   */
  const packagesValue = parsed.packages;
  if ((!Array.isArray(packagesValue)) || (packagesValue.length === 0)) {
    throw new Error('packages must list at least one package.',);
  }
  /**
   Zig package directory names already seen.
   */
  const directories: Set<string> = new Set<string>();
  /**
   Validated package pins, in manifest order.
   */
  const packages: PinnedPackage[] = [];
  for (const entry of packagesValue as readonly unknown[]) {
    if (!isRecord(entry,)) {
      throw new Error('Every package needs a record.',);
    }
    /**
     Raw package name used in error labels before validation.
     */
    const label = String(entry.name,);
    /**
     Package name field read from the entry.
     */
    const {name} = entry;
    if (((typeof name) !== 'string') || (name === '')) {
      throw new Error('Every package needs a name.',);
    }
    /**
     Archive address field read from the entry.
     */
    const {archive} = entry;
    if (((typeof archive) !== 'string') || (!archive.startsWith('https://',))) {
      throw new Error(`${label}: archive must be an https address.`,);
    }
    /**
     Source field read from the entry.
     */
    const {source} = entry;
    if (((typeof source) !== 'string') || (source === '')) {
      throw new Error(`${label}: source is missing.`,);
    }
    /**
     SHA-256 digest field read from the entry.
     */
    const {sha256} = entry;
    if (((typeof sha256) !== 'string') || (!sha256Pattern.test(sha256,))) {
      throw new Error(
        `${label}: sha256 must be 64 lowercase hex digits; a package without a checksum is never fetched.`,
      );
    }
    /**
     Zig directory name field read from the entry.
     */
    const {zigHash} = entry;
    if (
      ((typeof zigHash) !== 'string')
        || (zigHash === '')
        || zigHash.includes('/',)
        || zigHash.includes('\\',)
        || zigHash.startsWith('.',)
    ) {
      throw new Error(`${label}: zigHash must be a plain directory name.`,);
    }
    if (directories.has(zigHash,)) {
      throw new Error(`${label}: zigHash ${zigHash} is listed twice.`,);
    }
    directories.add(zigHash,);
    packages.push({
      name,
      source,
      archive,
      sha256,
      zigHash,
    },);
  }
  return {
    ghosttyRepository,
    ghosttyCommit,
    packages,
  };
}

/**
 Read the Ghostty commit that libghostty-vt-sys builds from its build script.

 @param buildScript - text of the crate's build.rs.

 @returns The 40-digit commit.

 @throws Error when the script holds no such pin, so a changed crate cannot pass unnoticed.

 @example
 ```ts
 pinnedGhosttyCommit('const GHOSTTY_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";',);
 ```
 */
export function pinnedGhosttyCommit(buildScript: string,): string {
  /**
   Match of the commit declaration in the build script.
   */
  const match = pinnedCommitInBuildScript.exec(buildScript,);
  if (match === null) {
    throw new Error(
      'libghostty-vt-sys build.rs no longer declares `const GHOSTTY_COMMIT: &str = "<commit>";`; update the offline-inputs fetch.',
    );
  }
  /**
   Captured commit id.
   */
  const { groups, } = match;
  /**
   Captured commit id.
   */
  const commit = (groups === undefined) ? undefined : groups.commit;
  if (commit === undefined) {
    throw new Error(
      'libghostty-vt-sys build.rs no longer declares `const GHOSTTY_COMMIT: &str = "<commit>";`; update the offline-inputs fetch.',
    );
  }
  return commit;
}

/**
 SHA-256 of bytes as lowercase hex.

 @param bytes - the downloaded archive.

 @returns The digest.

 @example
 ```ts
 sha256Of(new TextEncoder().encode('archive',),);
 ```
 */
export function sha256Of(bytes: Uint8Array,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 Compare a download with its pin.

 @param bytes - the downloaded archive.

 @param pinned - manifest entry the archive is checked against.

 @throws Error quoting both digests when they differ.

 @example
 ```ts
 verifyArchive({ bytes: new Uint8Array(), pinned: packagePin, });
 ```
 */
export function verifyArchive({
  bytes,
  pinned,
}: {
  readonly bytes: Uint8Array;
  readonly pinned: PinnedPackage;
},): void {
  /**
   Digest of the downloaded bytes.
   */
  const actual = sha256Of(bytes,);
  if (actual !== pinned.sha256) {
    throw new Error(
      `${pinned.name}: ${pinned.archive} has sha256 ${actual}, but the manifest pins ${pinned.sha256}. Nothing was installed from it.`,
    );
  }
}

/**
 The text recorded in the ready marker: the pins the finished inputs were built from.

 @param manifestText - the manifest file's exact text.

 @returns A digest line that changes whenever any pin changes.

 @example
 ```ts
 readyMarkerFor('{ }',);
 ```
 */
export function readyMarkerFor(manifestText: string,): string {
  return `${sha256Of(
    new TextEncoder().encode(manifestText,),
  )}\n`;
}

/**
 Whether a ready marker may be trusted: it must carry the digest of the current pins.

 @param markerText - what the marker file holds, absent when no marker exists.

 @param expectedMarkerText - digest of the current pins.

 @returns True only for a marker written from the same pins.

 @example
 ```ts
 readyMarkerIsCurrent({ markerText: readyMarkerFor('{ }',), expectedMarkerText: readyMarkerFor('{ }',), });
 ```
 */
export function readyMarkerIsCurrent({
  markerText,
  expectedMarkerText,
}: {
  readonly markerText?: string;
  readonly expectedMarkerText: string;
},): boolean {
  return markerText === expectedMarkerText;
}

/**
 The paths, relative to the offline-inputs root, that a finished fetch leaves behind.

 The Ghostty checkout is named by its build.zig, because that is the file libghostty-vt-sys asserts inside
 GHOSTTY_SOURCE_DIR before it builds, and each Zig package by the directory Zig reads it from.

 @param manifest - the parsed manifest.

 @returns One relative path per promised input.

 @example
 ```ts
 promisedInputPaths(parseManifest(manifestText,),);
 ```
 */
export function promisedInputPaths(manifest: OfflineInputsManifest,): readonly string[] {
  /**
   Package directory paths of the manifest.
   */
  const packagePaths: readonly string[] = manifest.packages
    .map(
    function packagePath(pinned: PinnedPackage,): string {
      return `packages/${pinned.zigHash}`;
    },
    );
  return [
    'source/build.zig',
    ...packagePaths,
  ];
}

/**
 The promised inputs that are absent from disk.

 A marker alone stands for nothing: a worktree that kept the gitignored marker while its target directory lost the
 source tree would otherwise report the inputs as current and the build would stop.

 @param manifest - the parsed manifest.

 @param isPresent - answers whether a relative path exists under the offline-inputs root.

 @returns The missing relative paths, empty when every promised input is present.

 @example
 ```ts
 missingInputs({ manifest, isPresent: (relativePath) => relativePath === 'source/build.zig', });
 ```
 */
export function missingInputs({
  manifest,
  isPresent,
}: {
  readonly manifest: OfflineInputsManifest;
  readonly isPresent: (relativePath: string,) => boolean;
},): readonly string[] {
  /**
   Paths the finished fetch promises.
   */
  const promised: readonly string[] = promisedInputPaths(manifest,);
  return promised.filter(
    function absent(relativePath: string,): boolean {
      return !isPresent(relativePath,);
    },
  );
}
