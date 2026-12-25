/**
 The file Gradle verifies downloads against, `gradle/verification-metadata.xml` of a build: what a new one starts from,
 and what one records.

 Gradle writes and reads the format (`--write-verification-metadata`, its user guide's "Securing Dependencies").

 @module
 */

import { join, } from 'node:path';

/**
 Where a build's checksum file is, from the build's folder.
 */
export const CHECKSUM_FILE: string = join(
  'gradle',
  'verification-metadata.xml',
);

/**
 What a new file holds before Gradle fills in the libraries: checksums are checked, signatures are not, and the `-sources`
 and `-javadoc` archives an editor fetches to show documentation pass unchecked, as no build runs them.
 */
export const EMPTY_CHECKSUM_FILE = `<?xml version="1.0" encoding="UTF-8"?>
<verification-metadata xmlns="https://schema.gradle.org/dependency-verification" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="https://schema.gradle.org/dependency-verification https://schema.gradle.org/dependency-verification/dependency-verification-1.3.xsd">
   <configuration>
      <verify-metadata>true</verify-metadata>
      <verify-signatures>false</verify-signatures>
      <trusted-artifacts>
         <trust file=".*-javadoc[.]jar" regex="true"/>
         <trust file=".*-sources[.]jar" regex="true"/>
      </trusted-artifacts>
   </configuration>
</verification-metadata>
`;

/**
 How the line starts that names what the file was written from. Gradle reads the file as XML and takes no notice of a
 comment.
 */
const DECLARATIONS_LINE_LEAD = '<!-- written from declarations with the SHA-256 ';

/**
 The file with one line naming what it was written from, under its first line, the XML declaration.

 @param text - the content, as Gradle wrote it

 @param digest - digest of the build's declarations

 @returns the content with the line

 @example
 ```ts
 withDeclarationsDigest({ text: EMPTY_CHECKSUM_FILE, digest: 'aaaa', });
 ```
 */
export function withDeclarationsDigest({
  text,
  digest,
}: {
  readonly text: string;
  readonly digest: string;
},): string {
  /**
   Where the second line starts.
   */
  const at = text.indexOf('\n',) + 1;
  return `${text.slice(
    0,
    at,
  )}${DECLARATIONS_LINE_LEAD}${digest} -->\n${text.slice(at,)}`;
}

/**
 The digest a file names as what it was written from.

 @param text - the file's content

 @returns the digest, or an empty string when the file names none

 @example
 ```ts
 declarationsDigestIn(EMPTY_CHECKSUM_FILE,); // ''
 ```
 */
export function declarationsDigestIn(text: string,): string {
  /**
   Where the line starts.
   */
  const at = text.indexOf(DECLARATIONS_LINE_LEAD,);
  if (at === (-1)) return '';
  /**
   Where the digest starts.
   */
  const from = at + DECLARATIONS_LINE_LEAD.length;
  return text.slice(
    from,
    text.indexOf(
      ' ',
      from,
    ),
  );
}

/**
 One attribute's value in a line of the file.

 @param line - the line

 @param name - the attribute

 @returns the value, or an empty string when the line has no such attribute

 @example
 ```ts
 attributeOf({ line: '<artifact name="a.jar">', name: 'name', }); // 'a.jar'
 ```
 */
function attributeOf({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
},): string {
  /**
   The attribute's start.
   */
  const lead = ` ${name}="`;
  /**
   Where it stands.
   */
  const at = line.indexOf(lead,);
  if (at === (-1)) return '';
  /**
   Where its value starts.
   */
  const from = at + lead.length;
  return line.slice(
    from,
    line.indexOf(
      '"',
      from,
    ),
  );
}

/**
 The checksums a file records, by library file.

 @param text - the file's content, as Gradle writes it, one element on a line

 @returns each library file, as `group:name:version/file`, with every SHA-256 it may have

 @example
 ```ts
 checksumsIn(EMPTY_CHECKSUM_FILE,).size; // 0
 ```
 */
export function checksumsIn(text: string,): ReadonlyMap<string, ReadonlySet<string>> {
  /**
   What has been read.
   */
  const found = new Map<string, Set<string>>();
  /**
   The library and file the lines being read belong to.
   */
  const at = {
    component: '',
    artifact: '',
  };
  for (const line of text.split('\n',)) {
    /**
     The line without its indentation, which starts with its element.
     */
    const element = line.trimStart();
    if (element.startsWith('<component ',)) at.component = [
      attributeOf({
        line,
        name: 'group',
      },),
      attributeOf({
        line,
        name: 'name',
      },),
      attributeOf({
        line,
        name: 'version',
      },),
    ].join(':',);
    if (element.startsWith('<artifact ',)) at.artifact = attributeOf({
      line,
      name: 'name',
    },);
    if (element.startsWith('<sha256 ',) || element.startsWith('<also-trust ',)) {
      /**
       The library file this checksum is for.
       */
      const key = `${at.component}/${at.artifact}`;
      found.set(
        key,
        (found.get(key,) ?? new Set<string>()).add(attributeOf({
          line,
          name: 'value',
        },),),
      );
    }
  }
  return found;
}

/**
 The library files whose content changed under the same version: a checksum the new file records that the old one did not
 accept. A library file only one of the two names is an update, and says nothing.

 @param before - the old file's content

 @param after - the new file's content

 @returns each such library file

 @example
 ```ts
 changedContent({ before: EMPTY_CHECKSUM_FILE, after: EMPTY_CHECKSUM_FILE, }); // []
 ```
 */
export function changedContent({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): readonly string[] {
  /**
   What the old file accepted.
   */
  const accepted = checksumsIn(before,);
  return [...checksumsIn(after,),].filter(function isNewContent([key, values,]: readonly [
    string,
    ReadonlySet<string>
  ],): boolean {
    /**
     What this library file could be.
     */
    const known = accepted.get(key,);
    return (known !== undefined) && [...values,].some(function isUnknown(value: string,): boolean {
      return !known.has(value,);
    },);
  },)
    .map(function keyOf([key,]: readonly [
      string,
      ReadonlySet<string>
    ],): string {
      return key;
    },);
}
