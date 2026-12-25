/**
 Exercises `detect-kotlin-linter-version-bump.ts`, the detect step of `.github/workflows/kotlin-linter-publish.yml`, as
 the workflow runs it, on a made-up repository with the real `git`.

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
import {
  dirname,
  join,
} from 'node:path';

import {
  KOTLIN_LINTER_VERSION_FILE,
  ZERO_COMMIT,
} from '../dist/final/node/testing-publish-and-cache-steps.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import type {
  StepFixture,
  StepRun,
} from './github-actions-step-fixture-types.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

/**
 Writes the version file and commits it.

 @returns The commit id

 @example
 ```ts
 const first = await commit({ fixture, text: 'version=0.1.0\n', },);
 ```
 */
async function commit(
  {
    fixture,
    text,
  }: {
    readonly fixture: StepFixture;
    readonly text: string;
  },
): Promise<string> {
  const file = join(
    fixture.checkout,
    KOTLIN_LINTER_VERSION_FILE,
  );
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  await writeFile(
    file,
    text,
  );
  for (const words of [
    ['init', '--quiet',],
    ['add', '--', KOTLIN_LINTER_VERSION_FILE,],
    ['-c', 'user.name=Made Up', '-c', 'user.email=made-up@example.invalid', 'commit', '--quiet', '--allow-empty', '--message', 'version',],
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each command needs the one before it.
    await fixture.run({
      command: ['git', ...words,],
      env: {},
    },);
  }
  return (await fixture.run({
    command: ['git', 'rev-parse', 'HEAD',],
    env: {},
  },)).stdout
    .trim();
}

/**
 Runs the step on a repository whose commits held the given version files, the last being the checkout's.

 @param texts - The version file of each commit

 @param eventName - The workflow's event

 @param before - The index of the commit a push started from, or a commit id

 @returns What the step left

 @example
 ```ts
 const run = await detect({ texts: ['version=0.1.0\n',], eventName: 'workflow_dispatch', },);
 ```
 */
async function detect(
  {
    texts,
    eventName,
    before,
  }: {
    readonly texts: readonly string[];
    readonly eventName: string;
    readonly before?: number | string;
  },
): Promise<StepRun> {
  await using fixture = await createStepFixture();
  const commits: string[] = [];
  for (const text of texts) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- commits are made one after another.
    commits.push(await commit({
      fixture,
      text,
    },),);
  }
  return await runStepProgram({
    fixture,
    program: 'detect-kotlin-linter-version-bump.ts',
    env: {
      EVENT_NAME: eventName,
      BEFORE_SHA: (typeof before) === 'number' ? commits[before] ?? '' : before ?? '',
    },
  },);
}

/**
 What the step appends to `GITHUB_OUTPUT`.
 */
function outputs(
  {
    shouldPublish,
    version,
  }: {
    readonly shouldPublish: boolean;
    readonly version: string;
  },
): string {
  return `should_publish=${String(shouldPublish,)}\nversion=${version}\n`;
}

const OLD = 'group=cat.aquati.monochromatic\nversion=0.1.0\n';
const NEW = 'group=cat.aquati.monochromatic\nversion=0.2.0\n';

/**
 A commit id no repository here holds.
 */
const UNKNOWN_COMMIT = '1'.repeat(ZERO_COMMIT.length,);

await describe({
  name: 'detect-kotlin-linter-version-bump.ts',
  children: [
    it({
      name: 'publishes a push that changed the version',
      fn: async () => {
        const run = await detect({ texts: [OLD, NEW,], eventName: 'push', before: 0, },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toBe(outputs({ shouldPublish: true, version: '0.2.0', },),);
        expect(run.stdout,).toContain('previous=0.1.0',);
      },
    },),
    it({
      name: 'publishes nothing on a push that left the version alone',
      fn: async () => {
        const run = await detect({ texts: [OLD, `${OLD}detektVersion=2\n`,], eventName: 'push', before: 0, },);
        expect(run.githubOutput,).toBe(outputs({ shouldPublish: false, version: '0.1.0', },),);
      },
    },),
    it({
      name: 'publishes a dispatch without comparing',
      fn: async () => {
        const run = await detect({ texts: [OLD,], eventName: 'workflow_dispatch', },);
        expect(run.githubOutput,).toBe(outputs({ shouldPublish: true, version: '0.1.0', },),);
        expect(run.stdout,).toContain('previous=<unavailable>',);
      },
    },),
    ...([
      ['creates the branch', ZERO_COMMIT, '',],
      ['names no earlier commit', '', '',],
      ['names a commit the checkout does not hold', UNKNOWN_COMMIT, '::warning::Could not read the previous version',],
    ] as const).map(function publishesNothing([reason, before, warning,],) {
      return it({
        name: `publishes nothing on a push that ${reason}`,
        fn: async () => {
          const run = await detect({ texts: [NEW,], eventName: 'push', before, },);
          expect(run.status,).toBe(0,);
          expect(run.githubOutput,).toBe(outputs({ shouldPublish: false, version: '0.2.0', },),);
          expect(run.stderr,).toContain(warning,);
        },
      },);
    },),
    it({
      name: 'publishes nothing when the earlier file had no version',
      fn: async () => {
        const run = await detect({ texts: ['group=a\n', NEW,], eventName: 'push', before: 0, },);
        expect(run.githubOutput,).toBe(outputs({ shouldPublish: false, version: '0.2.0', },),);
        expect(run.stderr,).toContain('No version entry found',);
      },
    },),
    ...([
      ['no version line', 'group=a\n', 'No version entry found',],
      ['an empty version', 'version=  \n', 'Empty version entry found',],
    ] as const).map(function refuses([reason, text, words,],) {
      return it({
        name: `fails on ${reason} and writes no output`,
        fn: async () => {
          const run = await detect({ texts: [text,], eventName: 'workflow_dispatch', },);
          expect(run.status,).toBe(1,);
          expect(run.stderr,).toContain(words,);
          expect(run.githubOutput,).toBe('',);
        },
      },);
    },),
  ],
},);
