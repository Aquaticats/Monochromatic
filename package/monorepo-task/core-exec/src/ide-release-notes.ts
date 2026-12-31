/**
 The release notes of the products: the placeholders of their text filled with the values of a run.
 `write-ide-release-notes.ts`, `write-system-monitor-release-notes.ts` and `write-browser-selector-release-notes.ts` are
 the steps that write them.

 Pure functions without `node:` or workspace imports.

 @module
 */

import { BROWSER_SELECTOR_NOTES_TEXT, } from './browser-selector-release-notes-text.ts';
import { IDE_NOTES_TEXT, } from './ide-release-notes-text.ts';
import { SYSTEM_MONITOR_NOTES_TEXT, } from './system-monitor-release-notes-text.ts';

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
 The values every product's notes placeholders are filled with, besides the IDE's compiler line.
 */
export type ReleaseNoteValues = {
  readonly version: string;
  readonly sha: string;
  readonly runUrl: string;
  readonly tag: string;
  readonly repository: string;
};

/**
 Puts each value where its placeholder stands, in the order given, taking the value as it is.

 @param text - The notes text before filling

 @param values - Each placeholder and its value, in order

 @returns The notes

 @example
 ```ts
 const notes = productReleaseNotes({ text: '@VERSION@', values: [['@VERSION@', '0.2.0',],], });
 ```
 */
export function productReleaseNotes({
  text,
  values,
}: {
  readonly text: string;
  readonly values: readonly (
    readonly [
      string,
      string,
    ]
  )[];
},): string {
  return values.reduce(
    function fill(
      filled: string,
      [placeholder = '', value = '',]: readonly string[],
    ): string {
      return filled.split(placeholder,)
        .join(value,);
    },
    text,
  );
}

/**
 The placeholders of a product's notes filled with the values of a run, besides the IDE's compiler line.

 @param text - The text of the product's notes

 @param values - The values of the run

 @returns The notes

 @example
 ```ts
 const notes = productReleaseNotesOfText({ text: '@VERSION@', values: { version: '1', sha: 'a', runUrl: 'u', tag: 't', repository: 'o/r', }, });
 ```
 */
export function productReleaseNotesOfText({
  text,
  values,
}: {
  readonly text: string;
  readonly values: ReleaseNoteValues;
},): string {
  return productReleaseNotes({
    text,
    values: [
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
    ],
  },);
}

/**
 The IDE release notes: the placeholders of `ide-release-notes-text.ts` filled with the values of a run, the compiler
 sentence included.

 @param values - The values of the run

 @returns The notes

 @example
 ```ts
 const notes = ideReleaseNotes({ version: '0.2.0', sha: 'abc', runUrl: 'u', tag: 'ide-v0.2.0', repository: 'o/r', rustc: 'rustc 1.99.1', },);
 ```
 */
export function ideReleaseNotes(
  values: ReleaseNoteValues & { readonly rustc: string; },
): string {
  return productReleaseNotes({
    text: IDE_NOTES_TEXT,
    values: [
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
    ],
  },);
}

/**
 The system monitor release notes: the placeholders of `system-monitor-release-notes-text.ts` filled with the values of
 a run.

 @param values - The values of the run

 @returns The notes

 @example
 ```ts
 const notes = systemMonitorReleaseNotes({ version: '0.2.0', sha: 'abc', runUrl: 'u', tag: 'system-monitor-v0.2.0', repository: 'o/r', },);
 ```
 */
export function systemMonitorReleaseNotes(values: ReleaseNoteValues,): string {
  return productReleaseNotesOfText({
    text: SYSTEM_MONITOR_NOTES_TEXT,
    values,
  },);
}

/**
 The Browser Selector release notes: the placeholders of `browser-selector-release-notes-text.ts` filled with the values
 of a run.

 @param values - The values of the run

 @returns The notes

 @example
 ```ts
 const notes = browserSelectorReleaseNotes({ version: '0.1.0', sha: 'abc', runUrl: 'u', tag: 'browser-selector-v0.1.0', repository: 'o/r', },);
 ```
 */
export function browserSelectorReleaseNotes(values: ReleaseNoteValues,): string {
  return productReleaseNotesOfText({
    text: BROWSER_SELECTOR_NOTES_TEXT,
    values,
  },);
}
