/**
 The scanner release archive's own names, version and URLs for the forbidden-strings install.

 @module
 */

//region The release this installs

/**
 The crate whose `Cargo.toml` names the version to install.
 */
export const CARGO_MANIFEST_PATH = 'package/forbidden-strings/cli/Cargo.toml';

/**
 The platform this install fetches: the Linux x86-64 archive `cargo-publish.yml` attaches.
 */
const TARGET_TRIPLE = 'x86_64-unknown-linux-gnu';

/**
 The prefix every release tag of this scanner carries.
 */
export const TAG_PREFIX = 'forbidden-strings-v';

/**
 The archive names one version of the scanner.
 */
export type ReleaseArchive = {
  /**
   The release's tag, as `forbidden-strings-v<version>`.
   */
  readonly tag: string;
  /**
   The crate's own version.
   */
  readonly version: string;
  /**
   The archive's file name.
   */
  readonly archive: string;
  /**
   The program's path inside the archive, which names the folder `--strip-components=1` removes.
   */
  readonly member: string;
};

/**
 The version the checkout's own `Cargo.toml` names.

 A crate manifest opens its package table with the package's own `version = ` line, and a dependency's version stands on a
 nested line that opens with the dependency's name, so the first line opening with `version = ` is the package's.

 @param text - the manifest's text

 @returns the version, without its quotes

 @throws {@link Error} When the manifest names no quoted version

 @example
 ```ts
 versionOfCargoToml({ text: '[package]\nversion = "1.2.3"\n' }); // '1.2.3'
 ```
 */
export function versionOfCargoToml({ text, }: { readonly text: string; },): string {
  /**
   The line that names the package's version, or nothing when the manifest holds none.
   */
  const line = text.split('\n',)
    .find(function namesVersion(candidate: string,): boolean {
      return candidate.startsWith('version = ',);
    },);
  if (line === undefined) throw new Error(`${CARGO_MANIFEST_PATH} names no version`,);
  /**
   Where the version's opening quote stands.
   */
  const opensAt = line.indexOf('"',);
  /**
   Where it ends, or a negative number when the line holds one quote alone.
   */
  const closesAt = opensAt === (-1) ? (-1) : line.indexOf(
    '"',
    opensAt + 1,
  );
  if ((opensAt === (-1)) || (closesAt === (-1))) {
    throw new Error(`${CARGO_MANIFEST_PATH} names a version that is not quoted: ${line}`,);
  }
  return line.slice(
    opensAt + 1,
    closesAt,
  );
}

/**
 The tag, the archive and the member path of one version.

 @param version - the crate's version

 @returns the names `cargo-publish.yml` gave the release

 @example
 ```ts
 archiveOf({ version: '0.5.0' }).archive;
 ```
 */
export function archiveOf({ version, }: { readonly version: string; },): ReleaseArchive {
  /**
   The folder the release archive unpacks to, which every archive of this crate names for its version and target.
   */
  const folder = `forbidden-strings-${version}-${TARGET_TRIPLE}`;
  return {
    tag: `${TAG_PREFIX}${version}`,
    version,
    archive: `${folder}.tar.gz`,
    member: `${folder}/forbidden-strings`,
  };
}

/**
 The archive's download address on the repository's releases.

 @param repository - the repository, `owner/name`

 @param release - the version's own names

 @returns the HTTPS address the archive is fetched from

 @example
 ```ts
 archiveUrlOf({ repository: 'o/r', release: archiveOf({ version: '0.5.0' }) });
 ```
 */
export function archiveUrlOf({
  repository,
  release,
}: {
  readonly repository: string;
  readonly release: ReleaseArchive;
},): string {
  return `https://github.com/${repository}/releases/download/${release.tag}/${release.archive}`;
}

//endregion The release this installs
