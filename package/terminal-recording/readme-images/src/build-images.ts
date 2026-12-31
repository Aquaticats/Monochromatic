/**
 One command's work: validate a cast, render its four pictures and build the
 README snippet.
 
 @module
 */

import {
  mkdtemp,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import {
  ASG_IMAGE,
  renderAsgSvg,
  type ProgramRunner,
} from './asg.ts';
import {
  parseStillTime,
  readCastInput,
} from './cast-input.ts';
import {
  ReadmeImagesError,
} from './errors.ts';
import {
  normalizeDescription,
} from './html-text.ts';
import { lastScreenTime, } from './last-screen-time.ts';
import {
  pictureFileNames,
  renderReadmePictureSnippet,
  svgDimensions,
  type PictureFileNames,
} from './snippet.ts';
import {
  checkedTheme,
  type Theme,
} from './themes.ts';

/**
 Prefix of the temporary folder created beside the cast during rendering.
 */
const TEMPORARY_FOLDER_PREFIX = '.readme-images-';

/**
 Still time that stands for the last screen of the recording.
 */
export const LAST_SCREEN = 'end';

/**
 Line feed ending every picture file, as the repository final-newline policy
 requires.
 */
const LINE_FEED = '\n';

/**
 Result of rendering one recording's README pictures.
 */
export type BuiltReadmeImages = {
  /**
   Repository path of the cast file.
   */
  readonly castPath: string;
  /**
   Names of the four generated picture files.
   */
  readonly files: PictureFileNames;
  /**
   Shared pixel width of the four pictures.
   */
  readonly width: number;
  /**
   Shared pixel height of the four pictures.
   */
  readonly height: number;
  /**
   README snippet linking every picture to the player page.
   */
  readonly snippet: string;
};

/**
 Temporary folder beside the cast that removes itself when the scope ends.
 */
type TemporaryFolder = AsyncDisposable & {
  /**
   Absolute path of the created folder.
   */
  readonly path: string;
};

/**
 Creates a private temporary folder in the cast folder.
 
 @param parent - cast folder that will hold the temporary folder
 
 @returns disposable temporary folder
 
 @throws when the folder cannot be created
 */
async function createTemporaryFolder(parent: string,): Promise<TemporaryFolder> {
  /**
   Absolute path of the created folder.
   */
  const path = await mkdtemp(join(
    parent,
    TEMPORARY_FOLDER_PREFIX,
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Renders one picture with asg into the temporary folder.
 
 @param assetDirectory - cast folder mounted into the container
 
 @param castFileName - cast file name relative to that folder
 
 @param outputRelativePath - output path relative to that folder
 
 @param theme - checked theme
 
 @param stillTimeSeconds - still-frame time, absent for the animated picture
 
 @param image - container image holding asg
 
 @param runProgram - process runner, absent for the real container runner
 
 @throws ReadmeImagesError when asg fails
 */
async function renderPicture({
  assetDirectory,
  castFileName,
  outputRelativePath,
  theme,
  stillTimeSeconds,
  image,
  runProgram,
}: {
  readonly assetDirectory: string;
  readonly castFileName: string;
  readonly outputRelativePath: string;
  readonly theme: Theme;
  readonly stillTimeSeconds?: number;
  readonly image: string;
  readonly runProgram?: ProgramRunner;
},): Promise<void> {
  await renderAsgSvg({
    assetDirectory,
    castFileName,
    outputRelativePath,
    theme,
    image,
    ...((stillTimeSeconds === undefined) ? {} : { stillTimeSeconds, }),
    ...((runProgram === undefined) ? {} : { runProgram, }),
  },);
}

/**
 Reads one rendered SVG from the temporary folder.
 
 @param castDirectory - cast folder
 
 @param relativePath - SVG path relative to the cast folder
 
 @returns SVG text
 */
async function readTemporaryPicture({
  castDirectory,
  relativePath,
}: {
  readonly castDirectory: string;
  readonly relativePath: string;
},): Promise<string> {
  /**
   File path of the rendered picture.
   */
  const path = join(
    castDirectory,
    relativePath,
  );
  /**
   SVG text asg wrote.
   */
  const svg = await readFile(
    path,
    'utf8',
  );
  /**
   SVG text with exactly one final line feed.
   */
  const normalized = svg.endsWith(LINE_FEED,) ? svg : `${svg}${LINE_FEED}`;
  if (normalized !== svg) {
    await writeFile(
      path,
      normalized,
    );
  }
  return normalized;
}

/**
 Moves one rendered picture from the temporary folder into place.
 
 @param castDirectory - cast folder
 
 @param relativePath - source path relative to the cast folder
 
 @param fileName - final picture file name in the cast folder
 */
async function movePicture({
  castDirectory,
  relativePath,
  fileName,
}: {
  readonly castDirectory: string;
  readonly relativePath: string;
  readonly fileName: string;
},): Promise<void> {
  await rename(
    join(
      castDirectory,
      relativePath,
    ),
    join(
      castDirectory,
      fileName,
    ),
  );
}

/**
 Renders the four README pictures of one cast and returns its snippet.
 
 Each picture renders into a temporary folder beside the cast and moves into
 place only after all four succeed, so a failed conversion leaves existing
 pictures untouched. The same cast, description and still time produce the
 same picture bytes on every run.
 
 @param inputPath - cast path on the command line
 
 @param description - short text saying what the recording shows
 
 @param stillTime - still-frame time in seconds, as command-line text, or `end` for the last screen
 
 @param repositoryRoot - absolute repository root
 
 @param cwd - absolute current working directory for relative paths
 
 @param image - container image holding asg
 
 @param runProgram - process runner, replaced by tests
 
 @returns generated file names, dimensions and README snippet
 
 @throws ReadmeImagesError when input validation or asg conversion fails
 
 @example
 ```ts
 await buildReadmeImages({ inputPath: 'package/a/cli/asset/readme/a.cast', description: 'Demo', stillTime: '1', repositoryRoot: '/repo', cwd: '/repo' });
 ```
 */
export async function buildReadmeImages({
  inputPath,
  description,
  stillTime,
  repositoryRoot,
  cwd,
  image = ASG_IMAGE,
  runProgram,
}: {
  readonly inputPath: string;
  readonly description: string;
  readonly stillTime: string;
  readonly repositoryRoot: string;
  readonly cwd: string;
  readonly image?: string;
  readonly runProgram?: ProgramRunner;
},): Promise<BuiltReadmeImages> {
  /**
   Normalized alternative text.
   */
  const altText = normalizeDescription(description,);
  /**
   Cast input checked against the repository path and asciicast rules.
   */
  const cast = await readCastInput({
    inputPath,
    repositoryRoot,
    cwd,
  },);
  /**
   Still-frame time in seconds.
   */
  const stillTimeSeconds = stillTime === LAST_SCREEN
    ? lastScreenTime(cast.text,)
    : parseStillTime(stillTime,);
  /**
   File names of the four pictures.
   */
  const files = pictureFileNames(cast.stem,);
  /**
   Checked light theme.
   */
  const lightTheme = checkedTheme('light',);
  /**
   Checked dark theme.
   */
  const darkTheme = checkedTheme('dark',);
  /**
   Temporary folder that removes itself when its scope ends.
   */
  await using temporaryFolder = await createTemporaryFolder(cast.castDirectory,);
  /**
   Absolute path of the temporary folder.
   */
  const temporaryDirectory = temporaryFolder.path;
  /**
   Temporary folder name relative to the mounted cast directory.
   */
  const temporaryFolderName = basename(temporaryDirectory,);
  /**
   Output file of each picture inside the temporary folder.
   */
  const temporaryPaths: Readonly<Record<keyof PictureFileNames, string>> = {
    animatedLight: `${temporaryFolderName}/${files.animatedLight}`,
    animatedDark: `${temporaryFolderName}/${files.animatedDark}`,
    stillLight: `${temporaryFolderName}/${files.stillLight}`,
    stillDark: `${temporaryFolderName}/${files.stillDark}`,
  };
  await renderPicture({
    assetDirectory: cast.castDirectory,
    castFileName: cast.castFileName,
    outputRelativePath: temporaryPaths.animatedLight,
    theme: lightTheme,
    image,
    ...((runProgram === undefined) ? {} : { runProgram, }),
  },);
  await renderPicture({
    assetDirectory: cast.castDirectory,
    castFileName: cast.castFileName,
    outputRelativePath: temporaryPaths.animatedDark,
    theme: darkTheme,
    image,
    ...((runProgram === undefined) ? {} : { runProgram, }),
  },);
  await renderPicture({
    assetDirectory: cast.castDirectory,
    castFileName: cast.castFileName,
    outputRelativePath: temporaryPaths.stillLight,
    theme: lightTheme,
    stillTimeSeconds,
    image,
    ...((runProgram === undefined) ? {} : { runProgram, }),
  },);
  await renderPicture({
    assetDirectory: cast.castDirectory,
    castFileName: cast.castFileName,
    outputRelativePath: temporaryPaths.stillDark,
    theme: darkTheme,
    stillTimeSeconds,
    image,
    ...((runProgram === undefined) ? {} : { runProgram, }),
  },);
  /**
   SVG text of each picture, indexed by its role.
   */
  const rendered = {
    animatedLight: await readTemporaryPicture({
      castDirectory: cast.castDirectory,
      relativePath: temporaryPaths.animatedLight,
    },),
    animatedDark: await readTemporaryPicture({
      castDirectory: cast.castDirectory,
      relativePath: temporaryPaths.animatedDark,
    },),
    stillLight: await readTemporaryPicture({
      castDirectory: cast.castDirectory,
      relativePath: temporaryPaths.stillLight,
    },),
    stillDark: await readTemporaryPicture({
      castDirectory: cast.castDirectory,
      relativePath: temporaryPaths.stillDark,
    },),
  };
  /**
   Dimensions of the animated light picture, the reference for the rest.
   */
  const dimensions = svgDimensions(rendered.animatedLight,);
  for (const svg of Object.values(rendered,)) {
    /**
     Dimensions of this picture.
     */
    const current = svgDimensions(svg,);
    if ((current.width !== dimensions.width) || (current.height !== dimensions.height)) {
      throw new ReadmeImagesError({
        detail: `the generated pictures disagree on size: ${String(dimensions.width,)}x${String(dimensions.height,)} and ${String(current.width,)}x${String(current.height,)}`,
      },);
    }
  }
  await movePicture({
    castDirectory: cast.castDirectory,
    relativePath: temporaryPaths.animatedLight,
    fileName: files.animatedLight,
  },);
  await movePicture({
    castDirectory: cast.castDirectory,
    relativePath: temporaryPaths.animatedDark,
    fileName: files.animatedDark,
  },);
  await movePicture({
    castDirectory: cast.castDirectory,
    relativePath: temporaryPaths.stillLight,
    fileName: files.stillLight,
  },);
  await movePicture({
    castDirectory: cast.castDirectory,
    relativePath: temporaryPaths.stillDark,
    fileName: files.stillDark,
  },);
  return {
    castPath: cast.castPath,
    files,
    width: dimensions.width,
    height: dimensions.height,
    snippet: renderReadmePictureSnippet({
      castPath: cast.castPath,
      stem: cast.stem,
      altText,
      width: dimensions.width,
      height: dimensions.height,
    },),
  };
}
