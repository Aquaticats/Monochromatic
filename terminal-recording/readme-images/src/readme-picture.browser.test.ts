/**
 Browser checks for the README picture snippet: each color scheme and motion
 preference selects its matching generated SVG, the still picture stays
 still and the animated picture moves.
 
 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import {
  join,
} from 'node:path';

import {
  expect,
  test,
} from '@playwright/test';

import {
  renderReadmePictureSnippet,
  svgDimensions,
} from '../src/snippet.ts';

/**
 Repository path of the cast the fixture pictures came from.
 */
const CAST_PATH = 'package/example/cli/asset/readme/colors.cast';

/**
 Stem of the fixture pictures.
 */
const STEM = 'colors';

/**
 Path of the page that holds the printed snippet.
 */
const PAGE_PATH = '/package/example/cli/README.html';

/**
 URL prefix of the served picture files.
 */
const PICTURE_URL_PREFIX = '/package/example/cli/asset/readme/';

/**
 Description shown as the picture alternative text.
 */
const ALT_TEXT = 'Colored command output';

/**
 Picture file names served for the test page.
 */
const PICTURE_FILES = [
  'colors-animated-light.svg',
  'colors-animated-dark.svg',
  'colors-still-light.svg',
  'colors-still-dark.svg',
] as const;

/**
 Color schemes the snippet must handle.
 */
const COLOR_SCHEMES = [
  'light',
  'dark',
] as const;

/**
 Reduced-motion settings the snippet must handle.
 */
const MOTION_PREFERENCES = [
  'no-preference',
  'reduce',
] as const;

/**
 Time between the screenshots of a picture that must stand still: three of these are longer than the longest frame of
 the animated picture's loop.
 */
const STILL_SAMPLE_GAP_MILLISECONDS = 400;

/**
 How long a picture that must move has to show another frame: many of its loops, for a machine whose screenshots are
 slow.
 */
const PICTURE_CHANGE_TIMEOUT_MILLISECONDS = 20_000;

/**
 Folder holding the committed browser picture fixtures.
 */
const PICTURE_FIXTURE_FOLDER = join(
  import.meta.dirname,
  'fixtures',
  'browser-pictures',
);

/**
 Running HTTP server state shared by the tests in this file.
 */
const serverState: {
  pageUrl: string;
  server?: Server;
} = { pageUrl: '', };

/**
 Closes the server held in the test state, when one started.
 
 @param state - shared server state
 
 @returns promise that ends when the server closes
 */
async function closeServer(state: {
  readonly server?: Server;
},): Promise<void> {
  /**
   Server to close, when one started.
   */
  const {server} = state;
  if (server === undefined) {
    return;
  }
  await new Promise<void>(function close(resolve, reject) {
    server.close(function onClosed(error) {
      if (error !== undefined) {
        reject(error);
        return;
      }
      resolve();
    },);
  },);
}

/**
 Finds the picture file the snippet should select for one media setting.
 
 @param colorScheme - browser color scheme
 
 @param reducedMotion - browser reduced-motion setting
 
 @returns expected picture file name
 */
function expectedPictureFile({
  colorScheme,
  reducedMotion,
}: {
  readonly colorScheme: 'light' | 'dark';
  readonly reducedMotion: 'no-preference' | 'reduce';
},): string {
  if (reducedMotion === 'reduce') {
    return `colors-still-${colorScheme}.svg`;
  }
  return `colors-animated-${colorScheme}.svg`;
}

test.beforeAll(async () => {
  /**
   Picture text keyed by served file name.
   */
  const pictures = new Map<string, string>(
    await Promise.all(PICTURE_FILES.map(async function readPicture(name,) {
      return [
        name,
        await readFile(
          join(PICTURE_FIXTURE_FOLDER, name,),
          'utf8',
        ),
      ] as const;
    },),),
  );
  /**
   Dimensions read from one generated fixture SVG.
   */
  const dimensions = svgDimensions(pictures.get('colors-animated-light.svg',) ?? '',);
  /**
   Printed snippet the test page holds.
   */
  const snippet = renderReadmePictureSnippet({
    castPath: CAST_PATH,
    stem: STEM,
    altText: ALT_TEXT,
    width: dimensions.width,
  },);
  /**
   Complete HTML page holding only the printed snippet.
   */
  const pageHtml = `<!DOCTYPE html>
<html lang="en">
<head><meta charset="utf-8"><title>README snippet</title></head>
<body>${snippet}</body>
</html>
`;
  /**
   HTTP server serving the snippet page and its four SVG files.
   */
  const server = createServer(function handleRequest(request, response) {
    if (request.url === PAGE_PATH) {
      response.writeHead(
        200,
        { 'content-type': 'text/html; charset=utf-8', },
      );
      response.end(pageHtml,);
      return;
    }
    if (request.url?.startsWith(PICTURE_URL_PREFIX,) === true) {
      /**
       Requested picture file name.
       */
      const name = request.url.slice(PICTURE_URL_PREFIX.length,);
      /**
       Picture text when the request names one of the four fixtures.
       */
      const picture = pictures.get(name,);
      if (picture !== undefined) {
        response.writeHead(
          200,
          { 'content-type': 'image/svg+xml', },
        );
        response.end(picture,);
        return;
      }
    }
    response.writeHead(404,);
    response.end('not found',);
  },);
  await new Promise<void>(function listening(resolve) {
    server.listen(
      0,
      '127.0.0.1',
      function onListening() {
        resolve();
      },
    );
  },);
  /**
   Bound port of the started server.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string')) {
    throw new Error('the page server did not report a TCP port',);
  }
  serverState.server = server;
  serverState.pageUrl = `http://127.0.0.1:${String(address.port,)}${PAGE_PATH}`;
},);

test.afterAll(async () => {
  await closeServer(serverState,);
},);

test('keeps its shape in a column narrower than the picture, as on GitHub', async ({ page, },) => {
  await page.goto(serverState.pageUrl,);
  // GitHub gives every README picture this rule and no height of its own.
  await page.addStyleTag({ content: 'body { width: 100px; margin: 0; } img { max-width: 100%; }', },);
  /**
   Shown and own size of the picture.
   */
  const {
    shownRatio,
    ownRatio,
    shownWidth,
  } = await page.locator('picture img',)
    .evaluate(async function sizes(element,) {
      if (!(element instanceof HTMLImageElement))
        throw new Error('the snippet has no img',);
      await element.decode();
      return {
        shownRatio: element.clientWidth / element.clientHeight,
        ownRatio: element.naturalWidth / element.naturalHeight,
        shownWidth: element.clientWidth,
      };
    },);
  expect(shownWidth,).toBeLessThan(svgDimensions(await readFile(
    join(PICTURE_FIXTURE_FOLDER, 'colors-animated-light.svg',),
    'utf8',
  ),).width,);
  // The shown height is a whole number of pixels.
  expect(shownRatio,).toBeCloseTo(ownRatio, 0,);
},);

test.describe(
  'README picture snippet media selection and motion',
  () => {
    for (const colorScheme of COLOR_SCHEMES) {
      for (const reducedMotion of MOTION_PREFERENCES) {
        test.describe(
          `${colorScheme} scheme, reduced motion ${reducedMotion}`,
          () => {
            test.use({ colorScheme, reducedMotion, },);

            test('shows the matching file and the right motion', async ({ page, },) => {
              /**
               Console and page errors seen while loading the snippet.
               */
              const errors: string[] = [];
              page.on(
                'console',
                function onConsole(message) {
                  if (message.type() === 'error') {
                    errors.push(message.text(),);
                  }
                },
              );
              page.on(
                'pageerror',
                function onPageError(error) {
                  errors.push(String(error,),);
                },
              );
              await page.goto(serverState.pageUrl,);
              await page.waitForFunction(function imageLoaded() {
                const image = document.querySelector<HTMLImageElement>('picture img',);
                return (image !== null) && image.complete && (image.naturalWidth > 0);
              },);
              /**
               Image element selected by the picture sources.
               */
              const image = page.locator('picture img',);
              /**
               Current source URL of the selected image.
               */
              const currentSource = await image.evaluate(function sourceOf(element,) {
                return element instanceof HTMLImageElement ? element.currentSrc : '';
              },);
              /**
               File the browser should choose for this media setting.
               */
              const expectedFile = expectedPictureFile({
                colorScheme,
                reducedMotion,
              },);
              expect(currentSource.endsWith(`${PICTURE_URL_PREFIX}${expectedFile}`),).toBe(true,);
              expect(await page.locator('a',).first()
                .getAttribute('href',),).toBe(`https://aquaticats.github.io/Monochromatic/?recording=${CAST_PATH}`,);
              expect(await image.getAttribute('alt',),).toBe(ALT_TEXT,);
              /**
               The picture at one moment, which later screenshots are compared with.
               */
              const first = await image.screenshot({ animations: 'allow', },);
              if (reducedMotion === 'reduce') {
                /**
                 Three more, each long enough after the last that together they cross from one frame of the animated
                 picture's loop into the other, so a picture that still moved would differ in one of them.
                 */
                await page.waitForTimeout(STILL_SAMPLE_GAP_MILLISECONDS,);
                const second = await image.screenshot({ animations: 'allow', },);
                await page.waitForTimeout(STILL_SAMPLE_GAP_MILLISECONDS,);
                const third = await image.screenshot({ animations: 'allow', },);
                await page.waitForTimeout(STILL_SAMPLE_GAP_MILLISECONDS,);
                const fourth = await image.screenshot({ animations: 'allow', },);
                expect([second, third, fourth,].every((shot,) => first.equals(shot,)),).toBe(true,);
              }
              else {
                // Waited for, not read from a few screenshots: those can all fall within one frame of the loop.
                await expect.poll(
                  async () => first.equals(await image.screenshot({ animations: 'allow', },),),
                  { timeout: PICTURE_CHANGE_TIMEOUT_MILLISECONDS, },
                )
                  .toBe(false,);
              }
              expect(errors,).toStrictEqual([],);
            },);
          },
        );
      }
    }
  },
);
