/**
 Assembles and writes one program's third-party license notice file.
 
 @module
 */

import {
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { renderAndroidLibrariesSection, } from './android-section.ts';
import {
  checkLinkedCrates,
  loadCargoAbout,
} from './cargo-runner.ts';
import {
  rustcSysroot,
  rustcVersion,
} from './commands.ts';
import {
  htmlToText,
  newline,
} from './format.ts';
import {
  crateKey,
  renderCratesSection,
  renderNoticeSection,
  renderRustStandardLibrarySection,
  renderSlintSection,
  renderTitleSection,
} from './notice-sections.ts';
import { findSlintCrates, } from './slint-license.ts';
import type {
  AndroidArtifact,
  ThirdPartyNoticesOptions,
} from './types.ts';

/**
 Reads the Android library artifact report into the list the section renderer expects.
 
 @param path - path of licensee's artifact report, named in a failure
 
 @param text - JSON text of that report
 
 @returns parsed artifact list
 
 @throws when the report is not a non-empty array
 
 @example
 ```ts
 const artifacts = parseAndroidArtifacts({ path: 'artifacts.json', text: '[]' });
 ```
 */
function parseAndroidArtifacts({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
}): readonly AndroidArtifact[] {
  /**
   Parsed JSON value of the report.
   */
  const parsed: unknown = JSON.parse(text,);
  if ((!Array.isArray(parsed,)) || (parsed.length === 0)) {
    throw new Error(`No Android library in ${path}`,);
  }
  return parsed as readonly AndroidArtifact[];
}

/**
 Reads the standard-library notice file of one Rust toolchain.
 
 @param sysroot - sysroot the toolchain printed
 
 @param path - path of COPYRIGHT-library.html inside that sysroot
 
 @returns HTML text of the notice
 
 @throws when the toolchain ships no notice file at that path
 */
async function readStandardNotice({
  sysroot,
  path,
}: {
  readonly sysroot: string;
  readonly path: string;
}): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new Error(
      `The Rust toolchain at ${sysroot} has no ${path}`,
      { cause: error, },
    );
  }
}

/**
 Writes the complete third-party notice file for one program.
 
 @param programName - program name shown in the title
 
 @param programVersion - program version shown in the title
 
 @param platforms - platforms named before `: license notices`
 
 @param intro - paragraphs printed under the title
 
 @param projectLicenses - the program's own license texts
 
 @param extraNotices - bundled asset or runtime sections
 
 @param slintLicense - vendored Slint license, when the program uses Slint
 
 @param androidLibraries - licensee report and NOTICE text, when the product is an APK
 
 @param crateDirectory - folder holding the crate's Cargo.toml and about.toml
 
 @param outputPath - notice file to write
 
 @param features - space-separated Cargo features to enable
 
 @param skipFetch - whether to skip `cargo fetch --locked`
 
 @throws when cargo-about, cargo tree, the Slint check, the Android report or the Rust toolchain fails its check
 
 @example
 ```ts
 await writeThirdPartyNotices({ programName: 'Program', programVersion: '1.0.0', platforms: 'Linux', intro: [], projectLicenses, extraNotices: [], crateDirectory: '.', outputPath: 'target/THIRD-PARTY-LICENSES.txt' });
 ```
 */
export async function writeThirdPartyNotices({
  programName,
  programVersion,
  platforms,
  intro,
  projectLicenses,
  extraNotices,
  slintLicense,
  androidLibraries,
  crateDirectory,
  outputPath,
  features,
  skipFetch,
}: ThirdPartyNoticesOptions,): Promise<void> {
  /**
   Loaded cargo-about configuration and output.
   */
  const loaded = await loadCargoAbout({
    crateDirectory,
    outputPath,
    ...(features === undefined ? {} : { features, }),
    ...(skipFetch === undefined ? {} : { skipFetch, }),
  },);
  /**
   Crates cargo-about gave a license text for.
   */
  const coveredByAbout = new Set(loaded.about
    .licenses
    .flatMap(function keysOf(license,) {
      return license.used_by
        .map(function keyOf(used,) {
          return crateKey(used.crate,);
        },);
    },),);
  /**
   Slint crates missing from cargo-about's texts, checked against the vendored license.
   */
  const slintCrates = await findSlintCrates({
    about: loaded.about,
    coveredByAbout,
    ...(slintLicense === undefined ? {} : { slintLicense, }),
  },);
  /**
   Every crate the notice covers, cargo-about's and Slint's together.
   */
  const covered = new Set([
    ...coveredByAbout,
    ...slintCrates.keys(),
  ],);
  /**
   Crates linked into at least one target binary.
   */
  const linkedUnion = await checkLinkedCrates({
    crateDirectory,
    targets: loaded.targets,
    covered,
    ...(features === undefined ? {} : { features, }),
  },);
  console.log(
    `cargo-about covered ${String(covered.size,)} crates (${String(loaded.about
      .licenses
      .length,)} license texts); ${String(linkedUnion.size,)} of them are linked into a binary of some target; the other ${String(covered.size - linkedUnion.size,)} are reached only through procedural macros, which run while compiling`,
  );
  /**
   Sorted keys of the Slint crates the notice section names.
   */
  const slintCrateKeys = [...slintCrates.keys(),].toSorted(function byName(
    left: string,
    right: string,
  ): number {
    if (left < right) return -1;
    if (left > right) return 1;
    return 0;
  },);
  /**
   Sections of the notice file before the Rust crates section.
   */
  const sections: string[] = [
    renderTitleSection({
      title: `${programName} ${programVersion} for ${platforms}: license notices`,
      intro,
    },),
    renderNoticeSection({ section: projectLicenses, },),
  ];
  for (const section of extraNotices) {
    if (section.afterRustStandardLibrary !== true) {
      sections.push(renderNoticeSection({ section, },),);
    }
  }
  if (slintLicense !== undefined) {
    sections.push(renderSlintSection({
      slintLicense,
      crateKeys: slintCrateKeys,
    },),);
  }
  /**
   Rust toolchain sysroot whose standard-library notice the file carries.
   */
  const sysroot = await rustcSysroot({ cwd: crateDirectory, },);
  /**
   HTML notice shipped by that toolchain.
   */
  const stdNotice = join(
    sysroot,
    'share',
    'doc',
    'rust',
    'COPYRIGHT-library.html',
  );
  /**
   Contents of the standard-library notice.
   */
  const stdNoticeHtml = await readStandardNotice({
    sysroot,
    path: stdNotice,
  },);
  sections.push(renderRustStandardLibrarySection({
    rustcVersion: await rustcVersion({ cwd: crateDirectory, },),
    noticeText: htmlToText(stdNoticeHtml,),
  },),);
  for (const section of extraNotices) {
    if (section.afterRustStandardLibrary === true) {
      sections.push(renderNoticeSection({ section, },),);
    }
  }
  if (androidLibraries !== undefined) {
    /**
     Parsed artifacts reported by licensee.
     */
    const artifacts = parseAndroidArtifacts({
      path: androidLibraries.artifactsPath,
      text: await readFile(
        androidLibraries.artifactsPath,
        'utf8',
      ),
    },);
    sections.push(renderAndroidLibrariesSection({
      artifacts,
      noticesText: await readFile(
        androidLibraries.noticesPath,
        'utf8',
      ),
      licenseTexts: androidLibraries.licenseTexts,
    },),);
  }
  sections.push(renderCratesSection({
    about: loaded.about,
    accepted: loaded.accepted,
    slintCrateKeys,
  },),);
  /**
   Complete notice file text, ending with one newline.
   */
  const text = sections.join(newline,) + newline;
  /**
   Temporary file written beside the output before the atomic rename.
   */
  const partial = `${outputPath}.partial`;
  await writeFile(
    partial,
    text,
  );
  await rename(
    partial,
    outputPath,
  );
  console.log(`Wrote ${outputPath}: ${String(Buffer.byteLength(text,),)} bytes`,);
}
