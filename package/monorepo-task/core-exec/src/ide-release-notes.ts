/**
 The IDE release notes: the placeholders of `ide-release-notes-text.ts` filled with the values of a run.
 `write-ide-release-notes.ts` is the step that writes them.

 Pure functions without `node:` or workspace imports.

 @module
 */

import { IDE_NOTES_TEXT, } from './ide-release-notes-text.ts';

/**
 What the notes say the release was built with: both legs install the stable toolchain on the day they build, so the two
 lines normally match.

 @param x64 - `rustc --version` of the x64 leg

 @param arm64 - `rustc --version` of the arm64 leg

 @returns One line when they match, else both with their architectures

 @example
 ```ts
 const rustc = compilersSentence({ x64: 'rustc 1.99.1', arm64: 'rustc 1.99.1', },); // 'rustc 1.99.1'
 ```
 */
export function compilersSentence(
  {
    x64,
    arm64,
  }: {
    readonly x64: string;
    readonly arm64: string;
  },
): string {
  return x64 === arm64 ? x64 : `${x64} (x86_64) and ${arm64} (arm64)`;
}

/**
 Puts each value where its placeholder stands, in the order given, taking the value as it is.

 @param values - The values of the run

 @returns The notes

 @example
 ```ts
 const notes = ideReleaseNotes({ version: '0.2.0', sha: 'abc', runUrl: 'u', tag: 'ide-v0.2.0', repository: 'o/r', rustc: 'rustc 1.99.1', },);
 ```
 */
export function ideReleaseNotes(
  values: {
    readonly version: string;
    readonly sha: string;
    readonly runUrl: string;
    readonly tag: string;
    readonly repository: string;
    readonly rustc: string;
  },
): string {
  return [
    [
      '@VERSION@',
      values.version,
    ],
    [
      '@SHA@',
      values.sha,
    ],
    [
      '@RUN_URL@',
      values.runUrl,
    ],
    [
      '@TAG@',
      values.tag,
    ],
    [
      '@REPO@',
      values.repository,
    ],
    [
      '@RUSTC@',
      values.rustc,
    ],
  ].reduce(
    function fill(
      text: string,
      [placeholder = '', value = '',]: readonly string[],
    ): string {
      return text.split(placeholder,)
        .join(value,);
    },
    IDE_NOTES_TEXT,
  );
}
