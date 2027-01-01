/**
 Renders the sections that every program's notice file shares.
 
 @module
 */

import {
  heading,
  newline,
  subheading,
} from './format.ts';
import type {
  CargoAboutLicense,
  CargoAboutOutput,
  CargoAboutPackage,
  NoticeSection,
  SlintLicense,
} from './types.ts';

/**
 Renders the title and intro paragraphs of a notice file.
 
 @param title - title line between the equals-sign rules
 
 @param intro - paragraphs printed under the title
 
 @returns the title section, ending with a newline
 
 @example
 ```ts
 const title = renderTitleSection({ title: 'Program 1.0 for Linux: license notices', intro: [] });
 ```
 */
export function renderTitleSection({
  title,
  intro,
}: {
  readonly title: string;
  readonly intro: readonly string[];
}): string {
  return [
    heading(title,),
    ...intro,
    '',
  ].join(newline,);
}

/**
 Renders one titled section made of caller-supplied blocks.
 
 @param section - section heading and its blocks
 
 @returns the section text, ending with a newline
 
 @example
 ```ts
 const section = renderNoticeSection({ section: { heading: 'Assets', entries: [] } });
 ```
 */
export function renderNoticeSection({
  section,
}: {
  readonly section: NoticeSection;
}): string {
  /**
   Lines of the rendered section in print order.
   */
  const lines: string[] = [heading(section.heading,),];
  for (const entry of section.entries) {
    if (entry.heading !== undefined) lines.push(subheading(entry.heading,),);
    if (entry.lines !== undefined) lines.push(...entry.lines,);
    if (entry.text !== undefined) lines.push(
      entry.text,
      '',
    );
  }
  return lines.join(newline,);
}

/**
 Renders the Slint section with its license text and covered crates.
 
 @param slintLicense - vendored Slint license and its surrounding words
 
 @param crateKeys - crate keys of the Slint crates the section covers
 
 @returns the Slint section text, ending with a newline
 
 @example
 ```ts
 const section = renderSlintSection({ slintLicense, crateKeys: ['slint 1.19.1'] });
 ```
 */
export function renderSlintSection({
  slintLicense,
  crateKeys,
}: {
  readonly slintLicense: SlintLicense;
  readonly crateKeys: readonly string[];
}): string {
  return [
    heading(
      `Slint (${String(crateKeys.length,)} crates): ${slintLicense.name}`,
    ),
    slintLicense.description,
    '',
    ...[...crateKeys,].toSorted(function byString(
      left: string,
      right: string,
    ): number {
      if (left < right) return -1;
      if (left > right) return 1;
      return 0;
    },),
    '',
    subheading(`Text of ${slintLicense.id}`,),
    slintLicense.text
      .replaceAll(
      '\r\n',
      newline,
      )
      .trimEnd(),
    '',
  ].join(newline,);
}

/**
 Renders the Rust standard library section.
 
 @param rustcVersion - version string printed by `rustc --version`
 
 @param noticeText - converted standard-library notice
 
 @returns the standard-library section text, ending with a newline
 
 @example
 ```ts
 const section = renderRustStandardLibrarySection({ rustcVersion: 'rustc 1.0', noticeText: 'notice' });
 ```
 */
export function renderRustStandardLibrarySection({
  rustcVersion,
  noticeText,
}: {
  readonly rustcVersion: string;
  readonly noticeText: string;
}): string {
  return renderNoticeSection({
    section: {
      heading: 'The Rust standard library',
      entries: [{
        lines: [
          `Compiled into the program from ${rustcVersion}. This is the notice that toolchain ships (share/doc/rust/COPYRIGHT-library.html), converted to text. It names the licenses of the standard library and of the crates the standard library is built from, with their notices.`,
          '',
        ],
        text: noticeText,
      },],
    },
  },);
}

/**
 Makes the `name version` key used in crate lists and coverage checks.
 
 @param item - package name and version
 
 @returns key string printed in a crate list
 
 @example
 ```ts
 const key = crateKey({ name: 'slint', version: '1.19.1' });
 ```
 */
export function crateKey(item: {
  readonly name: string;
  readonly version: string;
},): string {
  return `${item.name} ${item.version}`;
}

/**
 Reads the first crate of a license entry.
 
 @param license - license entry whose first crate is wanted
 
 @returns first crate entry
 
 @throws when the license entry lists no crates
 */
function firstCrateOf(license: CargoAboutLicense,): CargoAboutPackage {
  /**
   First crate entry under this license text.
   */
  const [first] = license.used_by;
  if (first === undefined) {
    throw new Error(`cargo-about license ${license.id} has no crates`,);
  }
  return first.crate;
}

/**
 Renders one license text entry inside the Rust crates section.
 
 @param license - license entry with its text and covered crates
 
 @param crateKeys - distinct crate keys under this license text, in name order
 
 @returns lines for this license entry, followed by the text
 
 @example
 ```ts
 const entry = renderCrateLicense({ license, crateKeys: ['slint 1.19.1'] });
 ```
 */
function renderCrateLicense({
  license,
  crateKeys,
}: {
  readonly license: CargoAboutLicense;
  readonly crateKeys: readonly string[];
}): readonly string[] {
  /**
   Where cargo-about took the text from, or that it used the standard text.
   */
  const sourcePath: unknown = license.source_path;
  /**
   Where cargo-about took the text from, or that it used the standard text.
   */
  const source = ((typeof sourcePath) !== 'string') || (sourcePath.length === 0)
    ? 'Text: the standard text of this license (no crate file was recognized)'
    : `Text from the crate file ${sourcePath
      .replaceAll(
        '\\',
        '/',
      )
      .split('/',)
      .slice(-2,)
      .join('/',)}`;
  return [
    subheading(
      `Rust crates under ${license.name} (${license.id}): ${String(crateKeys.length,)} crates`,
    ),
    ...crateKeys,
    '',
    source,
    '',
    license.text
      .replaceAll(
      '\r\n',
      newline,
      )
      .trim(),
    '',
  ];
}

/**
 Renders the Rust crates section grouped by license text.
 
 @param about - cargo-about output with license texts and covered crates
 
 @param accepted - accepted SPDX identifiers printed in preference order
 
 @param slintCrateKeys - crate keys covered by the Slint section
 
 @returns the crates section text, ending with a newline
 
 @example
 ```ts
 const section = renderCratesSection({ about, accepted: ['MIT'], slintCrateKeys: [] });
 ```
 */
export function renderCratesSection({
  about,
  accepted,
  slintCrateKeys,
}: {
  readonly about: CargoAboutOutput;
  readonly accepted: readonly string[];
  readonly slintCrateKeys: readonly string[];
}): string {
  /**
   Number of distinct crates cargo-about covered plus any Slint crates.
   */
  const coveredCount = new Set(about.licenses
    .flatMap(function keysOf(license,) {
      return license.used_by
        .map(function keyOf(used,) {
          return crateKey(used.crate,);
        },);
    },),).size + slintCrateKeys.length;
  /**
   Lines of the crates section in print order.
   */
  const lines: string[] = [
    heading(
      `Rust crates (${String(coveredCount,)} crates, ${String(about.licenses
        .length
        + (slintCrateKeys.length > 0 ? 1 : 0),)} license texts)`,
    ),
    `Each entry below is one license text and the crates it covers. When a crate offers several licenses, the first of these is the one listed: ${accepted.join(', ',)}.`,
    '',
  ];
  if (slintCrateKeys.length > 0) {
    lines.push(
      `The ${String(slintCrateKeys.length,)} Slint crates are covered by the Slint section above, with the text of their license.`,
      '',
    );
  }
  /**
   License entries sorted by id and then by their first crate key.
   */
  const sortedLicenses = [...about.licenses,].toSorted(function compareLicenses(
    left: CargoAboutLicense,
    right: CargoAboutLicense,
  ): number {
    return left.id
      .localeCompare(right.id,)
      || crateKey(firstCrateOf(left,),)
        .localeCompare(crateKey(firstCrateOf(right,),));
  },);
  for (const license of sortedLicenses) {
    /**
     Distinct crate keys under this license text, in name order.
     */
    const crateKeys = [...new Set(license.used_by
      .map(function keyOf(used,) {
        return crateKey(used.crate,);
      },),),].toSorted(function byString(
        left: string,
        right: string,
      ): number {
        if (left < right) return -1;
        if (left > right) return 1;
        return 0;
      },);
    lines.push(...renderCrateLicense({
      license,
      crateKeys,
    },),);
  }
  return lines.join(newline,);
}
