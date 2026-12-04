/**
 Tests for the content-tree assertions `publish:verify --only-content` makes.

 The fixture is a throwaway content tree of this suite's own: three languages, a
 paired page, an unpaired page the decisions file allows, and, in the failing
 case, an unpaired page nothing allows. The English-only exemption is checked
 from both sides, so an exemption that outlived its page is a failure too.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  assertVerifyLines,
  contentTreeLines,
  missingSiblingTranslations,
  postFileNames,
  staleSiblingExemptions,
  VerifyFailedError,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The page the decisions file keeps English-only, which the exemption names.
 */
const ENGLISH_ONLY_PAGE = 'guess-the-tagline.mdx';

/**
 Posts both an English page and its Catalan copy hold.
 */
const PAIRED_PAGE = 'about.mdx';

/**
 A post that exists in no language, written where the tree has no Catalan copy
 for it.
 */
const UNPAIRED_PAGE = 'orphan.mdx';

/**
 Write a content tree holding the named files, one directory per language.

 @param root - directory to write the tree into

 @param files - repository-relative paths under the content directory

 @returns the content directory the tree lives in
 */
async function writeContentTree(
  {
    root,
    files,
  }: {
    readonly root: string;
    readonly files: readonly string[];
  },
): Promise<string> {
  /**
   The content directory one folder per language lives in.
   */
  const contentDir = join(
    root,
    'content',
  );
  await Promise.all(files.map(async function writeOne(relativePath: string,) {
    await mkdir(
      join(
        contentDir,
        relativePath,
        '..',
      ),
      { recursive: true, },
    );
    await writeFile(
      join(
        contentDir,
        relativePath,
      ),
      '# a fixture post\n',
      'utf8',
    );
  },),);
  return contentDir;
}

/**
 A tree where every English post is paired or exempt, which must pass.
 */
const PAIRED_TREE = [
  `en/${PAIRED_PAGE}`,
  `ca/${PAIRED_PAGE}`,
  `en/${ENGLISH_ONLY_PAGE}`,
  'zh/mdx.mdx',
] as const;

/**
 A tree holding an English post with no Catalan sibling and no exemption.
 */
const UNPAIRED_TREE = [
  ...PAIRED_TREE,
  `en/${UNPAIRED_PAGE}`,
] as const;

/**
 A tree whose exempt page is gone, so the exemption names nothing.
 */
const STALE_EXEMPTION_TREE = [
  `en/${PAIRED_PAGE}`,
  `ca/${PAIRED_PAGE}`,
] as const;

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: postFileNames.name,
      children: [
        it({
          name: 'lists a language directory’s posts, sorted, and no other entry',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'verify-content-',
            ),);
            /**
             The content directory the fixture tree lives in.
             */
            const contentDir = await writeContentTree({
              root: scratch.path,
              files: [...PAIRED_TREE, 'en/notes.txt',],
            },);
            expect(await postFileNames({
              contentDir,
              language: 'en',
            },),).toStrictEqual([
              PAIRED_PAGE,
              ENGLISH_ONLY_PAGE,
            ].toSorted(),);
          },
        },),
      ],
    },),

    describe({
      name: missingSiblingTranslations.name,
      children: [
        it({
          name: 'answers nothing when every English post is paired or exempt',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'verify-content-',
            ),);
            /**
             The content directory the fixture tree lives in.
             */
            const contentDir = await writeContentTree({
              root: scratch.path,
              files: PAIRED_TREE,
            },);
            expect(await missingSiblingTranslations({ contentDir, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'names an English post no Catalan copy and no exemption covers',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'verify-content-',
            ),);
            /**
             The content directory the fixture tree lives in.
             */
            const contentDir = await writeContentTree({
              root: scratch.path,
              files: UNPAIRED_TREE,
            },);
            expect(await missingSiblingTranslations({ contentDir, },),).toStrictEqual([UNPAIRED_PAGE,],);
          },
        },),
      ],
    },),

    describe({
      name: staleSiblingExemptions.name,
      children: [
        it({
          name: 'answers nothing while the exempt page exists',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'verify-content-',
            ),);
            /**
             The content directory the fixture tree lives in.
             */
            const contentDir = await writeContentTree({
              root: scratch.path,
              files: PAIRED_TREE,
            },);
            expect(await staleSiblingExemptions({ contentDir, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'names an exemption whose English page is gone',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'verify-content-',
            ),);
            /**
             The content directory the fixture tree lives in.
             */
            const contentDir = await writeContentTree({
              root: scratch.path,
              files: STALE_EXEMPTION_TREE,
            },);
            expect(await staleSiblingExemptions({ contentDir, },),).toStrictEqual([ENGLISH_ONLY_PAGE,],);
          },
        },),
      ],
    },),

    describe({
      name: contentTreeLines.name,
      children: [
        it({
          name: 'answers one passing line per assertion for a paired tree',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'verify-content-',
            ),);
            /**
             The content directory the fixture tree lives in.
             */
            const contentDir = await writeContentTree({
              root: scratch.path,
              files: PAIRED_TREE,
            },);
            /**
             The assertions that tree answered.
             */
            const lines = await contentTreeLines({ contentDir, },);
            expect(lines,).toHaveLength(2,);
            expect(lines.map(function isOk(line,) {
              return line.ok;
            },),).toStrictEqual([true, true,],);
            expect(lines[0]?.message.startsWith('ok ',),).toBe(true,);
          },
        },),
        it({
          name: 'fails the pairing line and the exemption line for a tree that breaks both',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'verify-content-',
            ),);
            /**
             The content directory the fixture tree lives in.
             */
            const contentDir = await writeContentTree({
              root: scratch.path,
              files: UNPAIRED_TREE,
            },);
            /**
             The assertions that tree answered.
             */
            const lines = await contentTreeLines({ contentDir, },);
            expect(lines,).toHaveLength(2,);
            expect(lines[0]?.ok,).toBe(false,);
            expect(lines[0]?.message,).toContain(UNPAIRED_PAGE,);
            expect(() => assertVerifyLines(lines,),).toThrow(VerifyFailedError,);
          },
        },),
      ],
    },),
  ],
},);
