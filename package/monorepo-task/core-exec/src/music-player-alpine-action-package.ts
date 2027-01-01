/**
 The "Package (Alpine tarball)" step of `.github/actions/music-player-alpine/action.yml`: stages the desktop files, fills
 the Alpine release into `INSTALL.txt`, writes the reproducible tar archive and publishes its path as an output.

 @module
 */

import { writeFile, } from 'node:fs/promises';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { ALPINE_INSTALL_TEXT, } from './music-player-alpine-action-install-text.ts';
import { runInOrder, } from './music-player-release-action-support.ts';
import { wordsOf, } from './shell-word-splitting.ts';
import { runTwoProgramPipelineOrEnd, } from './two-program-pipeline.ts';

//region One staging operation and the release check

/**
 Runs one staging or listing command and ends the step with its status when it fails.

 @param file - Program name on `PATH`

 @param args - Its arguments

 @throws {@link StepExitError} With the program's status

 @example
 ```ts
 await programOrEnd({ file: 'mkdir', args: ['-p', 'dist/out',], },);
 ```
 */
async function programOrEnd(
  {
    file,
    args,
  }: {
    readonly file: string;
    readonly args: readonly string[];
  },
): Promise<void> {
  await runProgramOrEnd({
    file,
    args,
    cwd: process.cwd(),
  },);
}

/**
 How many dot-separated parts a stable Alpine release number has.
 */
const ALPINE_RELEASE_PARTS = 3;

/**
 Whether text is a plain stable Alpine release number such as `3.25.0`.

 @param release - Text read from `/etc/alpine-release`

 @returns True for one or more digits, a dot, one or more digits, a dot, one or more digits

 @example
 ```ts
 const stable = isStableAlpineRelease('3.25.0',); // true
 ```
 */
function isStableAlpineRelease(release: string,): boolean {
  /**
   The three dot-separated parts the release must have.
   */
  const parts = release.split('.',);
  if (parts.length !== ALPINE_RELEASE_PARTS)
    return false;
  for (const part of parts) {
    if (part.length === 0)
      return false;
    for (const character of part) {
      if ((character < '0') || (character > '9'))
        return false;
    }
  }
  return true;
}

//endregion One staging operation and the release check

/**
 Packages the Alpine release tarball, appends `asset` to `GITHUB_OUTPUT` and lists the archive.

 @throws {@link StepExitError} With the failing command's status or 1 for a runtime without a stable release

 @example
 ```ts
 await packageAlpineTarball();
 ```
 */
export async function packageAlpineTarball(): Promise<void> {
  /**
   The desktop package folder, relative to the repository root.
   */
  const app = 'package/music-player/desktop-app';
  /**
   The product version every staged name carries.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The CPU architecture spelling of the archive name.
   */
  const arch = requiredEnvironment('ARCH',);
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The notices path relative to the repository root.
   */
  const notices = requiredEnvironment('NOTICES',);
  /**
   The archive's top folder name, without `.tar.gz`.
   */
  const stageName = `music-player-${version}-linux-musl-${arch}`;
  /**
   The staging folder, relative to the repository root.
   */
  const stage = `dist/${stageName}`;
  /**
   The staging commands in the order the shell ran them.
   */
  const stagingCommands: readonly (readonly [
    string,
    readonly string[]
  ])[] = [
    [
      'mkdir',
      [
        '-p',
        `${stage}/bin`,
        `${stage}/share/applications`,
        `${stage}/share/dbus-1/services`,
        `${stage}/share/icons/hicolor/scalable/apps`,
      ],
    ],
    [
      'cp',
      [
        `${runnerTemp}/target/release/music-player`,
        `${stage}/bin/`,
      ],
    ],
    [
      'cp',
      [
        `${app}/share/applications/monochromatic.music-player.desktop`,
        `${stage}/share/applications/`,
      ],
    ],
    [
      'cp',
      [
        `${app}/share/dbus-1/services/monochromatic.music-player.service`,
        `${stage}/share/dbus-1/services/`,
      ],
    ],
    [
      'cp',
      [
        `${app}/asset/icon.svg`,
        `${stage}/share/icons/hicolor/scalable/apps/music-player.svg`,
      ],
    ],
    [
      'cp',
      [
        'LICENSE',
        `${stage}/LICENSE`,
      ],
    ],
    [
      'cp',
      [
        notices,
        `${stage}/THIRD-PARTY-LICENSES.txt`,
      ],
    ],
  ];
  await runInOrder(stagingCommands.map(function stepOf([file, args,]: readonly [
    string,
    readonly string[]
  ],) {
    return async function stageOne(): Promise<void> {
      await programOrEnd({
        file,
        args,
      },);
    };
  },),);
  /**
   What the runtime image reports as its Alpine release.
   */
  const releaseRun = await runProgram({
    file: 'podman',
    args: [
      'run',
      '--rm',
      '--memory=1g',
      '--cpus=1',
      ...wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),),
      'music-player-alpine-runtime',
      'cat',
      '/etc/alpine-release',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (releaseRun.status !== 0)
    throw new StepExitError(releaseRun.status,);
  /**
   The release text with the trailing newlines `$(...)` removes.
   */
  const alpineRelease = withoutTrailingLineBreaks(releaseRun.stdout,);
  if (!isStableAlpineRelease(alpineRelease,)) {
    say(`::error::The runtime image's /etc/alpine-release reads '${alpineRelease}', not a stable release number such as 3.25.0.`,);
    throw new StepExitError(1,);
  }
  /**
   The release branch `${alpine_release%.*}` names: the release without its last dot component.
   */
  const alpineBranch = alpineRelease.slice(
    0,
    alpineRelease.lastIndexOf('.',),
  );
  /**
   The staged instructions with the branch filled in.
   */
  const installText = ALPINE_INSTALL_TEXT.replaceAll(
    '@ALPINE_BRANCH@',
    alpineBranch,
  );
  await writeFile(
    `${stage}/INSTALL.txt`,
    installText,
    'utf8',
  );
  await programOrEnd({
    file: 'grep',
    args: [
      '--fixed-strings',
      `Needs Alpine ${alpineBranch} or newer`,
      `${stage}/INSTALL.txt`,
    ],
  },);
  /**
   The archive name under `dist/`.
   */
  const asset = `${stageName}.tar.gz`;
  /**
   What `git log -1 --format=%ct` printed.
   */
  const epochRun = await runProgram({
    file: 'git',
    args: [
      'log',
      '-1',
      '--format=%ct',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (epochRun.status !== 0)
    throw new StepExitError(epochRun.status,);
  /**
   The commit epoch the archive timestamps carry.
   */
  const epoch = withoutTrailingLineBreaks(epochRun.stdout,);
  await runTwoProgramPipelineOrEnd({
    first: {
      file: 'tar',
      args: [
        '--sort=name',
        '--owner=0',
        '--group=0',
        '--numeric-owner',
        `--mtime=@${epoch}`,
        '--create',
        '--file',
        '-',
        '--directory',
        'dist',
        stageName,
      ],
    },
    second: {
      file: 'gzip',
      args: [
        '--no-name',
        '--best',
      ],
    },
    outputFile: `dist/${asset}`,
    cwd: process.cwd(),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `asset=dist/${asset}\n`,
  },);
  await programOrEnd({
    file: 'tar',
    args: [
      '--list',
      '--verbose',
      '--file',
      `dist/${asset}`,
    ],
  },);
}
