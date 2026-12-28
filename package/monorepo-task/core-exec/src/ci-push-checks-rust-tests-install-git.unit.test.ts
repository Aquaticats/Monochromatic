/**
 Exercises the install of the current Git of the Rust tests prepare-runner step in a process of its own.

 `git`, `gpg`, `lsb_release` and `sudo` are stand-ins and the fixture's `curl` serves the key. The stand-in `git`
 answers with one release until the stand-in `sudo` was asked to install it, and with another afterwards.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  prepareFixture,
  programsOf,
  standInCalls,
  sudoCallsOf,
  WRONG_FINGERPRINT,
} from './ci-push-checks-rust-tests-install-firefox-fixture.ts';
import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import type { StepRun, } from './github-actions-step-fixture.ts';
import {
  CRATE_TEST_RUNNER_NEEDS,
  crateLegNeedsOf,
  GIT_APT_REPOSITORY_URL,
  GIT_NEED_MARK,
  GIT_SIGNING_KEY_FINGERPRINT,
  GIT_SIGNING_KEY_URL,
  isOlderGit,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 The oldest release these cases ask for.
 */
const WANTED = '2.56.0';

/**
 A release older than that.
 */
const OLDER = 'git version 2.55.0';

/**
 A release new enough.
 */
const NEWER = 'git version 2.56.1';

/**
 A file that stands for the page of the hooks.
 */
const A_PAGE: string = import.meta.filename;

/**
 A path nothing stands at.
 */
const NO_PAGE: string = join(
  import.meta.dirname,
  'no-page-of-the-hooks-stands-here',
);

/**
 The name of the record that the stand-in `sudo` was asked to install Git.
 */
const INSTALLED = 'git-was-installed';

/**
 Stand-in `git`: answers its release.
 */
const FAKE_GIT_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const installed = fs.existsSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${INSTALLED}'));
process.stdout.write((installed ? process.env.FAKE_GIT_AFTER : process.env.FAKE_GIT_BEFORE) + '\\n');
`;

/**
 Stand-in `sudo`: records its arguments, and that Git was installed when they say so.
 */
const FAKE_SUDO_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
const folder = process.env.${FAKE_RECORD_DIRECTORY_VARIABLE};
fs.appendFileSync(path.join(folder, 'firefox-calls.jsonl'), JSON.stringify({ program: 'sudo', args }) + '\\n');
if (args.includes('git-doc')) fs.writeFileSync(path.join(folder, '${INSTALLED}'), '');
`;

/**
 The program that runs the install as the prepare-runner step does, with a page of the case's choice.
 */
const DRIVER = `
import { runStep } from ${JSON.stringify(pathToFileURL(join(
  import.meta.dirname,
  'github-actions-step-support.ts',
),).href,)};
import { installGitIfNeeded } from ${JSON.stringify(pathToFileURL(join(
  import.meta.dirname,
  'ci-push-checks-rust-tests-install-git.ts',
),).href,)};
await runStep(async function install() {
  await installGitIfNeeded({ wanted: process.env.WANTED, hooksPages: [process.env.PAGE] });
});
`;

/**
 Runs the install once.

 @param before - what Git answers before the install

 @param after - what it answers after it

 @param page - where the page of the hooks is looked for

 @param fingerprint - the fingerprint gpg reads from the downloaded key

 @returns what the step left, what `sudo` was asked, and the text of the archive's source file

 @example
 ```ts
 await installed({ before: 'git version 2.55.0' });
 ```
 */
async function installed({
  before,
  after = NEWER,
  page = NO_PAGE,
  fingerprint = GIT_SIGNING_KEY_FINGERPRINT,
}: {
  readonly before: string;
  readonly after?: string;
  readonly page?: string;
  readonly fingerprint?: string;
},): Promise<{
  readonly run: StepRun;
  readonly sudo: readonly (readonly string[])[];
  readonly source: string;
}> {
  await using fixture = await prepareFixture();
  await Promise.all([
    fixture.writeProgram({
      name: 'git',
      source: FAKE_GIT_SOURCE,
    },),
    fixture.writeProgram({
      name: 'lsb_release',
      source: String.raw`process.stdout.write('resolute\n');`,
    },),
    fixture.writeProgram({
      name: 'sudo',
      source: FAKE_SUDO_SOURCE,
    },),
  ],);
  await fixture.answerCurl([{
    urlIncludes: GIT_SIGNING_KEY_URL,
    status: 200,
    body: 'fake signing key',
  },],);
  /**
   What the step left.
   */
  const run = await fixture.run({
    command: [
      process.execPath,
      '--input-type=module-typescript',
      '--eval',
      DRIVER,
    ],
    env: {
      FAKE_GIT_BEFORE: before,
      FAKE_GIT_AFTER: after,
      FAKE_GPG_FINGERPRINT: fingerprint,
      PAGE: page,
      PATH: programsOf({ fixture, },),
      WANTED,
    },
  },);
  /**
   What `sudo` was asked, in order.
   */
  const sudo = sudoCallsOf(await standInCalls(fixture,),);
  /**
   The file the archive's source was installed from.
   */
  const sourceFile = sudo.find(function installsSource(args: readonly string[],): boolean {
    return (args.at(-1,) ?? '').endsWith('git-core-ppa.sources',);
  },)
    ?.at(-2,);
  return {
    run,
    sudo,
    source: sourceFile === undefined ? '' : await readFile(
      sourceFile,
      'utf8',
    ),
  };
}

await describe({
  name: 'the install of the current Git of the Rust tests prepare-runner',
  children: [
    it({
      name: 'installs Git and its documentation from the archive when the runner\'s Git is older',
      fn: async () => {
        const {
          run,
          sudo,
          source,
        } = await installed({
          before: OLDER,
          page: A_PAGE,
        },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`Installed ${NEWER}`,);
        expect(source,).toContain(`URIs: ${GIT_APT_REPOSITORY_URL}\nSuites: resolute\n`,);
        expect(sudo.at(-1,)
          ?.slice(-2,),).toStrictEqual([
            'git',
            'git-doc',
          ],);
        /**
         The one update of the package lists.
         */
        const updates = sudo.filter(function updatesLists(args: readonly string[],): boolean {
          return args.at(-1,) === 'update';
        },);
        expect(updates.length,).toBe(1,);
        // No other vendor's list is asked, because one that does not answer would end the step.
        expect(updates[0],).toContain('Dir::Etc::sourceparts=-',);
      },
    },),
    it({
      name: 'installs it too when Git is new enough and no page of its hooks is on the machine',
      fn: async () => {
        const {
          run,
          sudo,
        } = await installed({ before: NEWER, },);
        expect(run.status,).toBe(0,);
        expect(sudo.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'changes nothing when Git is new enough and the page is there',
      fn: async () => {
        const {
          run,
          sudo,
        } = await installed({
          before: NEWER,
          page: A_PAGE,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(NEWER,);
        expect(sudo,).toStrictEqual([],);
      },
    },),
    it({
      name: 'installs nothing when the downloaded key is another one',
      fn: async () => {
        const {
          run,
          sudo,
        } = await installed({
          before: OLDER,
          fingerprint: WRONG_FINGERPRINT,
        },);
        expect(run.status,).toBe(1,);
        expect(`${run.stdout}${run.stderr}`,).toContain(GIT_SIGNING_KEY_FINGERPRINT,);
        expect(sudo,).toStrictEqual([],);
      },
    },),
    it({
      name: 'ends red when Git is still older after the install',
      fn: async () => {
        const { run, } = await installed({
          before: OLDER,
          after: OLDER,
        },);
        expect(run.status,).toBe(1,);
        expect(`${run.stdout}${run.stderr}`,).toContain(`[${OLDER}] after the install`,);
      },
    },),
    it({
      name: 'compares releases by their numbers and not by their letters',
      fn: async () => {
        expect(isOlderGit({ release: 'git version 2.9.5', than: '2.56.0', },),).toBe(true,);
        expect(isOlderGit({ release: 'git version 2.56.0', than: '2.56.0', },),).toBe(false,);
        expect(isOlderGit({ release: 'git version 2.56', than: '2.56.0', },),).toBe(false,);
        expect(isOlderGit({ release: 'git version 3.0.0.rc1', than: '2.56.0', },),).toBe(false,);
        expect(isOlderGit({ release: '', than: '2.56.0', },),).toBe(true,);
      },
    },),
    it({
      name: 'takes the newest release the crates of a leg ask for, and none when none asks',
      fn: async () => {
        const needs = [
          {
            folder: 'package/a/one',
            needs: [`${GIT_NEED_MARK}2.9.0`,],
            reason: 'stand-in',
          },
          {
            folder: 'package/a/two',
            needs: [`${GIT_NEED_MARK}2.56.0`,],
            reason: 'stand-in',
          },
        ];
        expect(crateLegNeedsOf({
          folders: [
            'package/a/two',
            'package/a/one',
          ],
          needs,
        },).git,).toBe('2.56.0',);
        expect(crateLegNeedsOf({
          folders: ['package/a/other',],
          needs,
        },).git,).toBe('',);
      },
    },),
    it({
      name: 'asks for the oldest Git the Git wrapper runs with',
      fn: async () => {
        /**
         The line of the wrapper that names it.
         */
        const line = (await readFile(
          join(
            import.meta.dirname,
            '../../../git-policy/cli/src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/git_version.rs',
          ),
          'utf8',
        ))
          .split('\n',)
          .find(function namesMinimum(text: string,): boolean {
            return text.startsWith('pub const MINIMUM_GIT_VERSION',);
          },)
          ?? '';
        /**
         Its numbers, as Rust spells them.
         */
        const numbers = line.slice(
          line.lastIndexOf('(',) + 1,
          line.lastIndexOf(')',),
        );
        /**
         The release, as a need spells it.
         */
        const minimum = numbers.split(', ',)
          .join('.',);
        expect(CRATE_TEST_RUNNER_NEEDS.find(function isWrapper(need,): boolean {
          return need.folder === 'package/git-policy/cli';
        },)
          ?.needs,).toContain(`${GIT_NEED_MARK}${minimum}`,);
      },
    },),
  ],
},);
