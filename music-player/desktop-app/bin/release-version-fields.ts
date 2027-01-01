/**
 The version forms the desktop packaging scripts write into files that allow only numbers or a tilde instead of
 `-alpha.N`.

 The release workflow validates the product version; these helpers only map a product version to the value a file format
 accepts. Android's versionCode uses the same suffix rule: 99 for a plain version, N for `-alpha.N`.

 @module
 */

/**
 The suffix a plain version carries in a numeric version field, leaving 0 through 98 for alphas.
 */
const STABLE_SUFFIX = 99;

/**
 The factor the build version multiplies the patch number by to leave room for the suffix.
 */
const PATCH_WEIGHT = 100;

/**
 The numbers of `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`.

 @param version - The version text

 @returns The major, minor and patch numbers and the alpha number or null

 @throws {@link Error} When the version has another shape

 @example
 ```ts
 const parts = versionNumbers('0.2.1-alpha.1',);
 ```
 */
function versionNumbers(version: string,): {
  readonly major: number;
  readonly minor: number;
  readonly patch: number;
  readonly alpha: number | null;
} {
  /**
   The version's match against the product version shape.
   */
  const match = /^(?<major>\d+)\.(?<minor>\d+)\.(?<patch>\d+)(?:-alpha\.(?<alpha>\d+))?$/u.exec(version,);
  /**
   The captured groups.
   */
  const groups = match?.groups;
  if (groups === undefined || groups['major'] === undefined || groups['minor'] === undefined
    || groups['patch'] === undefined)
    throw new Error(`Version '${version}' is not MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N`,);
  return {
    major: Number(groups['major'],),
    minor: Number(groups['minor'],),
    patch: Number(groups['patch'],),
    alpha: groups['alpha'] === undefined ? null : Number(groups['alpha'],),
  };
}

/**
 The version an AppStream MetaInfo release entry carries, with a tilde before the prerelease so AppStream orders it below
 its plain version.

 @param version - The product version

 @returns The MetaInfo release version

 @example
 ```ts
 const meta = metainfoReleaseVersion('0.2.1-alpha.1',); // '0.2.1~alpha.1'
 ```
 */
export function metainfoReleaseVersion(version: string,): string {
  /**
   The version's numbers.
   */
  const parts = versionNumbers(version,);
  return parts.alpha === null
    ? version
    : `${String(parts.major,)}.${String(parts.minor,)}.${String(parts.patch,)}~alpha.${String(parts.alpha,)}`;
}

/**
 The numeric values macOS's Info.plist accepts: the short version is three period-separated integers and the build
 version is the patch number times 100 plus the alpha number or 99.

 @param version - The product version

 @returns The short and build version strings

 @example
 ```ts
 const fields = macOsInfoPlistVersions('0.2.1-alpha.1',);
 ```
 */
export function macOsInfoPlistVersions(version: string,): {
  readonly shortVersion: string;
  readonly buildVersion: string;
} {
  /**
   The version's numbers.
   */
  const parts = versionNumbers(version,);
  return {
    shortVersion: `${String(parts.major,)}.${String(parts.minor,)}.${String(parts.patch,)}`,
    buildVersion: `${String(parts.major,)}.${String(parts.minor,)}.${String((parts.patch * PATCH_WEIGHT) + (parts.alpha ?? STABLE_SUFFIX),)}`,
  };
}
