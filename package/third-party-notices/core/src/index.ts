/**
 Writes third-party license notice files for the programs of this repository.
 
 @example
 ```ts
 import { writeThirdPartyNotices, } from '@monochromatic-dev/third-party-notices-core/ts';
 
 await writeThirdPartyNotices({
   programName: 'Program',
   programVersion: '1.0.0',
   platforms: 'Linux',
   intro: [],
   projectLicenses: { heading: 'Program license', entries: [] },
   extraNotices: [],
   crateDirectory: '.',
   outputPath: 'target/THIRD-PARTY-LICENSES.txt',
 });
 ```
 
 @packageDocumentation
 */

export {
  aboutTargets,
  acceptedLicenses,
  versionFromCargoToml,
} from './about-config.ts';
export {
  writeApplicationNotices,
  type ApplicationNoticesOptions,
} from './application-notices.ts';
export { renderAndroidLibrariesSection, } from './android-section.ts';
export {
  runCommand,
  rustcSysroot,
  rustcVersion,
} from './commands.ts';
export {
  heading,
  htmlToText,
  newline,
  readText,
  readTextFile,
  rule,
  subheading,
} from './format.ts';
export { writeThirdPartyNotices, } from './generate.ts';
export {
  crateKey,
  renderCratesSection,
  renderNoticeSection,
  renderRustStandardLibrarySection,
  renderSlintSection,
  renderTitleSection,
} from './notice-sections.ts';
export {
  findSlintCrates,
  SLINT_LICENSE_CHECKSUM,
} from './slint-license.ts';
export type {
  AndroidArtifact,
  AndroidLibraries,
  CargoAboutCrate,
  CargoAboutLicense,
  CargoAboutOutput,
  CargoAboutPackage,
  NoticeEntry,
  NoticeSection,
  SlintLicense,
  ThirdPartyNoticesOptions,
} from './types.ts';
