/**
 The scanner install: the release this repository publishes, its provenance, and what a run does when a version has no
 archive yet.

 The scan step the install feeds drives the release archive's own binary, so the install is where a wrong version, a
 swapped asset or an unsigned build would reach the scan. The replaced `forbidden-strings.yml` held this as forty lines of
 shell; every case here drives it with a stand-in downloader and a stand-in program runner, so no network and no `gh` is
 touched.

 @module
 */

import { mkdtemp, readFile, rm, writeFile, mkdir } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  archiveOf,
  archiveUrlOf,
  installScanner,
  versionOfCargoToml,
  type Download,
  type ProgramAnswer,
  type ProgramRequest,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The words the fixtures use

/**
 The repository the install fetches from, as `GITHUB_REPOSITORY` gives it.
 */
const REPOSITORY = 'Example/Repository';

/**
 The version a fixture manifest names.
 */
const VERSION = '1.2.3';

/**
 The version whose archive was signed before the organization transfer.
 */
const PRE_TRANSFER_VERSION = '0.5.0';

/**
 The path of the crate's manifest inside a fixture checkout.
 */
const MANIFEST_PATH = 'package/forbidden-strings/cli/Cargo.toml';

/**
 The status a program ends with when it carried its work through.
 */
const OK_STATUS = 0;

/**
 The status a program ends with when it failed.
 */
const FAILED_STATUS = 1;

/**
 The HTTP status a release serves for an asset it does not hold yet.
 */
const NOT_FOUND = 404;

/**
 The error message a call threw.

 @param work - Call expected to fail

 @returns The thrown value as text

 @throws When the call did not throw
 */
async function thrownMessageOf(work: () => Promise<unknown>,): Promise<string> {
  try {
    await work();
  }
  catch (error) {
    return String(error,);
  }
  throw new Error('the install was expected to fail, and did not',);
}

/**
 The HTTP status a release serves for an asset it holds.
 */
const OK = 200;

/**
 The HTTP status a release serves for a request it refuses.
 */
const FORBIDDEN = 403;

/**
 A manifest that names one version, as `cargo` writes it.
 */
function manifestOf({ version, }: { readonly version: string; },): string {
  return `[package]\nname = "forbidden-strings"\nversion = "${version}"\n`;
}

/**
 One fixture checkout and the runner's temporary folder beside it, removed when the case that holds it ends.

 `await using` calls the disposal below, so no case needs a `try`/`finally` and a case that throws still removes its
 folder.
 */
export type Checkout = {
  /**
   The checkout folder, holding the crate's manifest.
   */
  readonly cwd: string;
  /**
   The runner's temporary folder, where the archive and the program land.
   */
  readonly runnerTemp: string;
  /**
   Removes everything this checkout wrote, whichever way the case ended.
   */
  readonly [Symbol.dispose]: () => void;
};

/**
 A checkout in the runner's scratch folder, holding the crate's manifest.

 @param options - the version the manifest names, and the runner's temporary folder to create

 @returns the checkout's folder and the runner's temporary folder, and a function that removes both

 @example
 ```ts
 const checkout = await createCheckout({ version: '1.2.3' });
 ```
 */
async function createCheckout({
  version = VERSION,
}: {
  readonly version?: string;
},): Promise<Checkout> {
  /**
   The folder both the checkout and the runner's temporary folder live in, which one removal removes.
   */
  const root = await mkdtemp(join(scratchRoot(), 'forbidden-strings-install-',),);
  /**
   The checkout, which is the folder the install reads the manifest from.
   */
  const cwd = join(root, 'checkout',);
  /**
   The runner's temporary folder, which is where the archive and the program land.
   */
  const runnerTemp = join(root, 'runner-temp',);
  await mkdir(
    join(cwd, 'package/forbidden-strings/cli',),
    { recursive: true, },
  );
  await mkdir(
    runnerTemp,
    { recursive: true, },
  );
  await writeFile(
    join(cwd, MANIFEST_PATH,),
    manifestOf({ version, },),
  );
  return {
    cwd,
    runnerTemp,
    [Symbol.dispose]: function dispose() {
      // The disposal cannot wait for a removal, so the removal is started here and a case must not fail on its own
      // cleanup: the harness's scratch root is what removes anything this leaves.
      void rm(
        root,
        { recursive: true, force: true, },
      );
    },
  };
}

/**
 Writes the program a stand-in `tar` claims to have unpacked, so the install's own chmod and version read can run.

 The real archive holds the program at `<version folder>/forbidden-strings`, which `--strip-components=1` removes, and the
 install puts it in the folder it gave `-C`. A stand-in that answered without writing the file would fail the install at the
 chmod, which is the arm that proves a broken archive fails.

 @param request - the `tar` call the install made

 @example
 ```ts
 await writeUnpackedProgram({ file: 'tar', args: ['-xzf', archive, '-C', folder, member], cwd });
 ```
 */
async function writeUnpackedProgram(request: ProgramRequest,): Promise<void> {
  /**
   Where the install said the program should land.
   */
  const folderAt = request.args.indexOf('-C',);
  /**
   The folder the program is unpacked into.
   */
  const folder = request.args[folderAt + 1] ?? '';
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      'forbidden-strings',
    ),
    '#!/bin/sh\n',
  );
}

//endregion The words the fixtures use

//region Reading a version and naming a release

await describe({
  name: 'the scanner install',
  children: [
    describe({
      name: versionOfCargoToml.name,
      children: [
        it({
          name: 'reads the package version the manifest names, and refuses a manifest that names none or names it unquoted',
          fn: async () => {
            expect(versionOfCargoToml({ text: manifestOf({ version: VERSION, },), },),).toBe(VERSION,);
            /**
             A manifest whose version line carries no quotes, and one with no version line at all.
             */
            const unquoted = '[package]\nversion = 1.2.3\n';
            const absent = '[package]\nname = "forbidden-strings"\n';
            for (const text of [unquoted, absent,]) {
              /**
               What the read threw.
               */
              let caught: unknown;
              try {
                versionOfCargoToml({ text, },);
              }
              catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(Error,);
              expect((caught as Error).message,).toContain(MANIFEST_PATH,);
            }
          },
        },),
      ],
    },),
    describe({
      name: archiveOf.name,
      children: [
        it({
          name: 'names the tag, the archive and the member path `cargo-publish.yml` gives one version of this scanner',
          fn: async () => {
            expect(archiveOf({ version: VERSION, },),).toStrictEqual({
              archive: `forbidden-strings-${VERSION}-x86_64-unknown-linux-gnu.tar.gz`,
              member: `forbidden-strings-${VERSION}-x86_64-unknown-linux-gnu/forbidden-strings`,
              tag: `forbidden-strings-v${VERSION}`,
              version: VERSION,
            },);
          },
        },),
      ],
    },),
    describe({
      name: archiveUrlOf.name,
      children: [
        it({
          name: 'addresses the archive on the repository\'s own releases',
          fn: async () => {
            expect(archiveUrlOf({
              repository: REPOSITORY,
              release: archiveOf({ version: VERSION, },),
            },),).toBe(`https://github.com/${REPOSITORY}/releases/download/forbidden-strings-v${VERSION}/forbidden-strings-${VERSION}-x86_64-unknown-linux-gnu.tar.gz`,);
          },
        },),
      ],
    },),
    //region The whole install
    describe({
      name: installScanner.name,
      children: [
        it({
          name: 'fetches the version the checkout names, verifies its provenance, unpacks it onto PATH and prints the version it got',
          fn: async () => {
            /**
             The fixture checkout and the runner's temporary folder.
             */
            await using checkout = await createCheckout({},);
              /**
               The addresses the stand-in downloader was asked for.
               */
            const fetched: string[] = [];
              /**
               Every program the install started, in the order it started them.
               */
            const started: ProgramRequest[] = [];
              /**
               The folders it put on `PATH`.
               */
            const appended: string[] = [];
              /**
               The archive this install ended with.
               */
            const installed = await installScanner({
              repository: REPOSITORY,
              runnerTemp: checkout.runnerTemp,
              cwd: checkout.cwd,
              download: async function download(url,): Promise<Download> {
                fetched.push(url,);
                return {
                  status: OK,
                  bytes: new Uint8Array([1, 2, 3,],),
                };
              },
              run: async function standIn(request,): Promise<ProgramAnswer> {
                started.push(request,);
                if (request.file === 'tar') await writeUnpackedProgram(request,);
                return {
                  status: OK_STATUS,
                  stdout: '',
                };
              },
              runCaptured: async function standInCaptured(request,): Promise<ProgramAnswer> {
                started.push(request,);
                return {
                  status: OK_STATUS,
                  stdout: `forbidden-strings ${VERSION}\n`,
                };
              },
              appendPath: async function append(directory,) {
                appended.push(directory,);
              },
            },);
            expect(installed.version,).toBe(VERSION,);
            expect(fetched,).toStrictEqual([archiveUrlOf({
              repository: REPOSITORY,
              release: archiveOf({ version: VERSION, },),
            },),],);
              /**
               The names the install gave its programs, in the order it started them.
               */
            const names = started.map(function nameOf(request: ProgramRequest,): string {
              return request.file.split('/',)
                .at(-1,) ?? '';
            },);
            expect(names,).toStrictEqual(['gh', 'tar', 'forbidden-strings',],);
            expect(started[0]?.args,).toStrictEqual([
              'attestation',
              'verify',
              join(
                checkout.runnerTemp,
                installed.archive,
              ),
              '--repo',
              REPOSITORY,
            ],);
            expect(started[1]?.args,).toContain('--strip-components=1',);
            expect(started[2]?.args,).toStrictEqual(['--version',],);
            expect(appended,).toStrictEqual([join(
              checkout.runnerTemp,
              'forbidden-strings',
            ),],);
              // The archive the install wrote is the one it verified and unpacked.
            expect(await readFile(
              join(
                checkout.runnerTemp,
                installed.archive,
              ),
            ),).toStrictEqual(Buffer.from([1, 2, 3,],),);
          },
        },),
        it({
          name: 'falls back to the newest scanner release when the version the checkout names has no archive yet, and keeps the pre-transfer signing identity for that one version',
          fn: async () => {
            /**
             The fixture checkout, whose version has no archive.
             */
            await using checkout = await createCheckout({ version: '9.9.9', },);
              /**
               The newest release's own names, which the fallback list answers.
               */
            const newest = archiveOf({ version: PRE_TRANSFER_VERSION, },);
              /**
               The addresses the stand-in downloader was asked for.
               */
            const fetched: string[] = [];
              /**
               Every program the install started.
               */
            const started: ProgramRequest[] = [];
              /**
               What the install answered.
               */
            const installed = await installScanner({
              repository: REPOSITORY,
              runnerTemp: checkout.runnerTemp,
              cwd: checkout.cwd,
              download: async function download(url,): Promise<Download> {
                fetched.push(url,);
                return url.includes('forbidden-strings-v9.9.9',)
                  ? { status: NOT_FOUND, }
                  : {
                    status: OK,
                    bytes: new Uint8Array([1,],),
                  };
              },
              run: async function standIn(request,): Promise<ProgramAnswer> {
                started.push(request,);
                if (request.file === 'tar') await writeUnpackedProgram(request,);
                return request.file === 'gh'
                  ? {
                    status: OK_STATUS,
                    stdout: `${newest.tag}\n`,
                  }
                  : {
                    status: OK_STATUS,
                    stdout: '',
                  };
              },
              runCaptured: async function standInCaptured(request,): Promise<ProgramAnswer> {
                started.push(request,);
                return {
                  status: OK_STATUS,
                  stdout: '',
                };
              },
              appendPath: async function append() {
                  // The fallback case reads what was fetched and started, not where the program landed.
              },
            },);
            expect(installed.tag,).toBe(newest.tag,);
            expect(fetched,).toStrictEqual([
              archiveUrlOf({
                repository: REPOSITORY,
                release: archiveOf({ version: '9.9.9', },),
              },),
              archiveUrlOf({
                repository: REPOSITORY,
                release: newest,
              },),
            ],);
              /**
               The verification the pre-transfer version gets: its own signing workflow and bundle.
               */
            const verification = started.find(function isAttestation(request: ProgramRequest,): boolean {
              return (request.file === 'gh') && (request.args[0] === 'attestation');
            },);
            expect(verification?.args,).toContain('--signer-workflow',);
            expect(verification?.args,).toContain('--bundle',);
            expect(verification?.args,).toContain('Aquaticat/Monochromatic',);
          },
        },),
        it({
          name: 'ends the step when the release serves neither the version nor an error, when no scanner release exists, when the provenance is refused, and when the archive does not unpack',
          fn: async () => {
            /**
             The fixture checkout, whose version the release does not serve.
             */
            await using checkout = await createCheckout({},);
            /**
             One arm's own name and what it makes the install do.
             */
            const arms: readonly {
              readonly name: string;
              readonly download: (url: string,) => Promise<Download>;
              readonly run: (request: ProgramRequest,) => Promise<ProgramAnswer>
            }[] = [
              {
                name: 'the release refuses the request',
                download: async function refuse(): Promise<Download> {
                  return { status: FORBIDDEN, };
                },
                run: async function never(): Promise<ProgramAnswer> {
                  return {
                    status: OK_STATUS,
                    stdout: '',
                  };
                },
              },
              {
                name: 'no scanner release exists',
                download: async function missing(): Promise<Download> {
                  return { status: NOT_FOUND, };
                },
                run: async function noTag(): Promise<ProgramAnswer> {
                  return {
                    status: OK_STATUS,
                    stdout: '\n',
                  };
                },
              },
              {
                name: 'the provenance is refused',
                download: async function serves(): Promise<Download> {
                  return {
                    status: OK,
                    bytes: new Uint8Array([1,],),
                  };
                },
                run: async function refusesAttestation(request,): Promise<ProgramAnswer> {
                  return request.file === 'gh'
                    ? {
                      status: FAILED_STATUS,
                      stdout: '',
                    }
                    : {
                      status: OK_STATUS,
                      stdout: '',
                    };
                },
              },
              {
                name: 'the archive does not unpack',
                download: async function serves(): Promise<Download> {
                  return {
                    status: OK,
                    bytes: new Uint8Array([1,],),
                  };
                },
                run: async function refusesTar(request,): Promise<ProgramAnswer> {
                  return request.file === 'tar'
                    ? {
                      status: FAILED_STATUS,
                      stdout: '',
                    }
                    : {
                      status: OK_STATUS,
                      stdout: '',
                    };
                },
              },
            ];
            for (const arm of arms) {
                /**
                 What the install threw, or nothing when it did not.
                 */
              let caught: unknown;
              try {
                /* oxlint-disable-next-line eslint/no-await-in-loop -- every arm installs into the one shared fixture checkout, so each finishes before the next changes it. */
                await installScanner({
                  repository: REPOSITORY,
                  runnerTemp: checkout.runnerTemp,
                  cwd: checkout.cwd,
                  download: arm.download,
                  run: arm.run,
                  runCaptured: arm.run,
                  appendPath: async function append() {
                      // These arms end before anything is put on PATH.
                  },
                },);
              }
              catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(Error,);
              expect((caught as { status?: number }).status,).toBe(FAILED_STATUS,);
            }
          },
        },),
        it({
          name: 'ends the step naming the download when the first download is refused or a fallback download throws',
          fn: async () => {
            /**
             The fixture checkout.
             */
            await using checkout = await createCheckout({},);
            /**
             The archive this checkout names.
             */
            const named = archiveOf({ version: VERSION, },);
            /**
             The refusal's message.
             */
            const firstMessage = await thrownMessageOf(async function refusesDownload(): Promise<unknown> {
              return await installScanner({
                repository: REPOSITORY,
                runnerTemp: checkout.runnerTemp,
                cwd: checkout.cwd,
                download: async function refuses(): Promise<Download> {
                  throw new Error('network down',);
                },
                run: async function never(): Promise<ProgramAnswer> {
                  return {
                    status: OK_STATUS,
                    stdout: '',
                  };
                },
                runCaptured: async function never(): Promise<ProgramAnswer> {
                  return {
                    status: OK_STATUS,
                    stdout: '',
                  };
                },
                appendPath: async function append() {
                  // The step ends before anything is put on PATH.
                },
              },);
            },);
            expect(firstMessage,).toContain(`Downloading ${named.archive} from ${REPOSITORY} failed`,);
            /**
             A fallback release whose download throws after the checkout's version answered 404.
             */
            const fallback = archiveOf({ version: VERSION, },);
            /**
             How often the download was called.
             */
            const downloads = { count: 0, };
            /**
             The fallback download's message.
             */
            const fallbackMessage = await thrownMessageOf(async function failsFallback(): Promise<unknown> {
              return await installScanner({
                repository: REPOSITORY,
                runnerTemp: checkout.runnerTemp,
                cwd: checkout.cwd,
                download: async function download(): Promise<Download> {
                  downloads.count += 1;
                  if (downloads.count === 1) return { status: NOT_FOUND, };
                  throw new Error('fallback network down',);
                },
                run: async function list(request,): Promise<ProgramAnswer> {
                  return request.file === 'gh'
                    ? {
                      status: OK_STATUS,
                      stdout: `${fallback.tag}\n`,
                    }
                    : {
                      status: OK_STATUS,
                      stdout: '',
                    };
                },
                runCaptured: async function never(): Promise<ProgramAnswer> {
                  return {
                    status: OK_STATUS,
                    stdout: '',
                  };
                },
                appendPath: async function append() {
                  // The step ends before anything is put on PATH.
                },
              },);
            },);
            expect(fallbackMessage,).toContain(`Downloading ${fallback.archive} from ${REPOSITORY} failed`,);
          },
        },),
        it({
          name: 'ends the step when the scanner does not answer its version, so an archive that unpacks to nothing usable fails',
          fn: async () => {
            /**
             The fixture checkout.
             */
            await using checkout = await createCheckout({},);
              /**
               What the install threw.
               */
            let caught: unknown;
            try {
              await installScanner({
                repository: REPOSITORY,
                runnerTemp: checkout.runnerTemp,
                cwd: checkout.cwd,
                download: async function serves(): Promise<Download> {
                  return {
                    status: OK,
                    bytes: new Uint8Array([1,],),
                  };
                },
                run: async function standIn(request,): Promise<ProgramAnswer> {
                  if (request.file === 'tar') await writeUnpackedProgram(request,);
                  return {
                    status: OK_STATUS,
                    stdout: '',
                  };
                },
                runCaptured: async function refuses(): Promise<ProgramAnswer> {
                  return {
                    status: FAILED_STATUS,
                    stdout: '',
                  };
                },
                appendPath: async function append() {
                    // The step ends before the folder matters.
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as { status?: number }).status,).toBe(FAILED_STATUS,);
          },
        },),
      ],
    },),
    //endregion The whole install
  ],
},);
