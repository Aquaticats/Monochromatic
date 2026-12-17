import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
  posix,
  win32,
} from 'node:path';
import { pathToFileURL, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  commonGitPathsForPlatform,
  RealGitNotFoundError,
  resolveRealGit,
  SELF_SHIM_MARKERS,
} from '../dist/final/node/index.mjs';
import {
  captureResolutionError,
  createTempDirectory,
  EXECUTABLE_MODE,
  writeExecutable,
} from './disposable-executable-fixture.ts';

//region Disposable executable fixtures

/**
 File mode leaving fixture readable but not executable.
 */
const NON_EXECUTABLE_MODE = 0o644;

/**
 File mode allowing execution while denying read access.
 */
const UNREADABLE_EXECUTABLE_MODE = 0o111;

/**
 Prefix bytes placing self-shim marker beyond resolver inspection bound.
 */
const PADDED_SELF_SHIM_PREFIX_BYTES = 65_536;

/**
 Distinct successful resolutions needed to exceed bounded cache capacity.
 */
const CACHE_EVICTION_FIXTURE_COUNT = 17;

/**
 Child-process deadline proving special-file candidates cannot block resolver.
 */
const RESOLVER_CHILD_TIMEOUT_MS = 2_000;

/* oxlint-disable typescript/strict-void-return -- node:util.promisify intentionally accepts execFile while promise result excludes ChildProcess handle. */
/**
 Promise adapter for external fixture and isolated resolver processes.
 */
const executeFile = promisify(execFile,);
/* oxlint-enable typescript/strict-void-return */

/**
 Shell script standing in for external real Git.
 */
const REAL_GIT_CONTENT = `#!/bin/sh
echo real git "$@"
`;

/**
 Separator a Windows command shim writes between package path segments.
 */
const WINDOWS_PATH_SEPARATOR = '\\';

/**
 Markers the resolver recognises, as the package declares them,
 so no self-shim fixture spells a marker of its own.
 */
const SELF_SHIM_MARKERS_LIST: readonly string[] = [...SELF_SHIM_MARKERS,];

/**
 Writes a disposable `git` script a package manager generates for one marker.
 The marker's own spelling decides the script's platform:
 a marker holding a backslash belongs to a Windows batch shim,
 every other marker to a POSIX script naming the package.
 
 @param marker - Self-shim marker the script must contain
 
 @returns Content of a script that delegates to the Git policy wrapper
 
 @example
 ```ts
 shimContentNaming(portableMarker());
 // => '#!/bin/sh' as its first line, the marker as its second
 ```
 */
function shimContentNaming(marker: string,): string {
  if (marker.includes(WINDOWS_PATH_SEPARATOR,))
    return [
      '@ECHO off',
      `node "%~dp0\\..\\${marker}" %*`,
      '',
    ].join('\n',);
  return [
    '#!/bin/sh',
    `# ${marker}`,
    '',
  ].join('\n',);
}

/**
 Portable spelling among the markers the resolver recognises,
 the one a POSIX package manager writes into its `git` shim.
 
 @returns Marker naming the wrapper with portable path separators.
 
 @throws When no recognised marker is portable,
 which would leave every POSIX fixture below naming nothing.
 */
function portableMarker(): string {
  for (const marker of SELF_SHIM_MARKERS_LIST) {
    if (!marker.includes(WINDOWS_PATH_SEPARATOR,))
      return marker;
  }
  throw new Error('No self-shim marker spells the wrapper with portable separators',);
}

/**
 Self-referential POSIX `git` shim, derived from the marker the resolver recognises.
 */
const PACKAGE_NAME_SHIM_CONTENT = shimContentNaming(portableMarker(),);

/**
 Marker line a padded self shim carries past the inspection bound,
 derived from the marker the resolver recognises.
 */
const PADDED_SELF_SHIM_MARKER_LINE = `\n${portableMarker()}\n`;

/**
 Cases proving every known Git policy self-shim marker is skipped.
 */
const SELF_SHIM_CASES: readonly {
  readonly name: string;
  readonly content: string;
}[] = SELF_SHIM_MARKERS_LIST.map(function mapMarkerToShimCase(marker,) {
  return {
    name: `the marker ${marker}`,
    content: shimContentNaming(marker,),
  };
},);

/**
 Resolves Git in isolated process with deadline protecting FIFO regression tests.
 
 @param pathEnv - PATH-like candidate directories passed to child resolver.
 
 @param commonGitPaths - Preferred paths passed to child resolver.
 
 @returns Resolved path plus captured verbose diagnostics.
 
 @throws When resolver blocks beyond deadline or child lookup fails.
 
 @example
 ```ts
 await resolveRealGitInChild({
   pathEnv: '/tmp/bin:/usr/bin',
   commonGitPaths: ['/usr/bin/git'],
 });
 ```
 */
async function resolveRealGitInChild({
  pathEnv,
  commonGitPaths,
  verbose = true,
}: {
  readonly pathEnv: string;
  readonly commonGitPaths: readonly string[];
  readonly verbose?: boolean;
},): Promise<{
  readonly resolvedPath: string;
  readonly diagnostics: string;
}> {
  /**
   Built package interface loaded by child process.
   */
  const moduleUrl = pathToFileURL(join(
    import.meta.dirname,
    '..',
    'dist',
    'final',
    'node',
    'index.mjs',
  ),)
    .href;
  /**
   Destination-JavaScript-safe serialized resolver inputs.
   */
  const serializedOptions = JSON.stringify({
    pathEnv,
    commonGitPaths,
  },);
  /**
   Child module source using only JSON-encoded interpolations.
   */
  const childSource = `import { resolveRealGit } from ${JSON.stringify(moduleUrl,)};\nprocess.stdout.write(await resolveRealGit(${serializedOptions}));\n`;
  /**
   Child environment, verbose only when the caller asked for debug diagnostics.
   */
  const childEnvironment: NodeJS.ProcessEnv = { ...process.env, };
  if (verbose)
    childEnvironment.MONOCHROMATIC_VERBOSE = 'true';
  else
    Reflect.deleteProperty(childEnvironment, 'MONOCHROMATIC_VERBOSE',);
  /**
   Isolated resolver output.
   */
  const {
    stdout,
    stderr,
  } = await executeFile(
    process.execPath,
    [
      '--input-type=module',
      '--eval',
      childSource,
    ],
    {
      timeout: RESOLVER_CHILD_TIMEOUT_MS,
      env: childEnvironment,
    },
  );
  return {
    resolvedPath: stdout,
    diagnostics: stderr,
  };
}

/**
 Creates executable FIFO candidate for non-blocking resolver tests.
 
 @param path - Absolute FIFO path to create.
 
 @returns Nothing after FIFO is executable.
 
 @example
 ```ts
 await createExecutableFifo('/tmp/git');
 ```
 */
async function createExecutableFifo(path: string,): Promise<void> {
  await executeFile(
    'mkfifo',
    [path,],
  );
  await chmod(
    path,
    EXECUTABLE_MODE,
  );
}

//endregion Disposable executable fixtures

await describe({
  name: resolveRealGit.name,
  concurrency: 1,
  children: [
    //region Selection priority and self-shim exclusion

    it({
      name: 'promotes PATH-exposed common Git over earlier external Git',
      fn: async function promotesCommonGit(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Earlier ordinary PATH directory.
         */
        const ordinaryBin = join(tempDirectory.path, 'ordinary-bin',);
        /**
         Later common PATH directory.
         */
        const commonBin = join(tempDirectory.path, 'common-bin',);
        await Promise.all([
          mkdir(ordinaryBin,),
          mkdir(commonBin,),
        ],);
        /**
         Earlier external executable that common priority must supersede.
         */
        const ordinaryGit = join(ordinaryBin, 'git',);
        /**
         Later preferred executable exposed through PATH.
         */
        const commonGit = join(commonBin, 'git',);
        await Promise.all([
          writeExecutable({ path: ordinaryGit, content: REAL_GIT_CONTENT, },),
          writeExecutable({ path: commonGit, content: REAL_GIT_CONTENT, },),
        ],);

        expect(await resolveRealGit({
          pathEnv: [ordinaryBin, commonBin,].join(delimiter,),
          commonGitPaths: [commonGit,],
        },),).toBe(commonGit,);
      },
    },),
    it({
      name: 'skips four absent package-bin candidates before common Git',
      fn: async function skipsAbsentPackageBins(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH directory containing selected common Git fixture.
         */
        const commonBin = join(tempDirectory.path, 'common-bin',);
        await mkdir(commonBin,);
        /**
         Selected executable after absent workspace candidates.
         */
        const commonGit = join(commonBin, 'git',);
        await writeExecutable({ path: commonGit, content: REAL_GIT_CONTENT, },);
        /**
         Broad PATH-like sequence reproducing package-local bin misses.
         */
        const pathEnv = [
          join(tempDirectory.path, 'package-a', 'node_modules', '.bin',),
          join(tempDirectory.path, 'package-b', 'node_modules', '.bin',),
          join(tempDirectory.path, 'package-c', 'node_modules', '.bin',),
          join(tempDirectory.path, 'package-d', 'node_modules', '.bin',),
          commonBin,
        ].join(delimiter,);

        expect(await resolveRealGit({
          pathEnv,
          commonGitPaths: [commonGit,],
        },),).toBe(commonGit,);
      },
    },),
    it({
      name: 'rejects executable FIFO candidate without waiting for a writer',
      skip: process.platform === 'win32',
      fn: async function rejectsExecutableFifo(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Earlier PATH directory containing executable FIFO candidate.
         */
        const fifoBin = join(tempDirectory.path, 'fifo-bin',);
        /**
         Later PATH directory containing regular executable candidate.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await Promise.all([
          mkdir(fifoBin,),
          mkdir(externalBin,),
        ],);
        /**
         Executable FIFO that must not be opened in blocking mode.
         */
        const fifoGit = join(fifoBin, 'git',);
        /**
         Regular executable selected after FIFO rejection.
         */
        const externalGit = join(externalBin, 'git',);
        await Promise.all([
          createExecutableFifo(fifoGit,),
          writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },),
        ],);

        /**
         Isolated result proving FIFO candidate cannot block lookup.
         */
        const result = await resolveRealGitInChild({
          pathEnv: [fifoBin, externalBin,].join(delimiter,),
          commonGitPaths: [],
        },);

        expect(result.resolvedPath,).toBe(externalGit,);
      },
    },),
    it({
      name: 'does not inspect later unreadable candidate after common Git resolves',
      skip: process.platform === 'win32',
      fn: async function doesNotInspectLaterUnreadableCandidate(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Earlier PATH directory containing preferred common executable.
         */
        const commonBin = join(tempDirectory.path, 'common-bin',);
        /**
         Later PATH directory containing executable without read permission.
         */
        const unreadableBin = join(tempDirectory.path, 'unreadable-bin',);
        await Promise.all([
          mkdir(commonBin,),
          mkdir(unreadableBin,),
        ],);
        /**
         Preferred regular executable that must end sequential lookup.
         */
        const commonGit = join(commonBin, 'git',);
        /**
         Later candidate that emits path-specific diagnostic if inspected.
         */
        const unreadableGit = join(unreadableBin, 'git',);
        await Promise.all([
          writeExecutable({ path: commonGit, content: REAL_GIT_CONTENT, },),
          writeFile(
            unreadableGit,
            REAL_GIT_CONTENT,
            { mode: UNREADABLE_EXECUTABLE_MODE, },
          ),
        ],);
        /**
         Child result carrying positive-control resolver log.
         */
        const result = await resolveRealGitInChild({
          pathEnv: [commonBin, unreadableBin,].join(delimiter,),
          commonGitPaths: [commonGit,],
        },);

        expect(result.resolvedPath,).toBe(commonGit,);
        expect(result.diagnostics,).toContain('resolved real Git at',);
        expect(result.diagnostics,).not.toContain(unreadableGit,);
      },
    },),
    ...SELF_SHIM_CASES.map(function mapSelfShimCase(selfShimCase,) {
      return it({
        name: `skips ${selfShimCase.name} and resolves later external Git`,
        fn: async function skipsSelfShim(): Promise<void> {
          await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
          /**
           Directory containing self-referential wrapper fixture.
           */
          const selfBin = join(tempDirectory.path, 'self-bin',);
          /**
           Directory containing external Git fixture.
           */
          const externalBin = join(tempDirectory.path, 'external-bin',);
          await Promise.all([
            mkdir(selfBin,),
            mkdir(externalBin,),
          ],);
          /**
           Self-referential executable rejected by marker inspection.
           */
          const selfGit = join(selfBin, 'git',);
          /**
           External executable selected after wrapper rejection.
           */
          const externalGit = join(externalBin, 'git',);
          await Promise.all([
            writeExecutable({ path: selfGit, content: selfShimCase.content, },),
            writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },),
          ],);

          expect(await resolveRealGit({
            pathEnv: [selfBin, externalBin,].join(delimiter,),
            commonGitPaths: [],
          },),).toBe(externalGit,);
        },
      },);
    },),
    it({
      name: 'rejects padded self shim whose marker follows inspection bound',
      fn: async function rejectsPaddedSelfShim(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Earlier PATH directory containing oversized non-native wrapper.
         */
        const paddedBin = join(tempDirectory.path, 'padded-bin',);
        /**
         Later PATH directory containing external Git fixture.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await Promise.all([
          mkdir(paddedBin,),
          mkdir(externalBin,),
        ],);
        /**
         Oversized wrapper whose self marker is outside bounded prefix.
         */
        const paddedGit = join(paddedBin, 'git',);
        /**
         External executable selected after oversized wrapper rejection.
         */
        const externalGit = join(externalBin, 'git',);
        /**
         Non-native wrapper bytes placing package marker after bound.
         */
        const paddedSelfShim = Buffer.concat([
          Buffer.from('#!/bin/sh\n',),
          Buffer.alloc(PADDED_SELF_SHIM_PREFIX_BYTES, '#',),
          Buffer.from(PADDED_SELF_SHIM_MARKER_LINE,),
        ],);
        await Promise.all([
          writeExecutable({ path: paddedGit, content: paddedSelfShim, },),
          writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },),
        ],);

        expect(await resolveRealGit({
          pathEnv: [paddedBin, externalBin,].join(delimiter,),
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'skips prioritized common self shim before ordinary PATH Git',
      fn: async function skipsCommonSelfShim(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Earlier ordinary PATH directory.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        /**
         Later promoted self-shim directory.
         */
        const selfBin = join(tempDirectory.path, 'self-bin',);
        await Promise.all([
          mkdir(externalBin,),
          mkdir(selfBin,),
        ],);
        /**
         External executable selected after promoted self shim is rejected.
         */
        const externalGit = join(externalBin, 'git',);
        /**
         Promoted wrapper fixture.
         */
        const selfGit = join(selfBin, 'git',);
        await Promise.all([
          writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },),
          writeExecutable({ path: selfGit, content: PACKAGE_NAME_SHIM_CONTENT, },),
        ],);

        expect(await resolveRealGit({
          pathEnv: [externalBin, selfBin,].join(delimiter,),
          commonGitPaths: [selfGit,],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'falls back to PATH order when preferred path is not exposed',
      fn: async function fallsBackToPathOrder(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH directory containing fallback executable.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         PATH executable selected because preferred path is absent.
         */
        const externalGit = join(externalBin, 'git',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        expect(await resolveRealGit({
          pathEnv: externalBin,
          commonGitPaths: [join(tempDirectory.path, 'missing', 'git',),],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'skips non-executable candidate and selects later Git',
      fn: async function skipsNonExecutableCandidate(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Earlier directory containing readable non-executable candidate.
         */
        const nonExecutableBin = join(tempDirectory.path, 'non-executable-bin',);
        /**
         Later directory containing usable executable.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await Promise.all([
          mkdir(nonExecutableBin,),
          mkdir(externalBin,),
        ],);
        /**
         Candidate rejected because execute permission is absent.
         */
        const nonExecutableGit = join(nonExecutableBin, 'git',);
        /**
         Later selected executable.
         */
        const externalGit = join(externalBin, 'git',);
        await Promise.all([
          writeFile(
            nonExecutableGit,
            REAL_GIT_CONTENT,
            { mode: NON_EXECUTABLE_MODE, },
          ),
          writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },),
        ],);

        expect(await resolveRealGit({
          pathEnv: [nonExecutableBin, externalBin,].join(delimiter,),
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),

    //endregion Selection priority and self-shim exclusion

    //region Platform and path semantics

    it({
      name: 'follows Windows PATHEXT and common-path identity case-insensitively',
      fn: async function followsWindowsPathExtensions(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Directory containing Windows-named executable fixtures.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         Earlier PATHEXT candidate superseded by promoted common candidate.
         */
        const comGit = join(externalBin, 'git.COM',);
        /**
         Case-insensitively matched preferred executable.
         */
        const exeGit = join(externalBin, 'git.EXE',);
        await Promise.all([
          writeExecutable({ path: comGit, content: REAL_GIT_CONTENT, },),
          writeExecutable({ path: exeGit, content: REAL_GIT_CONTENT, },),
        ],);

        expect(await resolveRealGit({
          pathEnv: [
            join(tempDirectory.path, 'missing-bin',),
            externalBin,
          ].join(';',),
          platform: 'win32',
          pathExtensions: '.COM;.EXE;.BAT;.CMD',
          commonGitPaths: [exeGit.toLowerCase(),],
        },),).toBe(exeGit,);
      },
    },),
    it({
      name: 'reads an injected Windows PATH spelled with initial capital',
      fn: async function readsCapitalizedWindowsPath(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH directory exposed only through the capitalized environment key.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         Executable selected from the capitalized environment key.
         */
        const externalGit = join(externalBin, 'git.EXE',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        expect(await resolveRealGit({
          platform: 'win32',
          environment: { Path: externalBin, },
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'reads an injected Windows PATHEXT spelled with initial capital',
      fn: async function readsCapitalizedWindowsPathExtensions(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH directory containing the fixture executable.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         Executable extension supplied only through the capitalized PATHEXT key.
         */
        const externalGit = join(externalBin, 'git.ABC',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        expect(await resolveRealGit({
          platform: 'win32',
          environment: {
            PATH: externalBin,
            PathExt: '.ABC',
          },
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'reads Windows installation roots from mixed-case environment keys',
      fn: async () => {
        /**
         Program Files root spelled in lowercase in the environment object.
         */
        const programFiles = String.raw`C:\program-files`;
        /**
         Native program files root spelled in lowercase in the environment object.
         */
        const programW6432 = String.raw`C:\program-files-64`;
        /**
         Thirty-two-bit program files root spelled in lowercase in the environment object.
         */
        const programFilesX86 = String.raw`C:\program-files-32`;
        /**
         Local application data root spelled in lowercase in the environment object.
         */
        const localAppData = String.raw`C:\local-app-data`;
        /**
         Common Git paths derived from the mixed-case environment object.
         */
        const commonPaths = commonGitPathsForPlatform({
          platform: 'win32',
          environment: {
            programfiles: programFiles,
            programw6432: programW6432,
            'programfiles(x86)': programFilesX86,
            localappdata: localAppData,
          },
        },);

        for (const root of [programFiles, programW6432, programFilesX86,]) {
          expect(commonPaths,).toContain(win32.join(root, 'Git', 'cmd', 'git.exe',),);
          expect(commonPaths,).toContain(win32.join(root, 'Git', 'bin', 'git.exe',),);
        }
        expect(commonPaths,).toContain(
          win32.join(localAppData, 'Programs', 'Git', 'cmd', 'git.exe',),
        );
        expect(commonPaths,).toContain(
          win32.join(localAppData, 'Programs', 'Git', 'bin', 'git.exe',),
        );
      },
    },),
    it({
      name: 'splits injected POSIX PATH on the POSIX delimiter regardless of host',
      fn: async function splitsInjectedPosixPath(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH entry that exposes no executable.
         */
        const absentBin = 'absent-bin';
        /**
         PATH entry that exposes the selected executable.
         */
        const externalBin = 'external-bin';
        await mkdir(join(tempDirectory.path, externalBin,),);
        /**
         Executable exposed by the second POSIX PATH entry.
         */
        const externalGit = join(tempDirectory.path, externalBin, 'git',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        expect(await resolveRealGit({
          pathEnv: [absentBin, externalBin,].join(posix.delimiter,),
          cwd: tempDirectory.path,
          platform: 'linux',
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'resolves relative PATH entry against injected working directory',
      fn: async function resolvesRelativePathEntry(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Relative PATH directory under injected cwd.
         */
        const externalBin = join(tempDirectory.path, 'bin',);
        await mkdir(externalBin,);
        /**
         Absolute result expected from relative PATH input.
         */
        const externalGit = join(externalBin, 'git',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        expect(await resolveRealGit({
          pathEnv: 'bin',
          cwd: tempDirectory.path,
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'resolves empty PATH entry against injected working directory',
      fn: async function resolvesEmptyPathEntry(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Executable exposed by empty PATH entry at injected cwd.
         */
        const externalGit = join(tempDirectory.path, 'git',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        expect(await resolveRealGit({
          pathEnv: '',
          cwd: tempDirectory.path,
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'uses injected environment PATH when explicit path is absent',
      fn: async function usesInjectedEnvironmentPath(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Directory exposed only through injected process environment.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         Executable selected from injected environment.
         */
        const externalGit = join(externalBin, 'git',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        expect(await resolveRealGit({
          environment: { PATH: externalBin, },
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),

    //endregion Platform and path semantics

    //region Cache and failure lifetime

    it({
      name: 'shares in-flight resolution across concurrent equal calls',
      fn: async function sharesInflightResolution(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Directory containing concurrently resolved executable.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         Executable expected from both concurrent calls.
         */
        const externalGit = join(externalBin, 'git',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);
        /**
         Concurrent equal lookup results.
         */
        const resolved = await Promise.all([
          resolveRealGit({ pathEnv: externalBin, commonGitPaths: [], },),
          resolveRealGit({ pathEnv: externalBin, commonGitPaths: [], },),
        ],);

        expect(resolved,).toEqual([externalGit, externalGit,],);
      },
    },),
    it({
      name: 'reuses successful resolution after executable disappears',
      fn: async function reusesSuccessfulResolution(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Directory containing cache fixture.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         Executable removed after initial successful lookup.
         */
        const externalGit = join(externalBin, 'git',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);
        /**
         Initial result persisted by candidate-sequence identity.
         */
        const initial = await resolveRealGit({
          pathEnv: externalBin,
          commonGitPaths: [],
        },);
        await rm(externalGit,);

        expect(initial,).toBe(externalGit,);
        expect(await resolveRealGit({
          pathEnv: externalBin,
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'separates successful resolutions for changed effective candidates',
      fn: async function separatesChangedInputs(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         First candidate directory.
         */
        const firstBin = join(tempDirectory.path, 'first-bin',);
        /**
         Second candidate directory.
         */
        const secondBin = join(tempDirectory.path, 'second-bin',);
        await Promise.all([
          mkdir(firstBin,),
          mkdir(secondBin,),
        ],);
        /**
         First candidate result.
         */
        const firstGit = join(firstBin, 'git',);
        /**
         Second candidate result.
         */
        const secondGit = join(secondBin, 'git',);
        await Promise.all([
          writeExecutable({ path: firstGit, content: REAL_GIT_CONTENT, },),
          writeExecutable({ path: secondGit, content: REAL_GIT_CONTENT, },),
        ],);

        expect(await resolveRealGit({
          pathEnv: firstBin,
          commonGitPaths: [],
        },),).toBe(firstGit,);
        expect(await resolveRealGit({
          pathEnv: secondBin,
          commonGitPaths: [],
        },),).toBe(secondGit,);
      },
    },),
    it({
      name: 'evicts least-recently-used success after cache capacity',
      fn: async function evictsLeastRecentlyUsedSuccess(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Distinct PATH directories exceeding documented cache capacity.
         */
        const cacheBinPaths = Array.from(
          { length: CACHE_EVICTION_FIXTURE_COUNT, },
          function cacheBinPath(_unused, index,) {
            return join(
              tempDirectory.path,
              `cache-bin-${String(index,)}`,
            );
          },
        );
        await Promise.all(cacheBinPaths.map(async function createCachedGit(cacheBinPath,) {
          await mkdir(cacheBinPath,);
          await writeExecutable({
            path: join(cacheBinPath, 'git',),
            content: REAL_GIT_CONTENT,
          },);
        },),);

        for (const cacheBinPath of cacheBinPaths) {
          // oxlint-disable-next-line no-await-in-loop -- insertion order establishes deterministic LRU eviction
          await resolveRealGit({
            pathEnv: cacheBinPath,
            commonGitPaths: [],
          },);
        }

        /**
         Oldest successful candidate expected to have been evicted.
         */
        const [oldestCacheBinPath,] = cacheBinPaths;
        if (oldestCacheBinPath === undefined)
          throw new Error('Cache eviction fixture did not create oldest candidate.',);
        await rm(join(oldestCacheBinPath, 'git',),);
        /**
         Fresh lookup failure proving oldest success no longer remains cached.
         */
        const caught = await captureResolutionError({
          pathEnv: oldestCacheBinPath,
          commonGitPaths: [],
        },);

        expect(caught,).toBeInstanceOf(RealGitNotFoundError,);
      },
    },),
    it({
      name: 'retries rejected resolution after executable appears',
      fn: async function retriesRejectedResolution(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Existing directory whose Git candidate initially does not exist.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         Candidate created only after initial rejection.
         */
        const externalGit = join(externalBin, 'git',);
        /**
         Initial no-candidate failure.
         */
        const caught = await captureResolutionError({
          pathEnv: externalBin,
          commonGitPaths: [],
        },);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        expect(caught,).toBeInstanceOf(RealGitNotFoundError,);
        expect(await resolveRealGit({
          pathEnv: externalBin,
          commonGitPaths: [],
        },),).toBe(externalGit,);
      },
    },),
    it({
      name: 'throws dedicated error when PATH exposes no usable candidate',
      fn: async function throwsDedicatedError(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Captured dedicated lookup failure.
         */
        const caught = await captureResolutionError({
          pathEnv: join(tempDirectory.path, 'missing-bin',),
          commonGitPaths: [],
        },);

        expect(caught,).toBeInstanceOf(RealGitNotFoundError,);
        expect((caught as Error).name,).toBe('RealGitNotFoundError',);
        expect((caught as Error).message,).toContain('examining 1 PATH candidates',);
        expect((caught as Error).message,).toContain('PATH/PATHEXT',);
      },
    },),

    //endregion Cache and failure lifetime

    //region Resolution diagnostics

    it({
      name: 'reports PATH order when no common platform path was promoted',
      fn: async function reportsPathOrderSelection(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH directory containing the only candidate.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await mkdir(externalBin,);
        /**
         Executable selected in plain PATH order.
         */
        const externalGit = join(externalBin, 'git',);
        await writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },);

        /**
         Child diagnostics for a lookup without preferred common paths.
         */
        const result = await resolveRealGitInChild({
          pathEnv: externalBin,
          commonGitPaths: [],
        },);

        expect(result.resolvedPath,).toBe(externalGit,);
        expect(result.diagnostics,).toContain(
          `resolved real Git at ${externalGit} from PATH order`,
        );
        expect(result.diagnostics,).not.toContain('from a promoted common platform path',);
      },
    },),
    it({
      name: 'reports the promoted common platform path that wins the scan',
      fn: async function reportsPromotedSelection(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Earlier ordinary PATH directory.
         */
        const ordinaryBin = join(tempDirectory.path, 'ordinary-bin',);
        /**
         Later PATH directory holding the promoted candidate.
         */
        const commonBin = join(tempDirectory.path, 'common-bin',);
        await Promise.all([
          mkdir(ordinaryBin,),
          mkdir(commonBin,),
        ],);
        /**
         Executable superseded by the promoted common path.
         */
        const ordinaryGit = join(ordinaryBin, 'git',);
        /**
         Promoted executable the scan selects.
         */
        const commonGit = join(commonBin, 'git',);
        await Promise.all([
          writeExecutable({ path: ordinaryGit, content: REAL_GIT_CONTENT, },),
          writeExecutable({ path: commonGit, content: REAL_GIT_CONTENT, },),
        ],);

        /**
         Child diagnostics for a lookup that promotes an exposed common path.
         */
        const result = await resolveRealGitInChild({
          pathEnv: [ordinaryBin, commonBin,].join(delimiter,),
          commonGitPaths: [commonGit,],
        },);

        expect(result.resolvedPath,).toBe(commonGit,);
        expect(result.diagnostics,).toContain(
          `resolved real Git at ${commonGit} from a promoted common platform path`,
        );
      },
    },),

    //endregion Resolution diagnostics

    //region Rejected candidate diagnostics

    it({
      name: 'names a candidate rejected for exceeding the inspection bound',
      fn: async function namesOversizedCandidate(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH directory containing the only, oversized wrapper candidate.
         */
        const oversizedBin = join(tempDirectory.path, 'oversized-bin',);
        await mkdir(oversizedBin,);
        /**
         Wrapper whose self marker sits beyond the inspection bound.
         */
        const oversizedGit = join(oversizedBin, 'git',);
        /**
         Non-native wrapper bytes placing the package marker after the bound.
         */
        const oversizedWrapper = Buffer.concat([
          Buffer.from('#!/bin/sh\n',),
          Buffer.alloc(PADDED_SELF_SHIM_PREFIX_BYTES, '#',),
          Buffer.from(PADDED_SELF_SHIM_MARKER_LINE,),
        ],);
        await writeExecutable({ path: oversizedGit, content: oversizedWrapper, },);

        /**
         Failure recorded when the only candidate exceeds the inspection bound.
         */
        const caught = await captureResolutionError({
          pathEnv: oversizedBin,
          commonGitPaths: [],
        },);

        expect(caught,).toBeInstanceOf(RealGitNotFoundError,);
        expect((caught as Error).message,).toContain(oversizedGit,);
        expect((caught as Error).message,).toContain('inspection bound',);
      },
    },),
    it({
      name: 'names a candidate rejected for not being a regular file',
      skip: process.platform === 'win32',
      fn: async function namesNonRegularCandidate(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH directory containing the only, non-regular candidate.
         */
        const nonRegularBin = join(tempDirectory.path, 'non-regular-bin',);
        await mkdir(nonRegularBin,);
        /**
         Executable directory standing in for a candidate that is not a regular file.
         */
        const nonRegularGit = join(nonRegularBin, 'git',);
        await mkdir(nonRegularGit,);

        /**
         Failure recorded when the only candidate is not a regular file.
         */
        const caught = await captureResolutionError({
          pathEnv: nonRegularBin,
          commonGitPaths: [],
        },);

        expect(caught,).toBeInstanceOf(RealGitNotFoundError,);
        expect((caught as Error).message,).toContain(nonRegularGit,);
        expect((caught as Error).message,).toContain('not regular files',);
      },
    },),

    it({
      name: 'names a candidate denied execute permission and its remediation',
      skip: process.platform === 'win32',
      fn: async function namesAccessDeniedCandidate(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         PATH directory containing the only, non-executable candidate.
         */
        const deniedBin = join(tempDirectory.path, 'denied-bin',);
        await mkdir(deniedBin,);
        /**
         Candidate whose execute permission is denied.
         */
        const deniedGit = join(deniedBin, 'git',);
        await writeFile(
          deniedGit,
          REAL_GIT_CONTENT,
          { mode: NON_EXECUTABLE_MODE, },
        );

        /**
         Failure recorded when the only candidate's execute permission is denied.
         */
        const caught = await captureResolutionError({
          pathEnv: deniedBin,
          commonGitPaths: [],
        },);

        expect(caught,).toBeInstanceOf(RealGitNotFoundError,);
        expect((caught as Error).message,).toContain(deniedGit,);
        expect((caught as Error).message,).toContain('execute permission was denied',);
        expect((caught as Error).message,).toContain('noexec',);
        expect((caught as Error).message,).not.toContain('Ensure Git is installed',);
      },
    },),
    it({
      name: 'reports an access-denied candidate at default verbosity before selecting later Git',
      skip: process.platform === 'win32',
      fn: async function reportsAccessDeniedAtDefaultVerbosity(): Promise<void> {
        await using tempDirectory = await createTempDirectory({ prefix: 'git-executable-', },);
        /**
         Earlier PATH directory containing an executable without execute permission.
         */
        const deniedBin = join(tempDirectory.path, 'denied-bin',);
        /**
         Later PATH directory containing a usable executable.
         */
        const externalBin = join(tempDirectory.path, 'external-bin',);
        await Promise.all([
          mkdir(deniedBin,),
          mkdir(externalBin,),
        ],);
        /**
         Candidate rejected because execute permission was denied.
         */
        const deniedGit = join(deniedBin, 'git',);
        /**
         Later executable selected after the denial.
         */
        const externalGit = join(externalBin, 'git',);
        await Promise.all([
          writeFile(
            deniedGit,
            REAL_GIT_CONTENT,
            { mode: NON_EXECUTABLE_MODE, },
          ),
          writeExecutable({ path: externalGit, content: REAL_GIT_CONTENT, },),
        ],);

        /**
         Child result at default verbosity.
         */
        const result = await resolveRealGitInChild({
          pathEnv: [deniedBin, externalBin,].join(delimiter,),
          commonGitPaths: [],
          verbose: false,
        },);

        expect(result.resolvedPath,).toBe(externalGit,);
        expect(result.diagnostics,).toContain(deniedGit,);
        expect(result.diagnostics,).toContain('cannot be executed',);
      },
    },),

    //endregion Rejected candidate diagnostics
  ],
},);
