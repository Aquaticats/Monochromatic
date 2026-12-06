/**
 The words the branch scan reads as a key are never in this package's own Markdown.

 A documentation page that quotes a log line of `mvm run` writes the placeholder
 `ephemeral-<eight hex digits>` where the run's own generated name stood, so a
 branch that adds such a page scans quiet on prose while the shape itself stays a
 finding. The page that made this file is the interrupted-run capture in
 `README.md`, and the case is issue 6786.

 The shape's own reader, `looksLikeAnEphemeralKeyName`, is private to
 `./branch-scan-keys.ts`, which this round may not change, so a word is asked
 through `holdsKeyMaterial`, the exported function the scan's `key` class runs, and
 the control at the end of this file proves that path reaches the shape.

 What this file reads is the package's own Markdown and not this machine's state: a
 page a branch adds is what a branch scan reads, so a placeholder missing from any
 page of this package is a finding this file keeps, whether or not a scan of the
 branch that added it still runs anywhere.

 @module
 */

import { readFileSync, } from 'node:fs';
import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  holdsKeyMaterial,
  tokensIn,
} from '../dist/final/node/index.mjs';

//region The Markdown this package writes

/**
 The package folder, one level above the folder this file stands in.
 */
const PACKAGE_FOLDER = join(
  import.meta.dirname,
  '..',
);

/**
 The folder names under the package that hold no Markdown this package writes:
 one is a build's output and one is links to other packages, whose own Markdown is
 theirs to keep right.
 */
const FOLDERS_HOLDING_NO_MARKDOWN_THIS_PACKAGE_WRITES: ReadonlySet<string> = new Set([
  'dist',
  'node_modules',
],);

/**
 The extension a page is written with.
 */
const MARKDOWN_EXTENSION = '.md';

/**
 The page a log line of `mvm run` is quoted in, which the walk below must reach for
 this file to say anything about that quotation at all.
 */
const README_FILE_NAME = 'README.md';

/**
 Every page under a folder.

 Symlinks are left alone, so a link into another package's folder is never read as
 this package's page.

 @param folder - the folder to read, which the walk reads recursively

 @returns the path of every page standing in it or below it, this folder's own
 pages first
 */
async function markdownFilesIn(folder: string,): Promise<readonly string[]> {
  /**
   The dirents of one folder, read once.
   */
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  /**
   The pages standing in this folder itself.
   */
  const pagesHere = entries
    .filter(function isAPage(entry,) {
      return entry.isFile() && entry.name.endsWith(MARKDOWN_EXTENSION,);
    },)
    .map(function pathOfPage(entry,) {
      return join(
        folder,
        entry.name,
      );
    },);
  /**
   The subfolders this walk reads, whose own pages stand below this one.
   */
  const subfolders = entries
    .filter(function isAReadableFolder(entry,) {
      return entry.isDirectory()
        && (!FOLDERS_HOLDING_NO_MARKDOWN_THIS_PACKAGE_WRITES.has(entry.name,));
    },)
    .map(function pathOfFolder(entry,) {
      return join(
        folder,
        entry.name,
      );
    },);
  /**
   The pages of every subfolder, each read by one walk of its own.
   */
  const pagesBelow = await Promise.all(
    subfolders.map(function pagesOf(subfolder,) {
      return markdownFilesIn(subfolder,);
    },),
  );
  return [...pagesHere, ...pagesBelow.flat(),];
}

/**
 The places in one page where a word is read as a key, named by the file and the
 line a reader acts on, and never by the word itself: a scan prints no value, and
 neither does this file.

 @param file - the page's path, as the place is written

 @param text - the page's whole text

 @returns one `file:line` place for each line holding such a word, in line order
 */
function keyWordPlacesIn({
  file,
  text,
}: {
  readonly file: string;
  readonly text: string;
},): readonly string[] {
  /**
   The page's lines, in the order a reader counts them.
   */
  const lines = text.split('\n',);
  return lines.flatMap(function placeOfLine(line, index,) {
    /**
     Whether any word of the line is one a key is read from.
     */
    const holdsAKeyWord = tokensIn(line,)
      .some(function isAKeyWord(word,) {
        return holdsKeyMaterial(word.text,);
      },);
    return holdsAKeyWord ? [`${file}:${String(index + 1,)}`] : [];
  },);
}

//endregion The Markdown this package writes

await describe({
  name: '',
  children: [
    describe({
      name: 'the Markdown of this package',
      children: [
        it({
          name: 'is read whole, the README that quotes a run log line among it',
          fn: async () => {
            /**
             Every page the package writes.
             */
            const files = await markdownFilesIn(PACKAGE_FOLDER,);
            expect(files.length,).toBeGreaterThan(0,);
            expect(
              files.map(function nameOf(path,) {
                return path.slice(PACKAGE_FOLDER.length + 1,);
              },),
            ).toContain(README_FILE_NAME,);
          },
        },),
        it({
          name: 'holds no word the scan reads as a key, so a generated name is written as a placeholder',
          fn: async () => {
            /**
             Every page the package writes.
             */
            const files = await markdownFilesIn(PACKAGE_FOLDER,);
            /**
             Every place a word is read as a key, the generated name of a run's own
             machine above all.
             */
            const places = files.flatMap(function placesInFile(file,) {
              return keyWordPlacesIn({
                file: file.slice(PACKAGE_FOLDER.length + 1,),
                text: readFileSync(file, 'utf8',),
              },);
            },);
            expect(places,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: holdsKeyMaterial.name,
      children: [
        it({
          name: 'reads a name joined from its parts as a key, so the page this file reads would fail on one',

          fn: async () => {
            /**
             A machine's generated name, joined from its parts so this file holds
             none whole, which is also how a page writes it and no run does.
             */
            const generatedName = [
              'ephemeral',
              '0a1b2c3d',
            ].join('-',);
            expect(holdsKeyMaterial(generatedName,),).toBe(true,);
            expect(holdsKeyMaterial('ephemeral-<eight hex digits>',),).toBe(false,);
            expect(holdsKeyMaterial('ephemeral-0a1b',),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
