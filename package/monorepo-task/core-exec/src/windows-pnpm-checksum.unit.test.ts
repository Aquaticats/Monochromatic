/**
 The Windows pnpm archive checksum the daily update writes from `chromapm.lock.json`'s `pnpm` row and the GitHub
 release asset digest.

 Every case uses a disposable repository and a stand-in fetch: no network request and no real lock file is touched.
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PNPM_WINDOWS_ARCHIVE_NAME,
  pnpmReleaseFromLock,
  publishedPnpmWindowsSha256,
  WINDOWS_PNPM_CHECKSUM_PATH,
  windowsPnpmChecksumFileText,
  windowsPnpmChecksumFromText,
  writeWindowsPnpmChecksumFromLock,
} from '../dist/final/node/testing.mjs';

//region Fixtures

/**
 Repository-relative path of the lock.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 A lowercase hexadecimal SHA-256 stand-in.
 */
const OLD_SHA256 = '0'.repeat(64,);

/**
 Another lowercase hexadecimal SHA-256 stand-in.
 */
const NEW_SHA256 = 'a'.repeat(64,);

/**
 One lock text with a pnpm release.

 @param release - pnpm version the lock records

 @returns lock file text

 @example
 ```ts
 const text = lockTextOf('12.31.0');
 ```
 */
function lockTextOf(release: string,): string {
  return `${JSON.stringify({
    tools: {
      pnpm: { version: release, },
    },
  },)}\n`;
}

/**
 A stand-in GitHub answer listing one archive with a digest.

 @param release - pnpm release asked for

 @param digest - asset digest text, absent when the asset carries none

 @returns response

 @example
 ```ts
 const response = releaseAnswer({ release: '12.31.0', digest: `sha256:${'a'.repeat(64)}`, });
 ```
 */
function releaseAnswer({
  release,
  digest,
}: {
  readonly release: string;
  readonly digest?: string;
},): Response {
  return Response.json(
    {
      assets: [
        {
          name: 'other.zip',
          digest: 'sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff',
        },
        {
          name: PNPM_WINDOWS_ARCHIVE_NAME,
          ...(digest === undefined ? {} : { digest, }),
        },
      ],
      tag_name: `v${release}`,
    },
    { status: 200, },
  );
}

/**
 Writes a disposable repository with a lock and optionally a checksum file.

 @param lockRelease - pnpm release the lock records

 @param recordedRelease - pnpm release the checksum file records, absent for no file

 @returns repository root

 @example
 ```ts
 const root = await writeRepository({ lockRelease: '12.31.0', recordedRelease: '12.31.0', });
 ```
 */
async function writeRepository({
  lockRelease,
  recordedRelease,
}: {
  readonly lockRelease: string;
  readonly recordedRelease?: string;
},): Promise<string> {
  /**
   The disposable repository root.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'windows-pnpm-checksum-',
  ),);
  await writeFile(
    join(
      root,
      LOCK_PATH,
    ),
    lockTextOf(lockRelease,),
  );
  if (recordedRelease !== undefined) {
    await mkdir(
      join(
        root,
        'package',
        'mvm',
        'cli',
        'src',
      ),
      { recursive: true, },
    );
    await writeFile(
      join(
        root,
        WINDOWS_PNPM_CHECKSUM_PATH,
      ),
      windowsPnpmChecksumFileText({
        release: recordedRelease,
        sha256: OLD_SHA256,
      },),
    );
  }
  return root;
}

//endregion Fixtures

await describe({
  name: 'the Windows pnpm archive checksum',
  children: [
    it({
      name: 'reads the pnpm release the lock names',
      fn: async () => {
        const release = pnpmReleaseFromLock(lockTextOf('12.31.0',),);
        expect(release,).toBe('12.31.0',);
      },
    },),
    it({
      name: 'refuses a lock with no pnpm version',
      fn: async () => {
        let caught: unknown;
        try {
          pnpmReleaseFromLock('{"tools":{}}',);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('tools.pnpm',);
      },
    },),
    it({
      name: 'parses a recorded release and checksum and refuses a malformed file',
      fn: async () => {
        expect(
          windowsPnpmChecksumFromText({
            text: windowsPnpmChecksumFileText({
              release: '12.31.0',
              sha256: NEW_SHA256,
            },),
          },),
        ).toEqual({
          release: '12.31.0',
          sha256: NEW_SHA256,
        },);
        for (const text of [
          '[]',
          '{"release":"12.31.0"}',
          `{"release":"12.31.0","sha256":"${'A'.repeat(64,)}"}`,
        ]) {
          let caught: unknown;
          try {
            windowsPnpmChecksumFromText({ text, },);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
        }
      },
    },),
    it({
      name: 'leaves the file alone and asks GitHub nothing when it already records the locked release',
      fn: async () => {
        /**
         The disposable repository.
         */
        const root = await writeRepository({
          lockRelease: '12.31.0',
          recordedRelease: '12.31.0',
        },);
        /**
         Fetch stand-in that fails any request.
         */
        async function refuse(): Promise<Response> {
          throw new Error('GitHub must not be asked for an unchanged release',);
        }
        const result = await writeWindowsPnpmChecksumFromLock({
          repository: root,
          fetchImpl: refuse,
        },);
        expect(result.outcome,).toBe('unchanged',);
        expect(await readFile(join(root, WINDOWS_PNPM_CHECKSUM_PATH,), 'utf8',),)
          .toContain(`"sha256": "${OLD_SHA256}"`,);
        await rm(root, { force: true, recursive: true, },);
      },
    },),
    it({
      name: 'fetches the locked release asset digest and writes it when the pnpm release moved',
      fn: async () => {
        /**
         The disposable repository.
         */
        const root = await writeRepository({
          lockRelease: '12.31.0',
          recordedRelease: '12.30.1',
        },);
        /**
         URLs the fetch stand-in was asked for.
         */
        const requested: string[] = [];
        /**
         Fetch stand-in answering one release page.
         */
        async function answer(url: string,): Promise<Response> {
          requested.push(url,);
          return releaseAnswer({
            release: '12.31.0',
            digest: `sha256:${NEW_SHA256}`,
          },);
        }
        const result = await writeWindowsPnpmChecksumFromLock({
          repository: root,
          fetchImpl: answer,
        },);
        expect(result.outcome,).toBe('wrote',);
        expect(result.checksum,).toEqual({
          release: '12.31.0',
          sha256: NEW_SHA256,
        },);
        expect(requested,).toEqual(['https://api.github.com/repos/pnpm/pnpm/releases/tags/v12.31.0',],);
        const writtenText = await readFile(join(root, WINDOWS_PNPM_CHECKSUM_PATH,), 'utf8',);
        const written: unknown = JSON.parse(writtenText,);
        expect(written,).toEqual(result.checksum,);
        await rm(root, { force: true, recursive: true, },);
      },
    },),
    it({
      name: 'turns red and leaves the file as it was when the release page carries no digest',
      fn: async () => {
        /**
         The disposable repository.
         */
        const root = await writeRepository({
          lockRelease: '12.31.0',
          recordedRelease: '12.30.1',
        },);
        /**
         File text before the failed write.
         */
        const before = await readFile(join(root, WINDOWS_PNPM_CHECKSUM_PATH,), 'utf8',);
        let caught: unknown;
        try {
          await writeWindowsPnpmChecksumFromLock({
            repository: root,
            fetchImpl: async function answer() {
              return releaseAnswer({ release: '12.31.0', },);
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain(PNPM_WINDOWS_ARCHIVE_NAME,);
        expect(await readFile(join(root, WINDOWS_PNPM_CHECKSUM_PATH,), 'utf8',),).toBe(before,);
        await rm(root, { force: true, recursive: true, },);
      },
    },),
    it({
      name: 'fails naming the release and URL when GitHub answers another status',
      fn: async () => {
        let caught: unknown;
        try {
          await publishedPnpmWindowsSha256({
            release: '12.31.0',
            fetchImpl: async function answer() {
              return new Response('not found', { status: 404, },);
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('404',);
        expect((caught as Error).message,).toContain('releases/tags/v12.31.0',);
      },
    },),
    it({
      name: 'fails naming the release and URL when the request itself fails',
      fn: async () => {
        let caught: unknown;
        try {
          await publishedPnpmWindowsSha256({
            release: '12.31.0',
            fetchImpl: async function refuse() {
              throw new Error('network down',);
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('network down',);
        expect((caught as Error).message,).toContain('releases/tags/v12.31.0',);
      },
    },),
  ],
},);
