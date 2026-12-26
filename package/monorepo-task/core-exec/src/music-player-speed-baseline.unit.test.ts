/**
 Exercises the step of `.github/workflows/music-player-speed.yml` that gets the last published music player,
 `music-player-speed-baseline.ts`, with a stand-in `gh` and the stand-in `curl` of the workflow step fixture.

 The releases, archives and `SHA256SUMS` are made for the test, so it proves which release the step picks from a list and
 what it says when none is suitable, not what the public repository holds today.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createStepFixture,
  type CurlRule,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region The program and its fixture

/**
 The step program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'music-player-speed-baseline.ts',
);

/**
 Product version the desktop manifest of this commit carries.
 */
const CURRENT_VERSION = '0.2.0';

/**
 The release the valid list should pick.
 */
const CHOSEN_VERSION = '0.1.23';

/**
 The chosen release's tag.
 */
const CHOSEN_TAG = `music-player-v${CHOSEN_VERSION}`;

/**
 The chosen release's Linux x64 archive name.
 */
const CHOSEN_ARCHIVE = `music-player-${CHOSEN_VERSION}-linux-x64.tar.gz`;

/**
 Repository in `owner/name` form.
 */
const REPO = 'owner/repository';

/**
 Stand-in `gh` that prints the release list the test wrote.
 */
const GH_SOURCE = `
process.stdout.write(require('node:fs').readFileSync(process.env.GH_RELEASES_FILE, 'utf8'));
`;

/**
 A release in the stand-in list.

 @param tagName - Release tag

 @param fields - Fields a test sets differently

 @returns The release record
 */
function release(
  tagName: string,
  fields: Readonly<Record<string, unknown>> = {},
): Readonly<Record<string, unknown>> {
  return {
    tagName,
    isDraft: false,
    isPrerelease: false,
    publishedAt: '2026-12-20T00:00:00Z',
    ...fields,
  };
}

/**
 Prepares the checkout, manifest, stand-in `gh` and release archive for one test.

 @param fixture - Disposable runner

 @param releases - Releases the stand-in `gh` prints

 @param archive - What the archive of the chosen release holds, when the test downloads it

 @param sumsText - Text of `SHA256SUMS`

 @returns Curl rules serving `SHA256SUMS` and the archive
 */
async function prepare(
  {
    fixture,
    releases,
    archive,
    sumsText,
  }: {
    readonly fixture: StepFixture;
    readonly releases: readonly Readonly<Record<string, unknown>>[];
    readonly archive?: string;
    readonly sumsText?: string;
  },
): Promise<readonly CurlRule[]> {
  await mkdir(
    join(
      fixture.checkout,
      'package/music-player/desktop-app',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.checkout,
      'package/music-player/desktop-app/Cargo.toml',
    ),
    `[package]\nname = "music-player"\nversion = "${CURRENT_VERSION}"\n`,
  );
  await writeFile(
    join(
      fixture.root,
      'releases.json',
    ),
    JSON.stringify(releases,),
  );
  await fixture.writeProgram({
    name: 'gh',
    source: GH_SOURCE,
  },);
  /**
   Rules the stand-in `curl` answers with.
   */
  const rules: CurlRule[] = [];
  if (sumsText !== undefined) {
    rules.push({
      urlIncludes: `/${CHOSEN_TAG}/SHA256SUMS`,
      status: 200,
      body: sumsText,
    },);
  }
  if (archive !== undefined) {
    rules.push({
      urlIncludes: `/${CHOSEN_TAG}/${CHOSEN_ARCHIVE}`,
      status: 200,
      bodyFile: archive,
    },);
  }
  await fixture.answerCurl(rules,);
  return rules;
}

/**
 Runs the step with the job's environment and the test's stand-in release list.

 @param fixture - Disposable runner

 @returns What the step left
 */
async function runBaseline(fixture: StepFixture,): Promise<StepRun> {
  return fixture.run({
    command: [process.execPath, PROGRAM,],
    env: {
      GH_TOKEN: 'fixture-token',
      GH_RELEASES_FILE: join(
        fixture.root,
        'releases.json',
      ),
      REPO,
    },
  },);
}

//endregion The program and its fixture

await describe({
  name: 'music-player-speed-baseline',
  children: [
    it({
      name: 'picks the newest published plain-version music player release other than this version, even when marked prerelease',
      fn: async () => {
        await using fixture = await createStepFixture();
        /**
         The packed archive that the stand-in release serves.
         */
        const packed = await fixture.makeArchive({
          name: CHOSEN_ARCHIVE,
          top: `music-player-${CHOSEN_VERSION}-linux-x64`,
          members: {
            'bin/music-player': `process.stdout.write("music-player ${CHOSEN_VERSION}\\n");`,
          },
        },);
        /**
         Releases the stand-in `gh` prints, in a shuffled order: an alpha, a draft, another product's release, this
         commit's version, and two published plain music player releases, one marked prerelease as pre-1.0 releases are.
         */
        const releases = [
          release(
            `music-player-v${CURRENT_VERSION}-alpha.1`,
            { publishedAt: '2026-12-26T05:00:00Z', },
          ),
          release(
            'system-monitor-v9.9.9',
            { publishedAt: '2026-12-26T04:00:00Z', },
          ),
          release(
            'music-player-v0.1.22',
            { isDraft: true, publishedAt: null, },
          ),
          release(
            'music-player-v0.1.23',
            { isPrerelease: true, publishedAt: '2026-12-26T03:00:00Z', },
          ),
          release(
            `music-player-v${CURRENT_VERSION}`,
            { publishedAt: '2026-12-26T02:00:00Z', },
          ),
          release(
            'music-player-v0.1.21',
            { isPrerelease: true, publishedAt: '2026-12-20T00:00:00Z', },
          ),
          release(
            'music-player-v0.1.20',
            { publishedAt: '2026-12-10T00:00:00Z', },
          ),
        ];
        const rules = await prepare({
          fixture,
          releases,
          archive: packed.path,
          sumsText: `${packed.sha256}  ${CHOSEN_ARCHIVE}\n`,
        },);
        expect(rules.length,).toBe(2,);
        const run = await runBaseline(fixture,);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toContain(`version=${CHOSEN_VERSION}\n`,);
        expect(run.githubOutput,).toContain(`tag=${CHOSEN_TAG}\n`,);
        expect(run.githubOutput,).toContain(
          `music-player-${CHOSEN_VERSION}-linux-x64/bin/music-player\n`,
        );
        expect(run.stdout,).toContain(`matches SHA256SUMS`,);
        expect(run.stdout,).toContain(`music-player ${CHOSEN_VERSION}`,);
      },
    },),
    it({
      name: 'names the missing release when only alphas, drafts, other products and this version exist',
      fn: async () => {
        await using fixture = await createStepFixture();
        await prepare({
          fixture,
          releases: [
            release(
              `music-player-v${CURRENT_VERSION}-alpha.1`,
              { publishedAt: '2026-12-26T05:00:00Z', },
            ),
            release(
              'system-monitor-v9.9.9',
              { publishedAt: '2026-12-26T04:00:00Z', },
            ),
            release(
              'music-player-v0.1.22',
              { isDraft: true, publishedAt: null, },
            ),
            release(
              `music-player-v${CURRENT_VERSION}`,
              { publishedAt: '2026-12-26T02:00:00Z', },
            ),
          ],
        },);
        const run = await runBaseline(fixture,);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('No published music-player release with a plain MAJOR.MINOR.PATCH',);
        expect(run.stderr,).toContain(`other than this commit's ${CURRENT_VERSION}`,);
      },
    },),
    it({
      name: 'refuses the archive when its SHA-256 differs from the release SHA256SUMS',
      fn: async () => {
        await using fixture = await createStepFixture();
        /**
         The packed archive the stand-in release serves.
         */
        const packed = await fixture.makeArchive({
          name: CHOSEN_ARCHIVE,
          top: `music-player-${CHOSEN_VERSION}-linux-x64`,
          members: {
            'bin/music-player': `process.stdout.write("music-player ${CHOSEN_VERSION}\\n");`,
          },
        },);
        await prepare({
          fixture,
          releases: [
            release(`music-player-v${CHOSEN_VERSION}`,),
          ],
          archive: packed.path,
          sumsText: `${'0'.repeat(64)}  ${CHOSEN_ARCHIVE}\n`,
        },);
        const run = await runBaseline(fixture,);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`does not match SHA256SUMS`,);
      },
    },),
  ],
},);
