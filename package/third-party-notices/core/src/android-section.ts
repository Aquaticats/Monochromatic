/**
 Renders the Android libraries section from licensee's artifact report.
 
 @module
 */

import { readText, } from './format.ts';
import { renderNoticeSection, } from './notice-sections.ts';
import type {
  AndroidArtifact,
  NoticeEntry,
} from './types.ts';

/**
 Collects the Maven coordinates of artifacts under each combined SPDX license key.
 
 @param artifacts - artifacts licensee listed for the release classpath
 
 @returns map from combined license key to sorted coordinates
 
 @throws when an artifact has no SPDX license or an unknown one
 */
function coordinatesByLicense(artifacts: readonly AndroidArtifact[],): Map<string, string[]> {
  /**
   Coordinates collected per combined license key.
   */
  const byLicense = new Map<string, string[]>();
  for (const artifact of artifacts) {
    /**
     SPDX identifiers of this artifact's declared licenses.
     */
    const ids = (artifact.spdxLicenses ?? []).map(function identifierOf(license,) {
      return license.identifier;
    },);
    if ((ids.length === 0) || ((artifact.unknownLicenses ?? []).length > 0)) {
      throw new Error(
        `Android library ${artifact.groupId}:${artifact.artifactId} has no SPDX license`,
      );
    }
    /**
     Combined license key of this artifact.
     */
    const key = ids.join(' OR ',);
    /**
     Coordinates already collected under this license key.
     */
    const existing = byLicense.get(key,) ?? [];
    byLicense.set(
      key,
      [
        ...existing,
        `${artifact.groupId}:${artifact.artifactId}:${artifact.version}`,
      ],
    );
  }
  return byLicense;
}

/**
 Renders the Android libraries section of an APK notice file.
 
 @param artifacts - artifacts licensee listed for the release classpath
 
 @param noticesText - text collected from the libraries' NOTICE files
 
 @param licenseTexts - full license text for each SPDX identifier used by the libraries
 
 @returns the Android libraries section text, ending with a newline
 
 @throws when the artifact list is empty, a library lacks an SPDX license, or a license text is missing
 
 @example
 ```ts
 const section = renderAndroidLibrariesSection({
   artifacts: [],
   noticesText: '',
   licenseTexts: { 'Apache-2.0': 'Apache text' },
 });
 ```
 */
export function renderAndroidLibrariesSection({
  artifacts,
  noticesText,
  licenseTexts,
}: {
  readonly artifacts: readonly AndroidArtifact[];
  readonly noticesText: string;
  readonly licenseTexts: Readonly<Record<string, string>>;
}): string {
  if (artifacts.length === 0) throw new Error('No Android library in artifacts.json',);
  /**
   Coordinates grouped by their combined SPDX license key.
   */
  const byLicense = coordinatesByLicense(artifacts,);
  /**
   Blocks of the Android libraries section.
   */
  const entries: NoticeEntry[] = [];
  /**
   License entries sorted by their combined license key.
   */
  const sortedByLicense = [...byLicense,].toSorted(function compareEntries(
    left: readonly [
      string,
      readonly string[]
    ],
    right: readonly [
      string,
      readonly string[]
    ],
  ): number {
    if (left[0] < right[0]) return -1;
    if (left[0] > right[0]) return 1;
    return 0;
  },);
  for (const [license, coordinates] of sortedByLicense) {
    /**
     Full text of this license from the caller's table.
     */
    const text = licenseTexts[license];
    if (text === undefined) {
      throw new Error(`No license text for the Android library license ${license}; add it to the notices`,);
    }
    entries.push({
      heading: `Under ${license}: ${String(coordinates.length,)} artifacts`,
      lines: [
        ...coordinates.toSorted(function byString(
          left: string,
          right: string,
        ): number {
          if (left < right) return -1;
          if (left > right) return 1;
          return 0;
        },),
        '',
      ],
      text,
    },);
  }
  /**
   Normalized text of the collected library NOTICE files.
   */
  const libraryNotices = readText(noticesText,);
  entries.push({
    heading: 'NOTICE files carried by the Android libraries',
    text: libraryNotices.length > 0
      ? libraryNotices
      : 'None of the Android libraries carries a NOTICE file.',
  },);
  return renderNoticeSection({
    section: {
      // The Android app's ThirdPartyLicensesAssetTask checks this heading prefix; android-section.unit.test.ts pins it.
      heading: `Android libraries (${String(artifacts.length,)} artifacts)`,
      entries,
    },
  },);
}
