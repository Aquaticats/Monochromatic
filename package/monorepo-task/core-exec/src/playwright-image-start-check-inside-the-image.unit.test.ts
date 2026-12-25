/**
 Exercises the program that runs inside the Playwright image (`playwright-image-start-check-inside-the-image.ts`) through a
 subprocess, with a stand-in `playwright-core` folder and stand-in `bun` and `npx` programs, so no browser and no
 container is started. The stand-in library is hand-written: its page "runs the script" by returning the served title,
 which is what the served script writes. That real browsers do so inside the image is shown by the step itself, not here.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region Fixtures: the stand-in library and programs

/**
 The program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'playwright-image-start-check-inside-the-image.ts',
);

/**
 A made-up bun version, so that a passing run can only have compared with its argument.
 */
const BUN_VERSION = '9.8.7';

/**
 What the served page's script writes, which the program expects each browser to read.
 */
const PAGE_TITLE = 'read from the Playwright image';

/**
 The first lines of what `browserType.launch` of `playwright-core` 1.66.1 threw, run by this program on 2026-12-24 in an
 image with `/ms-playwright/firefox-1589` removed. The rest of the box it draws is cut.
 */
const MISSING_FIREFOX = "browserType.launch: Executable doesn't exist at /ms-playwright/firefox-1589/firefox/firefox\n"
  + '║ Looks like Playwright was just installed or updated.       ║';

/**
 Source of the stand-in library's `index.mjs`. `FAKE_BROWSERS` holds, by browser name, a `launchError` to throw or a
 `text` for the page to read; every launch, page and close is recorded.
 */
const FAKE_LIBRARY_SOURCE = `
import { appendFileSync, } from 'node:fs';
const behaviour = JSON.parse(process.env.FAKE_BROWSERS ?? '{}');
const record = (entry) => appendFileSync(process.env.FAKE_RECORD_DIRECTORY + '/browsers.jsonl', JSON.stringify(entry) + '\\n');
const browserType = (name) => ({
  launch: async () => {
    const how = behaviour[name] ?? {};
    if (how.launchError !== undefined) throw new Error(how.launchError);
    let served = '';
    let device = '';
    return {
      version: () => '1.0-fake',
      newContext: async (descriptor) => {
        device = descriptor.standInFor;
        return {
          newPage: async () => ({
            goto: async (address) => { served = await (await fetch(address)).text(); },
            locator: (selector) => ({
              textContent: async () => {
                record({ name, device, selector, filledBy: served.includes("getElementById('" + selector.slice(1) + "')") });
                return how.text ?? served.slice(served.indexOf('<title>') + '<title>'.length, served.indexOf('</title>'));
              },
            }),
          }),
        };
      },
      close: async () => record({ name, closed: true }),
    };
  },
});
export const chromium = browserType('chromium');
export const firefox = browserType('firefox');
export const webkit = browserType('webkit');
export const devices = Object.fromEntries(['Desktop Chrome', 'Desktop Firefox', 'Desktop Safari']
  .map((standInFor) => [standInFor, { standInFor }]));
`;

/**
 What one test sets up.
 */
type Image = {
  /**
   Runner the program runs in.
   */
  readonly fixture: StepFixture;
  /**
   Folder of the stand-in library.
   */
  readonly library: string;
};

/**
 Puts the stand-in library and programs where the program looks for them.

 @param fixture - Runner to prepare

 @param bun - What the stand-in `bun` prints

 @param withoutBun - Whether there is no `bun` at all

 @param npxStatus - Status the stand-in `npx` ends with

 @param librarySource - Source of the library's `index.mjs`

 @returns The runner and the library's folder

 @example
 ```ts
 const image = await imageOf({ fixture, },);
 ```
 */
async function imageOf(
  {
    fixture,
    bun = BUN_VERSION,
    withoutBun = false,
    npxStatus = 0,
    librarySource = FAKE_LIBRARY_SOURCE,
  }: {
    readonly fixture: StepFixture;
    readonly bun?: string;
    readonly withoutBun?: boolean;
    readonly npxStatus?: number;
    readonly librarySource?: string;
  },
): Promise<Image> {
  /**
   Where the stand-in library is.
   */
  const library = join(
    fixture.root,
    'playwright-core',
  );
  await mkdir(
    library,
    { recursive: true, },
  );
  await writeFile(
    join(
      library,
      'index.mjs',
    ),
    librarySource,
  );
  if (!withoutBun)
    await fixture.writeProgram({
      name: 'bun',
      source: `console.log(${JSON.stringify(bun,)});\n`,
    },);
  await fixture.writeProgram({
    name: 'npx',
    source: `console.log('1.2.3-fake');\nprocess.exit(${String(npxStatus,)});\n`,
  },);
  return {
    fixture,
    library,
  };
}

/**
 Runs the program with the folder of the stand-in library and the pinned version, as the step starts it.

 @param image - What {@link imageOf} set up

 @param browsers - How each stand-in browser behaves

 @param env - More environment variables

 @returns What the program left behind

 @example
 ```ts
 const run = await check({ image, },);
 ```
 */
async function check(
  {
    image,
    browsers = {},
    env = {},
  }: {
    readonly image: Image;
    readonly browsers?: Readonly<Record<string, { readonly launchError?: string; readonly text?: string; }>>;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await image.fixture.run({
    command: [
      process.execPath,
      PROGRAM,
      image.library,
      BUN_VERSION,
    ],
    env: {
      FAKE_BROWSERS: JSON.stringify(browsers,),
      ...env,
    },
  },);
}

/**
 What the stand-in browsers recorded, one entry per page read and per close.

 @param fixture - Runner whose records to read

 @returns The parsed entries

 @example
 ```ts
 const entries = await browserRecords(fixture,);
 ```
 */
async function browserRecords(fixture: StepFixture,): Promise<readonly { readonly name: string; }[]> {
  return (await readFile(
    join(
      fixture.records,
      'browsers.jsonl',
    ),
    'utf8',
  )).trim()
    .split('\n',)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as { readonly name: string; };
    },);
}

/**
 The line of a browser that opened the page and read it.

 @param name - Browser

 @returns The line without its line break

 @example
 ```ts
 const line = passed('webkit',);
 ```
 */
function passed(name: string,): string {
  return `${name} 1.0-fake opened a page and read it`;
}

//endregion Fixtures: the stand-in library and programs

await describe({
  name: 'the check inside the Playwright image',
  children: [
    it({
      name: 'runs bun and npx, and reads the served page in all three browsers as the projects set them up',
      fn: async function allPass() {
        await using fixture = await createStepFixture();
        const run = await check({ image: await imageOf({ fixture, },), },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe(
          [
            `bun ${BUN_VERSION}`,
            'npx 1.2.3-fake',
            passed('chromium',),
            passed('firefox',),
            passed('webkit',),
            '',
          ].join('\n',),
        );
        /**
         Every record, in a fixed order.
         */
        const records = (await browserRecords(fixture,)).toSorted(function byName(first, second,) {
          return first.name.localeCompare(second.name,);
        },);
        expect(records,).toEqual(
          [
            { name: 'chromium', device: 'Desktop Chrome', },
            { name: 'firefox', device: 'Desktop Firefox', },
            { name: 'webkit', device: 'Desktop Safari', },
          ].flatMap(function readThenClosed({ name, device, },) {
            return [
              {
                name,
                device,
                selector: '#filled-by-script',
                filledBy: true,
              },
              {
                name,
                closed: true,
              },
            ];
          },),
        );
      },
    },),
    it({
      name: 'names the browser that does not start, keeps the message in one annotation and checks the others',
      fn: async function firefoxMissing() {
        await using fixture = await createStepFixture();
        const run = await check({
          image: await imageOf({ fixture, },),
          browsers: { firefox: { launchError: MISSING_FIREFOX, }, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(
          `::error title=The image fails the firefox check::Error: ${MISSING_FIREFOX.replaceAll('\n', '%0A',)}\n`,
        );
        expect(run.stdout,).toContain(passed('chromium',),);
        expect(run.stdout,).toContain(passed('webkit',),);
        expect(run.stdout,).not.toContain(passed('firefox',),);
      },
    },),
    it({
      name: 'encodes percent signs and both line break characters of a message',
      fn: async function hostileMessage() {
        await using fixture = await createStepFixture();
        const run = await check({
          image: await imageOf({ fixture, },),
          browsers: { chromium: { launchError: '100% broken\r\n::error::not a command of its own', }, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(
          '::error title=The image fails the chromium check::Error: 100%25 broken%0D%0A::error::not a command of its own\n',
        );
      },
    },),
    it({
      name: 'fails a browser that reads something else than the page script writes, and closes it',
      fn: async function wrongText() {
        await using fixture = await createStepFixture();
        const run = await check({
          image: await imageOf({ fixture, },),
          browsers: { webkit: { text: '', }, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(
          `::error title=The image fails the webkit check::Error: read "" where the page's script writes "${PAGE_TITLE}"`,
        );
        expect(await browserRecords(fixture,),).toContainEqual({
          name: 'webkit',
          closed: true,
        },);
      },
    },),
    it({
      name: 'fails when bun answers with another version than the pinned one',
      fn: async function otherBun() {
        await using fixture = await createStepFixture();
        const run = await check({ image: await imageOf({ fixture, bun: '1.0.0', },), },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(
          `::error title=The image fails the bun check::Error: bun --version answers 1.0.0 where playwright.Dockerfile pins ${BUN_VERSION}\n`,
        );
        expect(run.stdout,).toContain(passed('webkit',),);
      },
    },),
    it({
      name: 'fails when the image has no bun',
      fn: async function noBun() {
        await using fixture = await createStepFixture();
        const image = await imageOf({ fixture, withoutBun: true, },);
        // Only the folder of the stand-ins, so that a bun of this machine cannot answer.
        const run = await check({ image, env: { PATH: join(fixture.root, 'programs',), }, },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('::error title=The image fails the bun check::Error: bun could not be started (ENOENT)',);
      },
    },),
    it({
      name: 'fails when npx does not run',
      fn: async function brokenNpx() {
        await using fixture = await createStepFixture();
        const run = await check({ image: await imageOf({ fixture, npxStatus: 1, },), },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('::error title=The image fails the npx check::Error: npx --version ended with status 1',);
      },
    },),
    ...[
      {
        name: 'exports no browsers',
        source: 'export const devices = {};\n',
        message: 'the playwright-core module has no chromium.launch function',
      },
      {
        name: 'exports no devices',
        source: 'const type = { launch: async () => {} };\nexport { type as chromium, type as firefox, type as webkit };\n',
        message: 'the playwright-core module has no device descriptors',
      },
    ].map(function unusableCase(
      { name, source, message, }: { readonly name: string; readonly source: string; readonly message: string; },
    ) {
      return it({
        name: `fails when the library ${name}`,
        fn: async function unusableLibrary() {
          await using fixture = await createStepFixture();
          const run = await check({ image: await imageOf({ fixture, librarySource: source, },), },);
          expect(run.status,).toBe(1,);
          expect(run.stderr,).toContain(message,);
        },
      },);
    },),
    it({
      name: 'fails when it is not told the library and the version',
      fn: async function noArguments() {
        await using fixture = await createStepFixture();
        const run = await fixture.run({
          command: [
            process.execPath,
            PROGRAM,
          ],
          env: {},
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('give the folder of the playwright-core library, then the bun version',);
      },
    },),
  ],
},);
