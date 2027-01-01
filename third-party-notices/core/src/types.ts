/**
 Shapes shared by the third-party notice generator and its callers.
 
 @module
 */

/**
 One block of lines inside a titled notice section.
 */
export type NoticeEntry = {
  /**
   Subheading drawn under the section title, when the block has one.
   */
  readonly heading?: string;
  /**
   Exact lines printed before the license text, including blank separator lines.
   */
  readonly lines?: readonly string[];
  /**
   License text printed after the lines, followed by one blank line.
   */
  readonly text?: string;
};

/**
 One titled section of a notice file that a caller supplies.
 */
export type NoticeSection = {
  /**
   Text between the equals-sign rules of the section.
   */
  readonly heading: string;
  /**
   Blocks printed in order under the heading.
   */
  readonly entries: readonly NoticeEntry[];
  /**
   Place the section after the Rust standard library instead of before Slint.
   */
  readonly afterRustStandardLibrary?: boolean;
};

/**
 The vendored Slint license text and the words around its section.
 */
export type SlintLicense = {
  /**
   SPDX LicenseRef identifier the Slint crates offer.
   */
  readonly id: string;
  /**
   Human-readable license name in the section heading.
   */
  readonly name: string;
  /**
   Paragraph that explains the license and names the covered crates.
   */
  readonly description: string;
  /**
   Exact bytes of the vendored license text.
   */
  readonly text: string;
  /**
   Path named in an error when the vendored bytes do not match the pinned checksum.
   */
  readonly textPath: string;
};

/**
 Inputs for the Android libraries section of an APK notice file.
 */
export type AndroidLibraries = {
  /**
   Path of the JSON file licenseeAndroidRelease writes.
   */
  readonly artifactsPath: string;
  /**
   Path of the text file collecting the libraries' NOTICE files.
   */
  readonly noticesPath: string;
  /**
   Full license text for each SPDX identifier used by the libraries.
   */
  readonly licenseTexts: Readonly<Record<string, string>>;
};

/**
 One crate entry of cargo-about's JSON output.
 */
export type CargoAboutPackage = {
  /**
   Crate name cargo-about read from its manifest.
   */
  readonly name: string;
  /**
   Crate version cargo-about read from its manifest.
   */
  readonly version: string;
  /**
   Path of the crate's Cargo.toml, whose folder holds its LICENSES folder.
   */
  readonly manifest_path?: string;
};

/**
 One license text entry of cargo-about's JSON output.
 */
export type CargoAboutLicense = {
  /**
   SPDX identifier or LicenseRef name of the license.
   */
  readonly id: string;
  /**
   Human-readable license name.
   */
  readonly name: string;
  /**
   Text as cargo-about found or chose it.
   */
  readonly text: string;
  /**
   Source file inside the crate, when cargo-about recognized one.
   */
  readonly source_path?: string;
  /**
   Crates covered by this license text.
   */
  readonly used_by: readonly {
    /**
     Crate using this license text.
     */
    readonly crate: CargoAboutPackage;
  }[];
};

/**
 One crate entry of cargo-about's JSON output, with its declared license.
 */
export type CargoAboutCrate = {
  /**
   Crate described by cargo-about.
   */
  readonly package: CargoAboutPackage;
  /**
   License expression declared in the crate's manifest.
   */
  readonly license?: string;
};

/**
 The part of cargo-about's JSON output the notice generator reads.
 */
export type CargoAboutOutput = {
  /**
   License texts cargo-about collected, one per distinct text.
   */
  readonly licenses: readonly CargoAboutLicense[];
  /**
   Every crate cargo-about resolved for the listed targets and features.
   */
  readonly crates: readonly CargoAboutCrate[];
};

/**
 One Android library artifact from licensee's JSON report.
 */
export type AndroidArtifact = {
  /**
   Maven group of the artifact.
   */
  readonly groupId: string;
  /**
   Maven artifact name.
   */
  readonly artifactId: string;
  /**
   Maven version of the artifact.
   */
  readonly version: string;
  /**
   SPDX licenses Maven metadata declares.
   */
  readonly spdxLicenses?: readonly {
    /**
     SPDX identifier of the license.
     */
    readonly identifier: string;
  }[];
  /**
   Licenses Maven metadata could not map to an SPDX identifier.
   */
  readonly unknownLicenses?: readonly unknown[];
};

/**
 Everything one call to {@link writeThirdPartyNotices} needs.
 */
export type ThirdPartyNoticesOptions = {
  /**
   Program name shown in the title, such as `Music Player`.
   */
  readonly programName: string;
  /**
   Program version shown in the title.
   */
  readonly programVersion: string;
  /**
   Platforms named between the version and `: license notices`.
   */
  readonly platforms: string;
  /**
   Paragraphs printed under the title before the program's own license.
   */
  readonly intro: readonly string[];
  /**
   The program's own license texts.
   */
  readonly projectLicenses: NoticeSection;
  /**
   Additional sections for bundled assets or runtimes.
   */
  readonly extraNotices: readonly NoticeSection[];
  /**
   Vendored Slint license text when the program uses Slint.
   */
  readonly slintLicense?: SlintLicense;
  /**
   Android library inputs when the product is an APK.
   */
  readonly androidLibraries?: AndroidLibraries;
  /**
   Folder holding the crate's Cargo.toml, about.toml and Cargo.lock.
   */
  readonly crateDirectory: string;
  /**
   Notice file to write.
   */
  readonly outputPath: string;
  /**
   Space-separated Cargo features to enable in cargo-about and cargo tree.
   */
  readonly features?: string;
  /**
   Skip `cargo fetch --locked`, for callers whose crates are already on disk.
   */
  readonly skipFetch?: boolean;
};
