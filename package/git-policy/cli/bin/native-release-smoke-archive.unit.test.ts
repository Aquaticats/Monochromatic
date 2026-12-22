/**
 Controls for unpacking a release archive and for the executable it must hold.

 A release archive of this crate carries one executable beside its README, and an archive that lost it fails every install
 that does not compile, which is the failure the crate's `[[bin]]` guard exists for
 (`//package/git-policy/cli.container-tests:test.release-bins`). One control passes a good archive, one refuses an archive holding no
 executable, one refuses an archive holding two, and one refuses a file that is no archive at all.
 */
import {
  mkdir,
  mkdtemp,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  archiveExecutableName,
  extractReleaseArchive,
} from './native-release-smoke-archive.ts';
import {
  type ArchiveEntry,
  createReleaseArchive,
} from './release-archive-for-tests.ts';
import {
  createStandInWrapper,
  goodAnswers,
} from './stand-in-wrapper-for-release-smoke-tests.ts';

//region Fixtures

/**
 Scratch parent of every fixture directory, never the system temporary directory (`AGENTS.md`, rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 The archive name a control stages, which is the shape the release publishes for this machine.
 */
const releaseArchiveName = `monochromatic-git-policy-cli-0.6.1-alpha.55-x86_64-unknown-linux-gnu.tar.gz`;

/**
 A folder of one control's own, removed with it.
 */
type FixtureFolder = AsyncDisposable & {
  /**
   Path of the folder.
   */
  readonly path: string;
};

/**
 Makes the folder one control stages its archive in.

 @returns the folder; declare it with `await using`

 @example
 ```ts
 await using folder = await createFixtureFolder();
 ```
 */
async function createFixtureFolder(): Promise<FixtureFolder> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   The folder this control works in.
   */
  const path = await mkdtemp(join(
    scratchParent,
    'git-policy-release-archive-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 The entries a release archive of this crate carries: the one executable and its README.

 @param options - whether the executable is left out, which is the one way that archive is wrong

 @returns the entries, in the order the packaging step writes them

 @example
 ```ts
 entriesOf({ wrapper, withExecutable: false });
 ```
 */
function entriesOf({ wrapper, withExecutable, }: {
  readonly wrapper: Awaited<ReturnType<typeof createStandInWrapper>>;
  readonly withExecutable: boolean;
},): readonly ArchiveEntry[] {
  return [
    ...(withExecutable
      ? [{
        kind: 'executable',
        relativePath: archiveExecutableName,
        wrapper,
      } as const]
      : []),
    {
      kind: 'text',
      relativePath: 'README.md',
      text: '# the crate\'s README, which the packaging step copies beside the executable\n',
    },
  ];
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: extractReleaseArchive.name,
      children: [
        it({
          name: 'unpacks a good archive and answers the executable it carries, by path',
          fn: async () => {
            await using wrapper = await createStandInWrapper({ answers: goodAnswers, },);
            await using folder = await createFixtureFolder();
            /**
             The archive a release would publish for this machine.
             */
            const { archivePath, folderName, } = await createReleaseArchive({
              parentFolder: folder.path,
              archiveName: releaseArchiveName,
              entries: entriesOf({
                wrapper,
                withExecutable: true,
              },),
            },);
            await using extracted = await extractReleaseArchive({
              archivePath,
              parentFolder: folder.path,
            },);
            expect(
              extracted.executablePath.endsWith(join(
                folderName,
                archiveExecutableName,
              ),),
            ).toBe(true,);
            expect((await stat(extracted.executablePath,)).isFile(),).toBe(true,);
          },
        },),
        it({
          name: 'refuses an archive holding no executable, naming the archive and the name it wanted',
          fn: async () => {
            await using wrapper = await createStandInWrapper({ answers: goodAnswers, },);
            await using folder = await createFixtureFolder();
            /**
             An archive of a README alone, which is a release that lost its executable.
             */
            const { archivePath, } = await createReleaseArchive({
              parentFolder: folder.path,
              archiveName: releaseArchiveName,
              entries: entriesOf({
                wrapper,
                withExecutable: false,
              },),
            },);
            /**
             What the archive refused with.
             */
            let caught: unknown;
            try {
              await extractReleaseArchive({
                archivePath,
                parentFolder: folder.path,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).name,).toBe('NativeReleaseSmokeError',);
            expect((caught as Error).message,).toContain(`holds no ${archiveExecutableName}`,);
            expect((caught as Error).message,).toContain(archivePath,);
          },
        },),
        it({
          name: 'refuses an archive holding two files of the executable\'s name',
          fn: async () => {
            await using wrapper = await createStandInWrapper({ answers: goodAnswers, },);
            await using folder = await createFixtureFolder();
            /**
             An archive that carries the executable twice, which no release layout makes.
             */
            const { archivePath, } = await createReleaseArchive({
              parentFolder: folder.path,
              archiveName: releaseArchiveName,
              entries: [
                ...entriesOf({
                  wrapper,
                  withExecutable: true,
                },),
                {
                  kind: 'executable',
                  relativePath: join(
                    'extra',
                    archiveExecutableName,
                  ),
                  wrapper,
                },
              ],
            },);
            /**
             What the archive refused with.
             */
            let caught: unknown;
            try {
              await extractReleaseArchive({
                archivePath,
                parentFolder: folder.path,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).name,).toBe('NativeReleaseSmokeError',);
            expect((caught as Error).message,).toContain('holds 2 files named',);
          },
        },),
        it({
          name: 'refuses a file that is no archive, quoting what tar answered',
          fn: async () => {
            await using folder = await createFixtureFolder();
            /**
             A file that carries the archive's own name and none of its contents.
             */
            const archivePath = join(
              folder.path,
              releaseArchiveName,
            );
            await writeFile(
              archivePath,
              'this is not a gzip archive\n',
            );
            /**
             What the file refused with.
             */
            let caught: unknown;
            try {
              await extractReleaseArchive({
                archivePath,
                parentFolder: folder.path,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).name,).toBe('NativeReleaseSmokeError',);
            expect((caught as Error).message,).toContain(`could not be unpacked`,);
            expect((caught as Error).message,).toContain(archivePath,);
          },
        },),
      ],
    },),
  ],
},);
