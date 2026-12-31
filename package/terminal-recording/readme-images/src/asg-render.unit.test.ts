/**
 Real asg 2.1.0 rendering checks: deterministic bytes, hostile terminal text,
 reversed text backgrounds in both themes, palette colors and wide
 characters. The package's `test.unit` target builds the container image
 before this suite runs.
 
 @module
 */

import {
  copyFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
  realHomePath,
  realRuntimeDirectory,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildReadmeImages,
} from './build-images.ts';
import {
  svgDimensions,
} from './snippet.ts';
import {
  THEMES,
} from './themes.ts';

// The container image of this suite stands in this account's Podman store,
// so Podman gets the folders of the real home and the real runtime folder.
process.env.HOME = dirname(realHomePath('.local',),);
process.env.XDG_CONFIG_HOME = realHomePath('.config',);
process.env.XDG_DATA_HOME = realHomePath('.local/share',);
process.env.XDG_RUNTIME_DIR = realRuntimeDirectory();

/**
 Repository-relative folder used in scratch fixture repositories.
 */
const PACKAGE_ROOT = 'package/example/cli';

/**
 Accepted recording folder inside a scratch fixture repository.
 */
const README_FOLDER = `${PACKAGE_ROOT}/asset/readme`;

/**
 Folder holding the committed small cast fixtures.
 */
const CAST_FIXTURE_FOLDER = join(
  import.meta.dirname,
  'fixtures',
  'casts',
);

/**
 Real asciinema 3.2.1 recording fixture owned by the player page package.
 */
const REAL_RECORDING_FIXTURE = join(
  import.meta.dirname,
  '..',
  '..',
  'player-page',
  'src',
  'fixtures',
  'real-recording-by-asciinema-3.2.1.cast',
);

/**
 Creates one scratch repository with a `pants.toml` and an accepted cast
 folder.
 
 @param parent - scratch directory
 
 @returns fixture repository root and accepted cast folder
 */
async function createFixtureRepository(parent: string,): Promise<{
  readonly root: string;
  readonly readmeFolder: string;
}> {
  /**
   Fixture repository root.
   */
  const root = join(parent, 'repo',);
  /**
   Accepted recording folder.
   */
  const readmeFolder = join(
    root,
    README_FOLDER,
  );
  await mkdir(readmeFolder, { recursive: true, },);
  await writeFile(
    join(root, 'pants.toml',),
    '',
  );
  return {
    root,
    readmeFolder,
  };
}

/**
 Copies one cast fixture into a scratch repository under a chosen name.
 
 @param source - source cast file path
 
 @param readmeFolder - destination accepted cast folder
 
 @param name - destination cast file name
 
 @returns repository-relative path of the copied cast
 */
async function placeCast({
  source,
  readmeFolder,
  name,
}: {
  readonly source: string;
  readonly readmeFolder: string;
  readonly name: string;
},): Promise<string> {
  await copyFile(
    source,
    join(readmeFolder, name,),
  );
  return `${README_FOLDER}/${name}`;
}

/**
 Reads all four generated picture files in role order.
 
 @param repositoryRoot - fixture repository root
 
 @param files - generated file names
 
 @returns file contents keyed by role
 */
async function readPictures({
  repositoryRoot,
  files,
}: {
  readonly repositoryRoot: string;
  readonly files: {
    readonly animatedLight: string;
    readonly animatedDark: string;
    readonly stillLight: string;
    readonly stillDark: string;
  };
},): Promise<{
  readonly animatedLight: string;
  readonly animatedDark: string;
  readonly stillLight: string;
  readonly stillDark: string;
}> {
  const folder = join(
    repositoryRoot,
    README_FOLDER,
  );
  return {
    animatedLight: await readFile(
      join(folder, files.animatedLight,),
      'utf8',
    ),
    animatedDark: await readFile(
      join(folder, files.animatedDark,),
      'utf8',
    ),
    stillLight: await readFile(
      join(folder, files.stillLight,),
      'utf8',
    ),
    stillDark: await readFile(
      join(folder, files.stillDark,),
      'utf8',
    ),
  };
}

/**
 Collects every opening `rect` tag in one SVG text.
 
 @param svg - SVG text
 
 @returns each `<rect .../>` tag text
 */
function rectTagsOf(svg: string,): readonly string[] {
  /**
   Collected tags in document order.
   */
  const tags: string[] = [];
  /**
   Search position reached in the SVG text.
   */
  let position = 0;
  while (position < svg.length) {
    /**
     Next opening rect tag.
     */
    const start = svg.indexOf('<rect', position,);
    if (start === (-1)) {
      break;
    }
    /**
     End of this rect tag.
     */
    const end = svg.indexOf('/>', start,);
    if (end === (-1)) {
      break;
    }
    tags.push(svg.slice(
      start,
      end + 2,
    ),);
    position = end + 2;
  }
  return tags;
}

await describe({
  name: '',
  children: [
    it({
      name: 'renders the real 3.2.1 recording to the same four picture bytes twice',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-real-', },);
        const { root, readmeFolder, } = await createFixtureRepository(scratch.path,);
        const castPath = await placeCast({
          source: REAL_RECORDING_FIXTURE,
          readmeFolder,
          name: 'real.cast',
        },);
        const first = await buildReadmeImages({
          inputPath: castPath,
          description: 'Running the real recorded command',
          stillTime: '2.5',
          repositoryRoot: root,
          cwd: root,
        },);
        const firstPictures = await readPictures({
          repositoryRoot: root,
          files: first.files,
        },);
        for (const svg of Object.values(firstPictures,)) {
          const dimensions = svgDimensions(svg,);
          expect(dimensions.width,).toBe(first.width,);
          expect(dimensions.height,).toBe(first.height,);
        }
        expect(first.snippet,).toContain(`width="${String(first.width,)}" height="${String(first.height,)}"`,);
        expect(first.snippet,).toContain(`?recording=${castPath}`,);
        const second = await buildReadmeImages({
          inputPath: castPath,
          description: 'Running the real recorded command',
          stillTime: '2.5',
          repositoryRoot: root,
          cwd: root,
        },);
        const secondPictures = await readPictures({
          repositoryRoot: root,
          files: second.files,
        },);
        expect(secondPictures,).toStrictEqual(firstPictures,);
        expect(second.snippet,).toBe(first.snippet,);
      },
      timeout: 120_000,
    },),
    it({
      name: 'escapes hostile terminal text and hostile description while keeping the link and sources',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-hostile-', },);
        const { root, readmeFolder, } = await createFixtureRepository(scratch.path,);
        const castPath = await placeCast({
          source: join(CAST_FIXTURE_FOLDER, 'hostile.cast',),
          readmeFolder,
          name: 'hostile.cast',
        },);
        const built = await buildReadmeImages({
          inputPath: castPath,
          description: 'run "hostile" </picture> <script>alert(1)</script>',
          stillTime: '0.75',
          repositoryRoot: root,
          cwd: root,
        },);
        const pictures = await readPictures({
          repositoryRoot: root,
          files: built.files,
        },);
        for (const svg of Object.values(pictures,)) {
          expect(svg,).not.toContain('<script',);
          expect(svg,).toContain('&lt;script&gt;alert(1)&lt;/script&gt;',);
          expect(svg,).toContain('&amp;',);
          expect(svg,).toContain(']]&gt;',);
        }
        expect(built.snippet,).toContain('&lt;/picture&gt;',);
        expect(built.snippet,).not.toContain('<script>alert(1)</script>',);
        expect(built.snippet,).toContain(`href="https://aquaticats.github.io/Monochromatic/?recording=${castPath}"`,);
        expect(built.snippet,).toContain('srcset="asset/readme/hostile-still-dark.svg"',);
      },
      timeout: 120_000,
    },),
    it({
      name: 'keeps the reversed text background in both themes',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-reversed-', },);
        const { root, readmeFolder, } = await createFixtureRepository(scratch.path,);
        const castPath = await placeCast({
          source: join(CAST_FIXTURE_FOLDER, 'reversed.cast',),
          readmeFolder,
          name: 'reversed.cast',
        },);
        const built = await buildReadmeImages({
          inputPath: castPath,
          description: 'A reversed line',
          stillTime: '0.75',
          repositoryRoot: root,
          cwd: root,
        },);
        const pictures = await readPictures({
          repositoryRoot: root,
          files: built.files,
        },);
        for (const [themeName, svg,] of [
          ['light', pictures.stillLight,],
          ['dark', pictures.stillDark,],
        ] as const) {
          const theme = THEMES[themeName];
          const rects = rectTagsOf(svg,);
          expect(
            rects.some((tag) => tag.includes(`fill="${theme.foreground}"`,)),
          ).toBe(true,);
          expect(svg,).toContain(`fill:${theme.background}`,);
          expect(svg,).toContain(`fill="${theme.background}"`,);
        }
      },
      timeout: 120_000,
    },),
    it({
      name: 'renders palette colors and wide characters',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-colors-', },);
        const { root, readmeFolder, } = await createFixtureRepository(scratch.path,);
        const colorsPath = await placeCast({
          source: join(CAST_FIXTURE_FOLDER, 'colors.cast',),
          readmeFolder,
          name: 'colors.cast',
        },);
        const colors = await buildReadmeImages({
          inputPath: colorsPath,
          description: 'Colored lines',
          stillTime: '1.5',
          repositoryRoot: root,
          cwd: root,
        },);
        const colorPictures = await readPictures({
          repositoryRoot: root,
          files: colors.files,
        },);
        for (const paletteIndex of [1, 2, 3, 4,]) {
          expect(colorPictures.stillLight,).toContain(`fill:${THEMES.light.palette[paletteIndex]}`,);
        }
        const widePath = await placeCast({
          source: join(CAST_FIXTURE_FOLDER, 'wide.cast',),
          readmeFolder,
          name: 'wide.cast',
        },);
        const wide = await buildReadmeImages({
          inputPath: widePath,
          description: 'Wide characters',
          stillTime: '0.75',
          repositoryRoot: root,
          cwd: root,
        },);
        const widePictures = await readPictures({
          repositoryRoot: root,
          files: wide.files,
        },);
        expect(widePictures.stillDark,).toContain('你',);
        expect(widePictures.stillDark,).toContain('好',);
        expect(widePictures.stillDark,).toContain('😀',);
      },
      timeout: 120_000,
    },),
  ],
},);
