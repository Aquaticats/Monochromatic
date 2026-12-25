/**
 How fast the `crate-release` command starts and records a tiny crate's version bump and release commit, against Node
 writing the same lines and doing nothing.

 The fixture is a disposable repository holding one crate manifest and stand-ins for `cargo`, `systemd-run`, `git`,
 `gh` and `curl` in its own `.cache/chromapm-bin` exposure folder, so no real program runs, nothing is published and no
 network is asked. The command runs from its TypeScript source, as the package's manifest starts it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Release command the package's manifest starts from its TypeScript source.
 */
const COMMAND_PATH = fileURLToPath(new URL('../bin/release.ts', import.meta.url,),);

/**
 Package folder of the fixture crate, relative to the fixture repository root.
 */
const CRATE_DIRECTORY = 'package/demo/cli';

/**
 Crate name the fixture manifest declares and the command releases.
 */
const CRATE_NAME = 'demo-cli';

/**
 Commit scope the command is given for the release commit subject.
 */
const COMMIT_SCOPE = 'demo/cli';

/**
 Version the fixture manifest holds before the release.
 */
const FROM_VERSION = '0.4.9';

/**
 Plain version the release moves the crate to, which goes to crates.io.
 */
const TO_VERSION = '0.4.10';

/**
 One-line summary of the release.
 */
const RELEASE_NOTE = 'fixture bump';

/**
 Lines a full release writes: the edited manifest line, two lines for each of the three steps (cargo check, publish
 dry run and commit), and the closing line.
 */
const ANSWER_LINES = 8;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each after the command stopped loading type-guard-core: 8.01 to 8.84.
 */
const MOST_TIMES_EMPTY_NODE = 13.5;

await describe({
  name: 'how fast the crate-release command starts',
  concurrency: 1,
  children: [
    it({
      name: `records a tiny crate's release commit within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-crate-release-command-', },);
        /**
         Crate folder of the fixture repository.
         */
        const crateFolder = join(
          folder.path,
          CRATE_DIRECTORY,
        );
        /**
         Manifest path the command reports editing.
         */
        const crateManifest = join(crateFolder, 'Cargo.toml',);
        await mkdir(crateFolder, { recursive: true, },);
        await Promise.all([
          writeFile(
            crateManifest,
            `[package]\nname = "${CRATE_NAME}"\nversion = "${FROM_VERSION}"\n`,
            'utf8',
          ),
          writeFile(join(crateFolder, 'Cargo.lock',), '', 'utf8',),
        ],);
        /**
         Exposure folder holding the stand-in programs the command resolves before any system program.
         */
        const programs = join(
          folder.path,
          '.cache',
          'chromapm-bin',
        );
        await writeStandInNodePrograms({
          folder: programs,
          programs: {
            cargo: '',
            curl: '',
            gh: '',
            git: '',
            'systemd-run': '',
          },
        },);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the crate-release command recording a tiny crate\'s release commit',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            '--root',
            folder.path,
            '--crate-name',
            CRATE_NAME,
            '--crate-dir',
            CRATE_DIRECTORY,
            '--scope',
            COMMIT_SCOPE,
            '--check-bin',
            CRATE_NAME,
            FROM_VERSION,
            TO_VERSION,
            RELEASE_NOTE,
          ],
          env,
          cwd: folder.path,
          answerLines: ANSWER_LINES,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain(`edited ${crateManifest}: ${FROM_VERSION} to ${TO_VERSION}`,);
            expect(run.outputText,).toContain('== cargo check',);
            expect(run.outputText,).toContain('== publish dry run',);
            expect(run.outputText,).toContain('== commit',);
            expect(run.outputText,).toContain('RELEASE COMMITTED',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
