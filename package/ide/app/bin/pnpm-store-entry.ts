// The newest matching package entry of a pnpm virtual store, ordered by version instead of directory name.
// What: finds the entries whose name begins with the package and version prefix, compares their versions by semantic
//       version order, and returns the newest name.
// Why: a plain string sort puts `typescript@7.1.0-beta` after `typescript@7.1.0` and `typescript@7.0.10` before
//      `typescript@7.0.2`, so the fixture copied a beta or an older patch instead of the newest release.
// Tested in pnpm-store-entry.test.ts.

// Characters that end the version part of a pnpm store folder name; peer suffixes follow an underscore.
const peerSuffixStart = '_';
// Separator between the numeric version fields.
const coreSeparator = '.';
// Separator that begins a prerelease suffix.
const prereleaseSeparator = '-';
// Separator between build metadata and the version; it does not change version order.
const buildSeparator = '+';

/** One version split into its numeric fields and its prerelease identifiers. */
interface ParsedVersion {
  core: number[];
  prerelease: string[];
}

/**
 Whether every character of a string is an ASCII digit.

 @param text - the identifier to inspect

 @returns true when the string is non-empty and holds only digits 0 to 9
 */
function isNumericIdentifier(text: string): boolean {
  if (text.length === 0) return false;
  for (let index = 0; index < text.length; index++) {
    const code = text.charCodeAt(index);
    if (code < 48 || code > 57) return false;
  }
  return true;
}

/**
 Parse the version part of a store folder name.

 @param version - the text after the package prefix, such as `7.1.0-beta`

 @returns its numeric core fields and prerelease identifiers
 */
function parseVersion(version: string): ParsedVersion {
  let withoutBuild = version;
  const buildAt = withoutBuild.indexOf(buildSeparator);
  if (buildAt >= 0) withoutBuild = withoutBuild.slice(0, buildAt);
  let coreText = withoutBuild;
  let prereleaseText = '';
  const prereleaseAt = withoutBuild.indexOf(prereleaseSeparator);
  if (prereleaseAt >= 0) {
    coreText = withoutBuild.slice(0, prereleaseAt);
    prereleaseText = withoutBuild.slice(prereleaseAt + prereleaseSeparator.length);
  }
  const core = coreText.split(coreSeparator).map(Number);
  const prerelease = prereleaseText.length === 0 ? [] : prereleaseText.split(coreSeparator);
  return { core, prerelease };
}

/**
 Compare two prerelease identifier lists by semantic version rules.

 @param left - identifiers after the left hyphen
 @param right - identifiers after the right hyphen

 @returns negative when left is older, positive when newer, zero when equal
 */
function comparePrerelease(left: readonly string[], right: readonly string[]): number {
  if (left.length === 0 && right.length === 0) return 0;
  // A release has no prerelease suffix and ranks newer than every prerelease of the same core version.
  if (left.length === 0) return 1;
  if (right.length === 0) return -1;
  const shared = Math.min(left.length, right.length);
  for (let index = 0; index < shared; index++) {
    const leftPart = left[index] ?? '';
    const rightPart = right[index] ?? '';
    const leftNumeric = isNumericIdentifier(leftPart);
    const rightNumeric = isNumericIdentifier(rightPart);
    if (leftNumeric && rightNumeric) {
      const difference = Number(leftPart) - Number(rightPart);
      if (difference !== 0) return difference;
      continue;
    }
    // Numeric identifiers always rank before alphanumeric identifiers.
    if (leftNumeric) return -1;
    if (rightNumeric) return 1;
    if (leftPart !== rightPart) return leftPart < rightPart ? -1 : 1;
  }
  return left.length - right.length;
}

/**
 Compare two version strings.

 @param left - a version such as `7.0.10`
 @param right - another version

 @returns negative when left is older, positive when newer, zero when equal
 */
function compareVersions(left: string, right: string): number {
  const parsedLeft = parseVersion(left);
  const parsedRight = parseVersion(right);
  const shared = Math.max(parsedLeft.core.length, parsedRight.core.length);
  for (let index = 0; index < shared; index++) {
    const difference = (parsedLeft.core[index] ?? 0) - (parsedRight.core[index] ?? 0);
    if (difference !== 0) return difference;
  }
  return comparePrerelease(parsedLeft.prerelease, parsedRight.prerelease);
}

/**
 Choose the newest store entry whose name begins with `prefix`.

 @param options - the store directory names and the package prefix including its leading version digit

 @returns the newest matching name, or undefined when none matches

 @example
 ```ts
 newestStoreEntry({ names: ['typescript@7.1.0', 'typescript@7.1.0-beta'], prefix: 'typescript@7' }); // 'typescript@7.1.0'
 ```
 */
export function newestStoreEntry({ names, prefix }: { names: readonly string[]; prefix: string }): string | undefined {
  const packageAt = prefix.lastIndexOf('@');
  const versionStart = packageAt + 1;
  let newest: string | undefined;
  let newestVersion = '';
  for (const name of names) {
    if (!name.startsWith(prefix)) continue;
    let version = name.slice(versionStart);
    const peerAt = version.indexOf(peerSuffixStart);
    if (peerAt >= 0) version = version.slice(0, peerAt);
    if (newest === undefined || compareVersions(version, newestVersion) > 0) {
      newest = name;
      newestVersion = version;
    }
  }
  return newest;
}
