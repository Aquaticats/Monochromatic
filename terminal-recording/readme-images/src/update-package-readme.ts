/**
 Drawing the pictures of a package's recordings and putting them into its
 README, for each scenario recorded in every shell.
 
 @module
 */

import {
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  buildReadmeImages,
  LAST_SCREEN,
} from './build-images.ts';
import { ReadmeImagesError, } from './errors.ts';
import {
  everyShellSnippet,
  findSnippets,
  README_SHELLS,
} from './every-shell-snippet.ts';
import { unescapeHtmlAttribute, } from './html-text.ts';

/**
 Folder with a package's recordings.
 */
const RECORDING_FOLDER = 'asset/readme';

/**
 Start of the alternative text a snippet gets, which another shell's name
 follows in the other pictures.
 */
const ALT_START = 'Terminal recording';

/**
 Says which shell a picture shows, for a reader who does not see it.

 @param altText - text of the picture shown directly

 @param label - shell name a reader knows

 @returns text for the picture of this shell
 */
function altTextInShell({
  altText,
  label,
}: {
  readonly altText: string;
  readonly label: string;
},): string {
  return altText.startsWith(ALT_START,)
    ? `${ALT_START} in ${label}${altText.slice(ALT_START.length,)}`
    : `In ${label}: ${altText}`;
}

/**
 Draws the pictures of every scenario a package has recorded in every shell
 and replaces its snippets in the README. The alternative text stays.
 
 @param repositoryRoot - absolute repository root
 
 @param packagePath - repository-relative package folder
 
 @returns names of the scenarios put into the README
 
 @throws ReadmeImagesError when a recording is missing or the README has no snippet for it
 
 @example
 ```ts
 await updatePackageReadme({ repositoryRoot: '/repo', packagePath: 'package/demo/cli' });
 ```
 */
export async function updatePackageReadme({
  repositoryRoot,
  packagePath,
}: {
  readonly repositoryRoot: string;
  readonly packagePath: string;
},): Promise<readonly string[]> {
  /**
   Ending of the recording that is shown directly.
   */
  const [{ ending: shownEnding, },] = README_SHELLS;
  /**
   Ending of its cast file.
   */
  const directEnding = `${shownEnding}.cast`;
  /**
   Scenarios recorded in every shell.
   */
  const stems = (await readdir(join(
    repositoryRoot,
    packagePath,
    RECORDING_FOLDER,
  ),))
    .filter(function isDirect(name,): boolean {
      return name.endsWith(directEnding,);
    },)
    .map(function stemOf(name,): string {
      return name.slice(
        0,
        -directEnding.length,
      );
    },)
    .toSorted();
  /**
   Path of the README.
   */
  const readmePath = join(
    repositoryRoot,
    packagePath,
    'README.md',
  );
  for (const stem of stems) {
    /**
     Cast path without its shell and ending.
     */
    const castStart = `${packagePath}/${RECORDING_FOLDER}/${stem}`;
    /**
     README as the scenario before this one left it.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each scenario changes the README the next one reads.
    const readme = await readFile(
      readmePath,
      'utf8',
    );
    /**
     Snippets of this scenario, also from before it was recorded in every shell.
     */
    const found = findSnippets({
      readme,
      castPaths: [
        `${castStart}${directEnding}`,
        `${castStart}.cast`,
      ],
    },);
    /**
     First of them, whose alternative text says what is shown.
     */
    const [first,] = found;
    if (first === undefined) {
      throw new ReadmeImagesError({
        detail: `${packagePath}/README.md shows no picture of ${stem}; add its snippet once, and this command keeps it up to date`,
      },);
    }
    /**
     What the recording shows.
     */
    const altText = unescapeHtmlAttribute(first.escapedAlt,);
    /**
     Snippet of each shell.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- see above.
    const snippets = await Promise.all(README_SHELLS.map(async function drawShell(
      {
        ending,
        label,
      },
      index,
    ): Promise<string> {
      /**
       Pictures of this shell.
       */
      const built = await buildReadmeImages({
        inputPath: `${castStart}${ending}.cast`,
        description: index === 0 ? altText : altTextInShell({
          altText,
          label,
        },),
        stillTime: LAST_SCREEN,
        repositoryRoot,
        cwd: repositoryRoot,
      },);
      return built.snippet;
    },),);
    /**
     README with each snippet replaced, from the last one so that places stay true.
     */
    const updated = found.reduceRight(
      function replaceSnippet(
        text,
        {
          start,
          end,
        },
      ): string {
        return `${text.slice(
          0,
          start,
        )}${everyShellSnippet(snippets,)}${text.slice(end,)}`;
      },
      readme,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- see above.
    await writeFile(
      readmePath,
      updated,
    );
  }
  return stems;
}
