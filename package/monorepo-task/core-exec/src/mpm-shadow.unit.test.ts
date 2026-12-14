import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';
import {
  spawnSync,
} from 'node:child_process';
import {
  chmodSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  rmSync,
  symlinkSync,
  utimesSync,
  writeFileSync,
} from 'node:fs';
import { rename, } from 'node:fs/promises';
import { createServer, } from 'node:http';
import { join, } from 'node:path';

import {
  checkVersionName,
  ChromapmLockError,
  compareVersions,
  CURRENT_LINK_NAME,
  findProgramUnder,
  hostLockPlatformId,
  isFinishedVersion,
  LAYOUTS,
  LEGACY_LAYOUT,
  LEGACY_LOCK_FILE_NAME,
  LEGACY_PLAN_FILE_NAME,
  LEGACY_PROGRAM_NAME,
  LEGACY_TOOLCHAIN_BIN_LINK,
  layoutsPresentIn,
  LOCK_FILE_NAME,
  lockFilePath,
  lockPlatformId,
  olderLockNote,
  parseVersionOutput,
  PLAN_FILE_NAME,
  PRIMARY_LAYOUT,
  PROGRAM_NAME,
  publishStaged,
  readLockedChromapm,
  sha256Hex,
  STALE_LEFTOVER_AGE_MS,
  TOOLCHAIN_BIN_LINK,
  type ToolchainLayout,
  toolchainRootOf,
  toolchainRootsOf,
  upgradeCommandOf,
  versionOf,
} from '../dist/final/node/testing-chromapm.mjs';

//region Fixtures: stand-in programs, a release archive, a registry that serves it

/**
 This package's directory, where fixtures go under `dist/temp/test`.
 */
const PACKAGE_DIRECTORY = join(import.meta.dirname, '..',);

/**
 The command-line entry, run from source as the root tasks do when nothing is built.
 */
const ENTRY = join(PACKAGE_DIRECTORY, 'src', 'mpm-shadow.ts',);

/**
 The version the lock names in most tests, and the one a stale copy reports.
 */
const LOCKED_VERSION = '0.2.2';
const STALE_VERSION = '0.2.0';

/**
 A version newer than the lock's, which a copy that runs anyway reports.
 */
const NEWER_VERSION = '0.2.3';

/**
 This machine's id in the lock, so that the fixture's row is the one the entry looks up.
 */
const PLATFORM_ID = await hostLockPlatformId();

/**
 Every Linux platform id the lock carries a row for. The tool's row is Linux-only, and its plan writes these four.
 */
const LINUX_PLATFORM_IDS: readonly string[] = [
  'linux-x64',
  'linux-arm64',
  'linux-x64-musl',
  'linux-arm64-musl',
];

/**
 A stand-in copy of the tool of a version: `--version` prints its banner, anything else says which copy ran and exits with
 `STUB_EXIT` (0 by default).

 @param programName - The name the banner begins with, as a real copy's does

 @param version - Version the stand-in reports

 @returns Source of a POSIX shell script

 @example
 ```ts
 writeFileSync(path, lockedStub({ programName: PROGRAM_NAME, version: '0.2.2', },),);
 ```
 */
function lockedStub(
  {
    programName,
    version,
  }: {
    readonly programName: string;
    readonly version: string;
  },
): string {
  return `#!/bin/sh\nif [ "$1" = "--version" ]; then echo "${programName} ${version}"; exit 0; fi\n`
    + `echo "locked ${version} ran: $*"\nexit "\${STUB_EXIT:-0}"\n`;
}

/**
 What a stale copy does with this repository's plan and lock: it reports its version and refuses everything else.

 The refusal line is the one `mpm-shadow` 0.2.0 prints, recorded at
 `doc/troubleshooting/mpm-shadow-0-2-0-rejects-the-tagprefix-plan-field-in-an-existing-checkout.md` line 14; the stand-in only
 has to refuse, so a rejected field's name may be the old one.

 @param programName - The name the banner begins with

 @returns Source of a POSIX shell script

 @example
 ```ts
 writeExecutable({ path: stale, content: staleStub(PROGRAM_NAME,), },);
 ```
 */
function staleStub(programName: string,): string {
  return `#!/bin/sh\nif [ "$1" = "--version" ]; then echo "${programName} ${STALE_VERSION}"; exit 0; fi\n`
    + 'echo "error: tools.mpm-shadow.options.tagPrefix is not a known field" >&2\nexit 2\n';
}

/**
 A stand-in copy placed on `PATH`, which reports `PATH_STUB_VERSION` (0.0.1 by default) and must run only where the test
 expects a copy from `PATH`.

 @param programName - The name the banner begins with, which is also the name the file has

 @returns Source of a POSIX shell script

 @example
 ```ts
 writeExecutable({ path: join(pathDirectory, PROGRAM_NAME,), content: pathStub(PROGRAM_NAME,), },);
 ```
 */
function pathStub(programName: string,): string {
  return `#!/bin/sh\nversion="$PATH_STUB_VERSION"\n[ -n "$version" ] || version=0.0.1\n`
    + `if [ "$1" = "--version" ]; then echo "${programName} $version"; exit 0; fi\n`
    + 'echo "ran from PATH: $*"\nexit 99\n';
}

/**
 The older-lock note the entry prints for a copy that runs newer than the lock, spelled as a reader sees it: the version
 pair, the lock file it compared, and the command that moves that lock.

 @param root - Repository root whose lock was compared

 @param layout - The era whose lock file that tree holds

 @param toolId - The id the fixture's lock holds the row under

 @param usedVersion - The version of the copy that runs

 @returns The note's text

 @example
 ```ts
 expect(run.stderr,).toContain(noteNaming({ root, layout, toolId, usedVersion: '0.2.3', },),);
 ```
 */
function noteNaming(
  {
    root,
    layout,
    toolId,
    usedVersion,
  }: {
    readonly root: string;
    readonly layout: ToolchainLayout;
    readonly toolId: string;
    readonly usedVersion: string;
  },
): string {
  return olderLockNote({
    lockFile: lockFilePath({
      root,
      layout,
    },),
    lockedVersion: LOCKED_VERSION,
    usedVersion,
    toolId,
  },);
}

/**
 Writes an executable file, making its folder first.

 @param path - File to write

 @param content - Its content

 @example
 ```ts
 writeExecutable({ path: '/x/y/chromapm', content: lockedStub({ programName: PROGRAM_NAME, version: '0.2.2', },), },);
 ```
 */
function writeExecutable(
  {
    path,
    content,
  }: {
    readonly path: string;
    readonly content: string;
  },
): void {
  mkdirSync(join(path, '..',), { recursive: true, },);
  writeFileSync(path, content,);
  chmodSync(path, 0o755,);
}

/**
 A stand-in release archive, normally one top folder holding the program. The flat and occupied layouts exercise the entry
 point at the version folder's root.

 The top folder keeps the archive stem the releases use (`monochromatic-mpm-shadow-<version>-<target>`), which does not
 change with the rename: only the member inside does.

 @param directory - Scratch folder to build in

 @param version - Version the stand-in inside reports

 @param programName - The archive member's name, which the stand-in's banner also begins with

 @param layout - Where to put the program relative to the archive root

 @returns The archive's bytes

 @example
 ```ts
 const bytes = buildArchive({ directory, version: '0.2.2', programName: PROGRAM_NAME, },);
 ```
 */
function buildArchive(
  {
    directory,
    version,
    programName,
    layout = 'release',
  }: {
    readonly directory: string;
    readonly version: string;
    readonly programName: string;
    readonly layout?: 'release' | 'flat' | 'occupied';
  },
): Uint8Array {
  /**
   Name of the top folder, as in `monochromatic-mpm-shadow-<version>-<target>.tar.gz`.
   */
  const top = `monochromatic-mpm-shadow-${version}-test`;
  const member = layout === 'release' ? top : programName;
  const program = layout === 'flat' ? member : join(member, programName,);
  writeExecutable({
    path: join(
      directory,
      'pkg',
      program,
    ),
    content: lockedStub({
      programName,
      version,
    },),
  },);
  /**
   Where the archive goes.
   */
  const archive = join(directory, `${top}.tar.gz`,);
  /**
   The `tar` run.
   */
  const made = spawnSync('tar', [
    '--create',
    '--gzip',
    '--file',
    archive,
    '--directory',
    join(directory, 'pkg',),
    member,
  ],);
  expect(made.status,).toBe(0,);
  return new Uint8Array(readFileSync(archive,),);
}

/**
 A fixture directory that removes itself.

 @example
 ```ts
 using fixture = makeDirectory();
 ```
 */
type Directory = {
  readonly path: string;
  readonly [Symbol.dispose]: () => void;
};

/**
 Makes a fresh directory below this package's `dist/temp/test`.

 @returns The directory, removed by `using`

 @example
 ```ts
 using directory = makeDirectory();
 ```
 */
function makeDirectory(): Directory {
  /**
   Unique path.
   */
  const path = join(
    PACKAGE_DIRECTORY,
    'dist',
    'temp',
    'test',
    `toolchain-bootstrap-${Date.now()}-${Math.random().toString(36,).slice(2, 8,)}`,
  );
  mkdirSync(path, { recursive: true, },);
  return {
    path,
    [Symbol.dispose]() {
      rmSync(path, { recursive: true, force: true, },);
    },
  };
}

/**
 A local registry that serves one body and counts the requests it got.

 @example
 ```ts
 await using served = await serve(bytes,);
 ```
 */
type Served = {
  readonly url: string;
  readonly requests: readonly string[];
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Starts a server on a free local port that answers every request with the same bytes.

 @param body - What to serve

 @returns The address, the request log and the means to stop it

 @example
 ```ts
 await using served = await serve(new Uint8Array(),);
 ```
 */
async function serve(body: Uint8Array,): Promise<Served> {
  /**
   Paths requested so far.
   */
  const requests: string[] = [];
  /**
   The server.
   */
  const server = createServer(function handle(request, response,) {
    requests.push(request.url ?? '',);
    response.writeHead(200, { 'content-type': 'application/gzip', },);
    response.end(body,);
  },);
  await new Promise<void>(function listening(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
  /**
   Where it listens.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the test server has no port',);
  return {
    url: `http://127.0.0.1:${String(address.port,)}/chromapm.tar.gz`,
    requests,
    async [Symbol.asyncDispose]() {
      server.closeAllConnections();
      await new Promise<void>(function closed(resolve,) {
        server.close(function done() {
          resolve();
        },);
      },);
    },
  };
}

/**
 Options of {@link makeRepository}.

 @example
 ```ts
 const options: RepositoryOptions = { url: 'http://127.0.0.1:1/a', sha256: 'ab', row: true, staleLink: true, };
 ```
 */
type RepositoryOptions = {
  /**
   Archive address recorded in the lock's row
   */
  readonly url: string;
  /**
   SHA-256 recorded in the lock's row
   */
  readonly sha256: string;
  /**
   Whether the lock has a row for this machine's platform
   */
  readonly row: boolean;
  /**
   Whether the tree's exposure link is a link to the stale stand-in
   */
  readonly staleLink: boolean;
  /**
   The era whose plan and lock files the tree holds; a primary tree by default
   */
  readonly layout?: ToolchainLayout;
  /**
   The id the lock holds the row under; the layout's own name by default
   */
  readonly toolId?: string;
  /**
   The names `PATH` offers; the layout's own program name by default
   */
  readonly pathNames?: readonly string[];
  /**
   Whether the plan file beside the lock is written too
   */
  readonly plan?: boolean;
};

/**
 What {@link makeRepository} built.

 @example
 ```ts
 const { root, toolDirectory, } = makeRepository({ directory, options, },);
 ```
 */
type Repository = {
  readonly root: string;
  readonly pathDirectory: string;
  readonly dataHome: string;
  readonly layout: ToolchainLayout;
  readonly toolId: string;
  readonly toolDirectory: string;
  readonly chromapmToolDirectory: string;
  readonly legacyToolDirectory: string;
  readonly globalToolDirectory: string;
};

/**
 Makes a repository root with a lock that names `LOCKED_VERSION`, optionally a stale exposure link, a data home that holds
 the toolchain roots, and a `PATH` folder holding stand-ins for the names the options give.

 Only the lock is written unless `plan` asks for the plan: a checkout starts from the lock alone, and the plan it belongs to
 is named from that lock's era.

 @param directory - Scratch folder to build in

 @param options - What the lock records and what the tree holds

 @returns The root, the `PATH` folder, the data home, the store folders and the era

 @example
 ```ts
 const { root, pathDirectory, dataHome, toolDirectory, } = makeRepository({ directory, options, },);
 ```
 */
function makeRepository(
  {
    directory,
    options,
  }: {
    readonly directory: string;
    readonly options: RepositoryOptions;
  },
): Repository {
  /**
   The era the tree holds.
   */
  const layout = options.layout ?? PRIMARY_LAYOUT;
  /**
   The id its lock holds this tool's row under.
   */
  const toolId = options.toolId ?? layout.programName;
  /**
   The root.
   */
  const root = join(directory, 'repository',);
  mkdirSync(root, { recursive: true, },);
  /**
   Lock content: the platform's row, or none.
   */
  const artifacts = options.row ? { [PLATFORM_ID]: {
    url: options.url,
    sha256: options.sha256,
  }, } : {};
  writeFileSync(
    join(
      root,
      layout.lockFileName,
    ),
    JSON.stringify({ tools: { [toolId]: {
      version: LOCKED_VERSION,
      artifacts,
    }, }, },),
  );
  if (options.plan === true)
    writeFileSync(
      join(
        root,
        layout.planFileName,
      ),
      '{"schemaVersion":1,"tools":{}}',
    );
  if (options.staleLink) {
    mkdirSync(join(root, '.cache', 'toolchain-bin',), { recursive: true, },);
    /**
     The stale copy, which the tree's exposure link points at.
     */
    const stale = join(
      directory,
      'cargo-bin',
      layout.programName,
    );
    writeExecutable({
      path: stale,
      content: staleStub(layout.programName,),
    },);
    symlinkSync(stale, join(
      root,
      layout.programLink,
    ),);
  }
  /**
   The folder `PATH` starts with.
   */
  const pathDirectory = join(directory, 'path-bin',);
  for (const name of options.pathNames ?? [layout.programName,])
    writeExecutable({
      path: join(
        pathDirectory,
        name,
      ),
      content: pathStub(name,),
    },);
  /**
   The data home, whose `monochromatic-dev/toolchain` is the toolchain root the entry installs into.
   */
  const dataHome = join(directory, 'data',);
  /**
   The two roots, and the store folder each era's installs sit in.
   */
  const repositoryRoot = toolchainRootOf({ XDG_DATA_HOME: dataHome, },);
  const globalRoot = toolchainRootsOf({ XDG_DATA_HOME: dataHome, },)[1] ?? '';
  return {
    root,
    pathDirectory,
    dataHome,
    layout,
    toolId,
    toolDirectory: join(repositoryRoot, layout.toolDirectoryName,),
    chromapmToolDirectory: join(repositoryRoot, PRIMARY_LAYOUT.toolDirectoryName,),
    legacyToolDirectory: join(repositoryRoot, LEGACY_LAYOUT.toolDirectoryName,),
    globalToolDirectory: join(globalRoot, layout.toolDirectoryName,),
  };
}

/**
 Puts a version folder of the tool into a store: the stand-in program inside a top folder, and the era's completion marker
 when the install counts as finished.

 @param toolDirectory - A store folder of a toolchain root

 @param name - Name of the version folder

 @param prints - Version the program inside reports

 @param finished - Whether the era's completion marker is written

 @param layout - The era whose program name and marker the folder is written with

 @example
 ```ts
 installFolder({ toolDirectory, name: '0.2.3', prints: '0.2.3', finished: true, layout: PRIMARY_LAYOUT, },);
 ```
 */
function installFolder(
  {
    toolDirectory,
    name,
    prints,
    finished,
    layout,
  }: {
    readonly toolDirectory: string;
    readonly name: string;
    readonly prints: string;
    readonly finished: boolean;
    readonly layout: ToolchainLayout;
  },
): void {
  writeExecutable({
    path: join(
      toolDirectory,
      name,
      'pkg',
      layout.programName,
    ),
    content: lockedStub({
      programName: layout.programName,
      version: prints,
    },),
  },);
  if (finished)
    writeFileSync(
      join(
        toolDirectory,
        name,
        layout.writeMarker,
      ),
      `${layout.programName} ${name}\n`,
    );
}

/**
 What running the entry gave.

 @example
 ```ts
 const run: EntryRun = { exitCode: 0, stdout: '', stderr: '', };
 ```
 */
type EntryRun = {
  readonly exitCode: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Runs the entry in a repository root with the given arguments.

 @param root - Repository root, used as the working directory

 @param pathDirectory - Folder placed first on `PATH`

 @param dataHome - Folder used as `XDG_DATA_HOME`

 @param args - Arguments after the entry

 @param environment - Extra environment variables

 @returns Exit status and both output streams

 @example
 ```ts
 const run = await runEntry({ root, pathDirectory, dataHome, args: ['install',], environment: {}, },);
 ```
 */
async function runEntry(
  {
    root,
    pathDirectory,
    dataHome,
    args,
    environment,
  }: {
    readonly root: string;
    readonly pathDirectory: string;
    readonly dataHome: string;
    readonly args: readonly string[];
    readonly environment: Readonly<Record<string, string>>;
  },
): Promise<EntryRun> {
  try {
    const result = await spawn(process.execPath, [ENTRY, ...args,], {
      cwd: root,
      env: {
        PATH: `${pathDirectory}:/usr/bin:/bin`,
        XDG_DATA_HOME: dataHome,
        ...environment,
      },
    },);
    return {
      exitCode: 0,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  }
  catch (error) {
    if (!(error instanceof SubprocessError))
      throw error;
    return {
      exitCode: error.exitCode ?? (-1),
      stdout: error.stdout,
      stderr: error.stderr,
    };
  }
}

/**
 What a fetching run needs: the archive of the locked version served locally, and a repository whose lock records it.

 @param directory - Scratch folder

 @param staleLink - Whether the exposure link is the stale stand-in

 @param layout - The era the tree holds

 @param toolId - The id its lock holds the row under

 @returns The server, the repository pieces and the archive's bytes

 @example
 ```ts
 const world = await fetchingWorld({ directory: directory.path, staleLink: true, },);
 ```
 */
async function fetchingWorld(
  {
    directory,
    staleLink,
    layout = PRIMARY_LAYOUT,
    toolId = layout.programName,
  }: {
    readonly directory: string;
    readonly staleLink: boolean;
    readonly layout?: ToolchainLayout;
    readonly toolId?: string;
  },
) {
  /**
   The archive of the locked version, whose member is named after the era's program.
   */
  const bytes = buildArchive({
    directory,
    version: LOCKED_VERSION,
    programName: layout.programName,
  },);
  const served = await serve(bytes,);
  return {
    served,
    bytes,
    async [Symbol.asyncDispose]() {
      await served[Symbol.asyncDispose]();
    },
    ...makeRepository({
      directory,
      options: {
        url: served.url,
        sha256: sha256Hex(bytes,),
        row: true,
        staleLink,
        layout,
        toolId,
      },
    },),
  };
}

//endregion Fixtures: stand-in programs, a release archive, a registry that serves it

await describe({
  name: '',
  children: [
    //region The names: each era, and which pair a folder holds

    describe({
      name: layoutsPresentIn.name,
      children: [
        it({
          name: 'reads a folder holding chromapm.lock.json as a primary tree, whose plan is chromapm.plan.jsonc',
          fn: async () => {
            using directory = makeDirectory();
            writeFileSync(join(directory.path, LOCK_FILE_NAME,), '{}',);

            const [layout,] = await layoutsPresentIn(directory.path,);
            expect(layout,).toBe(PRIMARY_LAYOUT,);
            expect(layout?.planFileName,).toBe(PLAN_FILE_NAME,);
            expect(layout?.toolDirectoryName,).toBe(PRIMARY_LAYOUT.toolDirectoryName,);
            expect(layout?.programLink,).toBe(TOOLCHAIN_BIN_LINK,);
          },
        },),
        it({
          name: 'reads a folder holding only toolchain.lock.json as a tree of the era before the rename',
          fn: async () => {
            using directory = makeDirectory();
            writeFileSync(join(directory.path, LEGACY_LOCK_FILE_NAME,), '{}',);

            const [layout,] = await layoutsPresentIn(directory.path,);
            expect(layout,).toBe(LEGACY_LAYOUT,);
            expect(layout?.planFileName,).toBe(LEGACY_PLAN_FILE_NAME,);
            expect(layout?.toolDirectoryName,).toBe(LEGACY_LAYOUT.toolDirectoryName,);
            expect(layout?.programLink,).toBe(LEGACY_TOOLCHAIN_BIN_LINK,);
          },
        },),
        it({
          name: 'lists both eras when a folder holds both locks, the primary one first, which a caller takes',
          fn: async () => {
            using directory = makeDirectory();
            writeFileSync(join(directory.path, LEGACY_LOCK_FILE_NAME,), '{}',);
            writeFileSync(join(directory.path, LOCK_FILE_NAME,), '{}',);

            expect(await layoutsPresentIn(directory.path,),).toEqual([PRIMARY_LAYOUT, LEGACY_LAYOUT,],);
            expect(LAYOUTS,).toEqual([PRIMARY_LAYOUT, LEGACY_LAYOUT,],);
          },
        },),
        it({
          name: 'answers no layout for a folder holding neither lock',
          fn: async () => {
            using directory = makeDirectory();
            expect(await layoutsPresentIn(directory.path,),).toEqual([],);
          },
        },),
      ],
    },),
    it({
      name: 'names each era\'s program, lock id, store folder and completion marker, and nothing of the other era',
      fn: async () => {
        expect(PROGRAM_NAME,).toBe('chromapm',);
        expect(LEGACY_PROGRAM_NAME,).toBe('mpm-shadow',);
        // Only the era's own id: a chromapm lock holding the old spelling is a lock this tree does not read.
        expect(PRIMARY_LAYOUT.toolIds,).toEqual([PROGRAM_NAME,],);
        expect(LEGACY_LAYOUT.toolIds,).toEqual([
          LEGACY_PROGRAM_NAME,
          'cargo:monochromatic-mpm-shadow',
        ],);
        // A chromapm install writes its own marker and reads the one the installer before the rename finished.
        expect(PRIMARY_LAYOUT.writeMarker,).toBe('.chromapm-installed',);
        expect(PRIMARY_LAYOUT.readMarkers,).toEqual(['.chromapm-installed', '.mpm-shadow-installed',],);
        // The old era writes and reads only its own.
        expect(LEGACY_LAYOUT.writeMarker,).toBe('.mpm-shadow-installed',);
        expect(LEGACY_LAYOUT.readMarkers,).toEqual(['.mpm-shadow-installed',],);
        expect(upgradeCommandOf(PROGRAM_NAME,),).toBe('mise run toolchain:update chromapm',);
        expect(upgradeCommandOf(LEGACY_PROGRAM_NAME,),).toBe('mise run toolchain:update mpm-shadow',);
      },
    },),

    //endregion The names: each era, and which pair a folder holds

    //region The program in a folder

    describe({
      name: findProgramUnder.name,
      children: [
        it({
          name: 'finds the tree\'s own program, and answers nothing for the other era\'s name',
          fn: async () => {
            using directory = makeDirectory();
            writeExecutable({
              path: join(
                directory.path,
                LEGACY_PROGRAM_NAME,
              ),
              content: lockedStub({
                programName: LEGACY_PROGRAM_NAME,
                version: LOCKED_VERSION,
              },),
            },);
            expect(await findProgramUnder({
              directory: directory.path,
              depth: 3,
              programName: PROGRAM_NAME,
            },),).toBe('',);

            writeExecutable({
              path: join(
                directory.path,
                PROGRAM_NAME,
              ),
              content: lockedStub({
                programName: PROGRAM_NAME,
                version: LOCKED_VERSION,
              },),
            },);
            expect(await findProgramUnder({
              directory: directory.path,
              depth: 3,
              programName: PROGRAM_NAME,
            },),).toBe(join(
              directory.path,
              PROGRAM_NAME,
            ),);
          },
        },),
        it({
          name: 'looks into the folders below, and answers an empty path when the name is not there',
          fn: async () => {
            using directory = makeDirectory();
            expect(await findProgramUnder({
              directory: directory.path,
              depth: 3,
              programName: PROGRAM_NAME,
            },),).toBe('',);

            writeExecutable({
              path: join(
                directory.path,
                'top',
                PROGRAM_NAME,
              ),
              content: lockedStub({
                programName: PROGRAM_NAME,
                version: LOCKED_VERSION,
              },),
            },);
            expect(await findProgramUnder({
              directory: directory.path,
              depth: 3,
              programName: PROGRAM_NAME,
            },),).toBe(join(
              directory.path,
              'top',
              PROGRAM_NAME,
            ),);
          },
        },),
      ],
    },),
    describe({
      name: isFinishedVersion.name,
      children: [
        it({
          name: 'counts each marker its era reads as finished, and needs the program beside it',
          fn: async () => {
            using directory = makeDirectory();
            // A chromapm install reads its own marker and the one the installer before the rename finished.
            /**
             A finished folder of this era for each marker, named after the marker so two cases never collide.
             */
            const marked = PRIMARY_LAYOUT.readMarkers.map(function folderOf(marker,) {
              /**
               The folder for this marker.
               */
              const folder = join(
                directory.path,
                marker.slice(1,),
              );
              writeExecutable({
                path: join(folder, PROGRAM_NAME,),
                content: lockedStub({
                  programName: PROGRAM_NAME,
                  version: LOCKED_VERSION,
                },),
              },);
              writeFileSync(join(folder, marker,), `${PROGRAM_NAME} ${LOCKED_VERSION}\n`,);
              return folder;
            },);
            /**
             What each folder answered.
             */
            const answers = await Promise.all(marked.map(function asked(folder,) {
              return isFinishedVersion({
                versionDirectory: folder,
                layout: PRIMARY_LAYOUT,
              },);
            },),);
            expect(answers,).toEqual(PRIMARY_LAYOUT.readMarkers.map(function counted() {
              return true;
            },),);

            /**
             The old era's store: only its own marker counts, so a folder a chromapm installer finished is not one.
             */
            const oldEra = join(
              directory.path,
              'old-era',
            );
            writeExecutable({
              path: join(oldEra, LEGACY_PROGRAM_NAME,),
              content: lockedStub({
                programName: LEGACY_PROGRAM_NAME,
                version: LOCKED_VERSION,
              },),
            },);
            writeFileSync(join(oldEra, '.chromapm-installed',), `chromapm ${LOCKED_VERSION}\n`,);
            expect(await isFinishedVersion({
              versionDirectory: oldEra,
              layout: LEGACY_LAYOUT,
            },),).toBe(false,);
            writeFileSync(join(oldEra, LEGACY_LAYOUT.writeMarker,), `${LEGACY_PROGRAM_NAME} ${LOCKED_VERSION}\n`,);
            expect(await isFinishedVersion({
              versionDirectory: oldEra,
              layout: LEGACY_LAYOUT,
            },),).toBe(true,);

            /**
             A folder with the marker but no program.
             */
            const bare = join(directory.path, 'bare',);
            mkdirSync(bare, { recursive: true, },);
            writeFileSync(join(bare, PRIMARY_LAYOUT.writeMarker,), 'chromapm 0.2.2\n',);
            expect(await isFinishedVersion({
              versionDirectory: bare,
              layout: PRIMARY_LAYOUT,
            },),).toBe(false,);
            expect(await isFinishedVersion({
              versionDirectory: join(directory.path, 'absent',),
              layout: PRIMARY_LAYOUT,
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion The program in a folder

    //region The lock: platform ids, the tool's row and its version

    describe({
      name: lockPlatformId.name,
      children: [
        it({
          name: 'names the four Linux platforms by architecture, with -musl only for musl',
          fn: async () => {
            expect(LINUX_PLATFORM_IDS,).toEqual([
              lockPlatformId({
                platform: 'linux',
                arch: 'x64',
                musl: false,
              },),
              lockPlatformId({
                platform: 'linux',
                arch: 'arm64',
                musl: false,
              },),
              lockPlatformId({
                platform: 'linux',
                arch: 'x64',
                musl: true,
              },),
              lockPlatformId({
                platform: 'linux',
                arch: 'arm64',
                musl: true,
              },),
            ],);
          },
        },),
        it({
          name: 'names macOS and Windows machines and ignores musl there',
          fn: async () => {
            expect(lockPlatformId({
              platform: 'darwin',
              arch: 'arm64',
              musl: false,
            },),).toBe('macos-arm64',);
            expect(lockPlatformId({
              platform: 'win32',
              arch: 'x64',
              musl: true,
            },),).toBe('windows-x64',);
          },
        },),
      ],
    },),
    describe({
      name: parseVersionOutput.name,
      children: [
        it({
          name: 'reads the version from the first line of the tree\'s own banner, and refuses any other program',
          fn: async () => {
            /**
             What this tree's program prints for the locked version.
             */
            const own = {
              output: `${PROGRAM_NAME} ${LOCKED_VERSION}\n`,
              programName: PROGRAM_NAME,
            };
            expect(parseVersionOutput(own,),).toBe(LOCKED_VERSION,);
            expect(parseVersionOutput({
              output: `${PROGRAM_NAME} ${LOCKED_VERSION}\nextra line\n`,
              programName: PROGRAM_NAME,
            },),).toBe(LOCKED_VERSION,);
            // The other era's banner is not this tree's program, whatever version it prints.
            expect(parseVersionOutput({
              output: `${LEGACY_PROGRAM_NAME} ${LOCKED_VERSION}\n`,
              programName: PROGRAM_NAME,
            },),).toBe('',);
            expect(parseVersionOutput({
              output: 'mpm 8.2.0',
              programName: PROGRAM_NAME,
            },),).toBe('',);
            expect(parseVersionOutput({
              output: PROGRAM_NAME,
              programName: PROGRAM_NAME,
            },),).toBe('',);
            expect(parseVersionOutput({
              output: `${PROGRAM_NAME} ${LOCKED_VERSION} beta`,
              programName: PROGRAM_NAME,
            },),).toBe('',);
            expect(parseVersionOutput({
              output: '',
              programName: PROGRAM_NAME,
            },),).toBe('',);
          },
        },),
      ],
    },),
    describe({
      name: readLockedChromapm.name,
      children: [
        it({
          name: 'returns the version and the lowercase row of the platform for the primary id',
          fn: async () => {
            /**
             The locked row.
             */
            const locked = readLockedChromapm({
              lockText: JSON.stringify({
                tools: { chromapm: {
                  version: '0.2.1',
                  artifacts: { 'linux-x64': {
                    url: 'https://x.invalid/a',
                    sha256: 'ABCD',
                  }, },
                }, },
              },),
              lockFileName: LOCK_FILE_NAME,
              toolIds: PRIMARY_LAYOUT.toolIds,
              platformId: 'linux-x64',
            },);
            expect(locked,).toEqual({
              toolId: 'chromapm',
              version: '0.2.1',
              archive: {
                found: true,
                row: {
                  url: 'https://x.invalid/a',
                  sha256: 'abcd',
                },
              },
            },);
          },
        },),
        it({
          name: 'reads the rows a lock written before the rename holds, under the old name or the crates.io spelling',
          fn: async () => {
            for (const toolId of LEGACY_LAYOUT.toolIds) {
              /**
               A lock holding this id.
               */
              const locked = readLockedChromapm({
                lockText: JSON.stringify({ tools: { [toolId]: {
                  version: '0.2.1',
                  artifacts: {},
                }, }, },),
                lockFileName: LEGACY_LOCK_FILE_NAME,
                toolIds: LEGACY_LAYOUT.toolIds,
                platformId: 'linux-x64',
              },);
              expect(locked.toolId,).toBe(toolId,);
              expect(locked.version,).toBe('0.2.1',);
            }
          },
        },),
        it({
          name: 'reads no row the other era wrote: a chromapm lock holding only the old spelling names nothing',
          fn: async () => {
            /**
             A lock of the era before the rename, read by a tree that holds the new one.
             */
            let caught: unknown;
            try {
              readLockedChromapm({
                lockText: JSON.stringify({ tools: { [LEGACY_PROGRAM_NAME]: {
                  version: '0.2.1',
                  artifacts: {},
                }, }, },),
                lockFileName: LOCK_FILE_NAME,
                toolIds: PRIMARY_LAYOUT.toolIds,
                platformId: 'linux-x64',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ChromapmLockError,);
            expect((caught as Error).message,).toContain(`has no row for this tool under "${PROGRAM_NAME}"`,);
            expect((caught as Error).message,).not.toContain(LEGACY_PROGRAM_NAME,);
          },
        },),
        it({
          name: 'picks each of the four Linux platform keys out of a row that holds all of them',
          fn: async () => {
            /**
             One row per Linux platform, each with its own address.
             */
            const artifacts = Object.fromEntries(LINUX_PLATFORM_IDS.map(function rowOf(platformId,) {
              return [platformId, {
                url: `https://x.invalid/${platformId}`,
                sha256: platformId,
              },];
            },),);
            for (const platformId of LINUX_PLATFORM_IDS) {
              /**
               What the lock says for this platform.
               */
              const locked = readLockedChromapm({
                lockText: JSON.stringify({ tools: { chromapm: {
                  version: LOCKED_VERSION,
                  artifacts,
                }, }, },),
                lockFileName: LOCK_FILE_NAME,
                toolIds: PRIMARY_LAYOUT.toolIds,
                platformId,
              },);
              expect(locked.archive,).toEqual({
                found: true,
                row: {
                  url: `https://x.invalid/${platformId}`,
                  sha256: platformId,
                },
              },);
            }
          },
        },),
        it({
          name: 'says the platform has no row when the lock lacks it, and keeps the version and the id',
          fn: async () => {
            /**
             The locked row, for a platform the lock does not carry.
             */
            const locked = readLockedChromapm({
              lockText: JSON.stringify({ tools: { chromapm: {
                version: '0.2.1',
                artifacts: {},
              }, }, },),
              lockFileName: LOCK_FILE_NAME,
              toolIds: PRIMARY_LAYOUT.toolIds,
              platformId: 'macos-arm64',
            },);
            expect(locked,).toEqual({
              toolId: 'chromapm',
              version: '0.2.1',
              archive: { found: false, },
            },);
          },
        },),
        it({
          name: 'throws ChromapmLockError for text that is not JSON, a lock without the tool, and a row without a version',
          fn: async () => {
            const bad = [
              'not json',
              '[]',
              '{}',
              '{"tools":{}}',
              '{"tools":{"chromapm":{}}}',
              '{"tools":{"chromapm":{"version":""}}}',
            ];
            const caught = bad.map(function tryText(lockText,) {
              try {
                readLockedChromapm({
                  lockText,
                  lockFileName: LOCK_FILE_NAME,
                  toolIds: PRIMARY_LAYOUT.toolIds,
                  platformId: 'linux-x64',
                },);
                return 'no error';
              }
              catch (error) {
                return error instanceof ChromapmLockError ? error.message : `other: ${String(error,)}`;
              }
            },);
            expect(caught.every(function isLockError(message,) {
              return (message !== 'no error') && (!message.startsWith('other:',));
            },),).toBe(true,);
            expect(caught[0],).toContain(`${LOCK_FILE_NAME} is not valid JSON`,);
            expect(caught[2],).toContain('no "tools" object',);
            expect(caught[3],).toContain('has no row for this tool',);
            expect(caught[3],).toContain(`"${PROGRAM_NAME}"`,);
            // Only the tree's own id is named: a chromapm tree never looks for the old spelling.
            expect(caught[3],).not.toContain(LEGACY_PROGRAM_NAME,);
            expect(caught[4],).toContain('has no version',);
          },
        },),
        it({
          name: 'quotes the lock file it read, so a refusal says which era\'s file it came from',
          fn: async () => {
            let caught: unknown;
            try {
              readLockedChromapm({
                lockText: '{}',
                lockFileName: LEGACY_LOCK_FILE_NAME,
                toolIds: LEGACY_LAYOUT.toolIds,
                platformId: 'linux-x64',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ChromapmLockError,);
            expect((caught as Error).message,).toContain(`no "tools" object`,);
            expect((caught as Error).message,).toContain(LEGACY_LOCK_FILE_NAME,);
          },
        },),
      ],
    },),
    describe({
      name: compareVersions.name,
      children: [
        it({
          name: 'orders by the numeric core as numbers, a release before its pre-release, and ignores build metadata',
          fn: async () => {
            expect(compareVersions({
              left: '0.2.10',
              right: '0.2.9',
            },),).toBeGreaterThan(0,);
            expect(compareVersions({
              left: '0.2.2',
              right: '0.2.2',
            },),).toBe(0,);
            expect(compareVersions({
              left: '0.2.1',
              right: '0.2.2',
            },),).toBeLessThan(0,);
            expect(compareVersions({
              left: '1.0.0',
              right: '0.99.99',
            },),).toBeGreaterThan(0,);
            expect(compareVersions({
              left: '0.2.2',
              right: '0.2.2-rc.1',
            },),).toBeGreaterThan(0,);
            expect(compareVersions({
              left: '0.2.2-rc.1',
              right: '0.2.2-rc.2',
            },),).toBeLessThan(0,);
            expect(compareVersions({
              left: '0.2.2+build5',
              right: '0.2.2',
            },),).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: 'compareVersions on pre-releases',
      children: [
        it({
          name: 'follows the SemVer 2.0.0 precedence chain, numeric identifiers as numbers: rc.2 is below rc.10',
          fn: async () => {
            const chain = [
              '1.0.0-alpha',
              '1.0.0-alpha.1',
              '1.0.0-alpha.beta',
              '1.0.0-beta',
              '1.0.0-beta.2',
              '1.0.0-beta.11',
              '1.0.0-rc.1',
              '1.0.0',
            ];
            const pairs = chain.slice(1,)
              .map(function pairWithPrevious(version, index,) {
                return {
                  older: chain[index] ?? '',
                  newer: version,
                };
              },);
            for (const { older, newer, } of pairs) {
              expect(compareVersions({
                left: older,
                right: newer,
              },),).toBeLessThan(0,);
              expect(compareVersions({
                left: newer,
                right: older,
              },),).toBeGreaterThan(0,);
            }
            expect(compareVersions({
              left: '0.2.2-rc.2',
              right: '0.2.2-rc.10',
            },),).toBeLessThan(0,);
            expect(compareVersions({
              left: '0.2.2-rc.10',
              right: '0.2.2-rc.10',
            },),).toBe(0,);
            expect(compareVersions({
              left: '0.2.2-Beta',
              right: '0.2.2-alpha',
            },),).toBeLessThan(0,);
            expect(compareVersions({
              left: '0.2.2-1',
              right: '0.2.2-a',
            },),).toBeLessThan(0,);
          },
        },),
      ],
    },),
    describe({
      name: toolchainRootOf.name,
      children: [
        it({
          name: 'is monochromatic-dev/toolchain below XDG_DATA_HOME, else below HOME/.local/share, else USERPROFILE',
          fn: async () => {
            expect(toolchainRootOf({
              XDG_DATA_HOME: '/data',
              HOME: '/home/x',
            },),).toBe('/data/monochromatic-dev/toolchain',);
            expect(toolchainRootOf({ HOME: '/home/x', },),).toBe('/home/x/.local/share/monochromatic-dev/toolchain',);
            expect(toolchainRootOf({
              XDG_DATA_HOME: '',
              HOME: '/home/x',
            },),).toBe('/home/x/.local/share/monochromatic-dev/toolchain',);
            expect(toolchainRootOf({ USERPROFILE: '/users/x', },),).toBe('/users/x/.local/share/monochromatic-dev/toolchain',);
          },
        },),
        it({
          name: 'lists the repository root and the machine-global root, in that order, below the same data home',
          fn: async () => {
            expect(toolchainRootsOf({ XDG_DATA_HOME: '/data', },),).toEqual([
              '/data/monochromatic-dev/toolchain',
              '/data/monochromatic-dev/toolchain-global',
            ],);
            expect(toolchainRootsOf({ HOME: '/home/x', },),).toEqual([
              '/home/x/.local/share/monochromatic-dev/toolchain',
              '/home/x/.local/share/monochromatic-dev/toolchain-global',
            ],);
          },
        },),
        it({
          name: 'throws ChromapmLockError when no directory can be found',
          fn: async () => {
            expect(function noDirectory() {
              toolchainRootOf({},);
            },).toThrow(ChromapmLockError,);
          },
        },),
      ],
    },),
    describe({
      name: checkVersionName.name,
      children: [
        it({
          name: 'accepts a plain version and refuses names that could leave the store folder',
          fn: async () => {
            expect(function plain() {
              checkVersionName('0.2.2',);
            },).not.toThrow();
            for (const bad of [
              '',
              '.',
              '..',
              '../x',
              'a/b',
              '.hidden',
              CURRENT_LINK_NAME,
            ]) {
              expect(function crafted() {
                checkVersionName(bad,);
              },).toThrow(ChromapmLockError,);
            }
          },
        },),
      ],
    },),
    describe({
      name: versionOf.name,
      children: [
        it({
          name: 'ends a candidate that gives no answer within the timeout and says so',
          fn: async () => {
            using directory = makeDirectory();
            /**
             A program that never answers.
             */
            const hanging = join(
              directory.path,
              'hanging',
            );
            writeExecutable({
              path: hanging,
              content: '#!/bin/sh\nexec sleep 30\n',
            },);
            const answer = await versionOf({
              binary: hanging,
              programName: PROGRAM_NAME,
              timeoutMs: 300,
            },);
            expect(answer.usable,).toBe(false,);
            expect(answer.usable ? '' : answer.reason,).toContain('gave no answer within 0.3 seconds',);
          },
        },),
        it({
          name: 'says why a missing file is not usable',
          fn: async () => {
            const answer = await versionOf({
              binary: '/nonexistent/chromapm',
              programName: PROGRAM_NAME,
              timeoutMs: 1_000,
            },);
            expect(answer.usable,).toBe(false,);
            expect(answer.usable ? '' : answer.reason,).toContain('ENOENT',);
          },
        },),
      ],
    },),

    //endregion The lock: platform ids, the tool's row and its version

    //region Publishing a staged install

    describe({
      name: publishStaged.name,
      children: [
        it({
          name: 'uses the good copy another task put at the version\'s name between the first look and the rename, and throws nothing',
          fn: async () => {
            using directory = makeDirectory();
            /**
             The store folder of this fixture.
             */
            const toolDirectory = join(
              directory.path,
              'tool',
            );
            const staging = join(
              toolDirectory,
              `.${LOCKED_VERSION}.staging.1`,
            );
            const final = join(
              toolDirectory,
              LOCKED_VERSION,
            );
            const aside = join(
              toolDirectory,
              `.${LOCKED_VERSION}.replaced.1`,
            );
            installFolder({
              toolDirectory,
              name: `.${LOCKED_VERSION}.staging.1`,
              prints: LOCKED_VERSION,
              finished: true,
              layout: PRIMARY_LAYOUT,
            },);

            // The other task's rename wins: its good folder is at the name when this task's rename fails with ENOTEMPTY.
            await publishStaged({
              staging,
              final,
              version: LOCKED_VERSION,
              aside,
              layout: PRIMARY_LAYOUT,
              move: async function otherTaskWins() {
                installFolder({
                  toolDirectory,
                  name: LOCKED_VERSION,
                  prints: LOCKED_VERSION,
                  finished: true,
                  layout: PRIMARY_LAYOUT,
                },);
                throw Object.assign(
                  new Error('ENOTEMPTY: directory not empty',),
                  { code: 'ENOTEMPTY', },
                );
              },
            },);

            expect(
              existsSync(join(
                final,
                PRIMARY_LAYOUT.writeMarker,
              ),),
            ).toBe(true,);
            expect(existsSync(staging,),).toBe(false,);
            expect(existsSync(aside,),).toBe(false,);
          },
        },),
        it({
          name: 'throws ChromapmLockError and puts a moved-aside copy back when the rename fails and nothing good is at the name',
          fn: async () => {
            using directory = makeDirectory();
            /**
             The store folder of this fixture.
             */
            const toolDirectory = join(
              directory.path,
              'tool',
            );
            const staging = join(
              toolDirectory,
              `.${LOCKED_VERSION}.staging.1`,
            );
            const final = join(
              toolDirectory,
              LOCKED_VERSION,
            );
            const aside = join(
              toolDirectory,
              `.${LOCKED_VERSION}.replaced.1`,
            );
            installFolder({
              toolDirectory,
              name: `.${LOCKED_VERSION}.staging.1`,
              prints: LOCKED_VERSION,
              finished: true,
              layout: PRIMARY_LAYOUT,
            },);
            // An unfinished copy sits at the name, so it is moved aside before the rename that fails.
            installFolder({
              toolDirectory,
              name: LOCKED_VERSION,
              prints: STALE_VERSION,
              finished: false,
              layout: PRIMARY_LAYOUT,
            },);
            writeFileSync(join(final, 'sentinel',), 'kept',);

            const outcome = publishStaged({
              staging,
              final,
              version: LOCKED_VERSION,
              aside,
              layout: PRIMARY_LAYOUT,
              move: async function failsOnTheSecondMove(from: string, to: string,) {
                if (from === staging)
                  throw new Error('EXDEV: cross-device link not permitted',);
                await rename(from, to,);
              },
            },);

            await expect(outcome,).rejects.toThrow(ChromapmLockError,);
            expect(
              existsSync(join(final, 'sentinel',),),
            ).toBe(true,);
            expect(existsSync(staging,),).toBe(false,);
          },
        },),
        it({
          name: 'says where the moved-aside copy is when it cannot be put back either',
          fn: async () => {
            using directory = makeDirectory();
            /**
             The store folder of this fixture.
             */
            const toolDirectory = join(
              directory.path,
              'tool',
            );
            const staging = join(
              toolDirectory,
              `.${LOCKED_VERSION}.staging.1`,
            );
            const final = join(
              toolDirectory,
              LOCKED_VERSION,
            );
            const aside = join(
              toolDirectory,
              `.${LOCKED_VERSION}.replaced.1`,
            );
            installFolder({
              toolDirectory,
              name: `.${LOCKED_VERSION}.staging.1`,
              prints: LOCKED_VERSION,
              finished: true,
              layout: PRIMARY_LAYOUT,
            },);
            installFolder({
              toolDirectory,
              name: LOCKED_VERSION,
              prints: STALE_VERSION,
              finished: false,
              layout: PRIMARY_LAYOUT,
            },);

            const outcome = publishStaged({
              staging,
              final,
              version: LOCKED_VERSION,
              aside,
              layout: PRIMARY_LAYOUT,
              move: async function onlyTheFirstMoveWorks(from: string, to: string,) {
                if (from !== final)
                  throw new Error('EXDEV: cross-device link not permitted',);
                await rename(from, to,);
              },
            },);

            await expect(outcome,).rejects.toThrow(ChromapmLockError,);
            await expect(outcome,).rejects.toThrow(`the copy that was there is at ${aside} and could not be put back`,);
            expect(existsSync(join(
              aside,
              PRIMARY_LAYOUT.writeMarker,
            ),) || existsSync(join(aside, 'pkg',),),).toBe(true,);
          },
        },),
      ],
    },),

    //endregion Publishing a staged install

    //region The command-line entry, in a primary tree

    describe({
      name: 'command-line entry: which copy runs in a chromapm tree',
      children: [
        it({
          name: 'ignores a stale link and the PATH copy, fetches the lock\'s archive once, checks it, installs it under chromapm and runs it',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: true,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              layout,
              toolId,
              served,
              bytes,
            } = world;

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install', '--frozen-lockfile',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            // Standard output is the locked program's alone.
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: install --frozen-lockfile`,);
            expect(run.stderr,).toContain(`names ${PROGRAM_NAME} ${LOCKED_VERSION} and no installed copy is at that version or above`,);
            expect(run.stderr,).toContain(`is ${PROGRAM_NAME} ${STALE_VERSION}, older than the lock's ${LOCKED_VERSION}, and never runs`,);
            expect(run.stderr,).toContain(`fetched and verified ${PROGRAM_NAME} ${LOCKED_VERSION} (SHA-256 ${sha256Hex(bytes,)})`,);
            // The install lands in the era's own store, under the member the archive carries.
            expect(toolDirectory,).toBe(join(
              toolchainRootOf({ XDG_DATA_HOME: dataHome, },),
              PRIMARY_LAYOUT.toolDirectoryName,
            ),);
            expect(
              readlinkSync(join(
                toolDirectory,
                CURRENT_LINK_NAME,
                PROGRAM_NAME,
              ),),
            ).toBe(join(
              `monochromatic-mpm-shadow-${LOCKED_VERSION}-test`,
              PROGRAM_NAME,
            ),);
            // One marker, the era's own: this install writes nothing the other era would read as finished.
            expect(readFileSync(
              join(
                toolDirectory,
                LOCKED_VERSION,
                PRIMARY_LAYOUT.writeMarker,
              ),
              'utf8',
            ),).toBe(`${PROGRAM_NAME} ${LOCKED_VERSION}\n`,);
            /**
             Where a marker of the era before the rename would be.
             */
            const legacyMarker = join(
              toolDirectory,
              LOCKED_VERSION,
              LEGACY_LAYOUT.writeMarker,
            );
            expect(existsSync(legacyMarker,),).toBe(false,);
            expect(
              existsSync(join(
                toolDirectory,
                LOCKED_VERSION,
                `monochromatic-mpm-shadow-${LOCKED_VERSION}-test`,
                PROGRAM_NAME,
              ),),
            ).toBe(true,);
            expect(
              readlinkSync(join(
                toolDirectory,
                CURRENT_LINK_NAME,
              ),),
            ).toBe(LOCKED_VERSION,);
            expect(readdirSync(toolDirectory,)
              .toSorted(),).toEqual([LOCKED_VERSION, CURRENT_LINK_NAME,],);
            expect(served.requests.length,).toBe(1,);
            expect(layout.programName,).toBe(PROGRAM_NAME,);
            expect(toolId,).toBe(PROGRAM_NAME,);
          },
        },),
        it({
          name: 'keeps a program already at the archive root as a regular file',
          fn: async () => {
            using directory = makeDirectory();
            /**
             An archive whose member is the program itself.
             */
            const bytes = buildArchive({
              directory: directory.path,
              version: LOCKED_VERSION,
              programName: PROGRAM_NAME,
              layout: 'flat',
            },);
            await using served = await serve(bytes,);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: served.url,
                sha256: sha256Hex(bytes,),
                row: true,
                staleLink: false,
              },
            },);
            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: install`,);
            expect(lstatSync(join(
              toolDirectory,
              CURRENT_LINK_NAME,
              PROGRAM_NAME,
            ),).isFile(),).toBe(true,);
          },
        },),
        it({
          name: 'finds the installed copy on the next run and downloads nothing again',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: true,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              served,
            } = world;

            await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);
            const second = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list', '--global',],
              environment: {},
            },);

            expect(second.exitCode,).toBe(0,);
            expect(second.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: list --global`,);
            expect(second.stderr,).toBe('',);
            expect(served.requests.length,).toBe(1,);
          },
        },),
        it({
          name: 'runs the exposure link without any download when it is at the locked version',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              layout,
              served,
            } = world;
            writeExecutable({
              path: join(
                root,
                layout.programLink,
              ),
              content: lockedStub({
                programName: layout.programName,
                version: LOCKED_VERSION,
              },),
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['bin', '--json',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: bin --json`,);
            expect(run.stderr,).toBe('',);
            expect(served.requests.length,).toBe(0,);
          },
        },),
        it({
          name: 'runs a newer exposure link than the lock, with the note that names the upgrade command, and downloads nothing',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              layout,
              toolId,
              served,
            } = world;
            writeExecutable({
              path: join(
                root,
                layout.programLink,
              ),
              content: lockedStub({
                programName: layout.programName,
                version: NEWER_VERSION,
              },),
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${NEWER_VERSION} ran: list`,);
            expect(run.stderr,).toContain(noteNaming({
              root,
              layout,
              toolId,
              usedVersion: NEWER_VERSION,
            },),);
            expect(served.requests.length,).toBe(0,);
          },
        },),
        it({
          name: 'names the lock file it compared, so a reader can tell which worktree is out of date',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              layout,
            } = world;
            writeExecutable({
              path: join(
                root,
                layout.programLink,
              ),
              content: lockedStub({
                programName: layout.programName,
                version: NEWER_VERSION,
              },),
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.stderr,).toContain(
              `locked at ${LOCKED_VERSION} in ${lockFilePath({
                root,
                layout,
              },)}, ${NEWER_VERSION} runs;`,
            );
          },
        },),
        it({
          name: 'runs the newest finished version folder of the store over a stale link, with the note, and downloads nothing',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: true,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              layout,
              toolId,
              served,
            } = world;
            installFolder({
              toolDirectory,
              name: NEWER_VERSION,
              prints: NEWER_VERSION,
              finished: true,
              layout,
            },);
            installFolder({
              toolDirectory,
              name: '0.10.0',
              prints: '0.10.0',
              finished: true,
              layout,
            },);
            installFolder({
              toolDirectory,
              name: '0.9.0',
              prints: '0.9.0',
              finished: true,
              layout,
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['outdated',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe('locked 0.10.0 ran: outdated',);
            expect(run.stderr,).toContain(noteNaming({
              root,
              layout,
              toolId,
              usedVersion: '0.10.0',
            },),);
            expect(served.requests.length,).toBe(0,);
          },
        },),
        it({
          name: 'finds a finished copy that sits only in the machine-global toolchain root, and downloads nothing',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: true,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              globalToolDirectory,
              layout,
              toolId,
              served,
            } = world;
            installFolder({
              toolDirectory: globalToolDirectory,
              name: NEWER_VERSION,
              prints: NEWER_VERSION,
              finished: true,
              layout,
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${NEWER_VERSION} ran: list`,);
            expect(run.stderr,).toContain(noteNaming({
              root,
              layout,
              toolId,
              usedVersion: NEWER_VERSION,
            },),);
            expect(served.requests.length,).toBe(0,);
          },
        },),
        it({
          name: 'treats both toolchain roots as one set: the newest copy wins wherever it is',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: true,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              globalToolDirectory,
              layout,
              served,
            } = world;
            installFolder({
              toolDirectory,
              name: NEWER_VERSION,
              prints: NEWER_VERSION,
              finished: true,
              layout,
            },);
            installFolder({
              toolDirectory: globalToolDirectory,
              name: '0.3.0',
              prints: '0.3.0',
              finished: true,
              layout,
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.stdout.trim(),).toBe('locked 0.3.0 ran: list',);
            expect(served.requests.length,).toBe(0,);
          },
        },),
        it({
          name: 'never runs a copy older than the lock: fetches the lock\'s archive, then keeps only the newest version folder',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: true,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              layout,
              served,
            } = world;
            installFolder({
              toolDirectory,
              name: '0.2.1',
              prints: '0.2.1',
              finished: true,
              layout,
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: install`,);
            expect(served.requests.length,).toBe(1,);
            expect(readdirSync(toolDirectory,)
              .toSorted(),).toEqual([LOCKED_VERSION, CURRENT_LINK_NAME,],);
            expect(run.stderr,).toContain(`removed the older ${PROGRAM_NAME} 0.2.1; only the newest is kept`,);
          },
        },),
        it({
          name: 'passes the program exit status on unchanged',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
            } = world;

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['outdated',],
              environment: { STUB_EXIT: '7', },
            },);

            expect(run.exitCode,).toBe(7,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: outdated`,);
          },
        },),
        it({
          name: 'starts from the lock alone: a tree holding chromapm.lock.json and no plan file still runs',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
            } = world;
            expect(
              existsSync(join(root, PRIMARY_LAYOUT.planFileName,),),
            ).toBe(false,);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: list`,);
          },
        },),
        it({
          name: 'uses the primary lock when a tree holds both, and the plan of that same era',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              served,
            } = world;
            // The old lock names a version this machine cannot fetch, so a run that read it would fail.
            writeFileSync(
              join(root, LEGACY_LOCK_FILE_NAME,),
              JSON.stringify({ tools: { 'mpm-shadow': {
                version: '9.9.9',
                artifacts: { [PLATFORM_ID]: {
                  url: 'http://127.0.0.1:1/none',
                  sha256: 'unused',
                }, },
              }, }, },),
            );
            writeFileSync(join(root, PRIMARY_LAYOUT.planFileName,), '{"schemaVersion":1,"tools":{}}',);
            writeFileSync(join(root, LEGACY_LAYOUT.planFileName,), '{"schemaVersion":1,"tools":{}}',);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: list`,);
            expect(served.requests.length,).toBe(1,);
            expect(run.stderr,).toContain(LOCK_FILE_NAME,);
            expect(run.stderr,).not.toContain(LEGACY_LOCK_FILE_NAME,);
          },
        },),
        it({
          name: 'uses the copy on PATH with a note when the lock has no archive row for this platform, no copy is installed, and it is at the lock\'s version',
          fn: async () => {
            using directory = makeDirectory();
            const {
              root,
              pathDirectory,
              dataHome,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: 'http://127.0.0.1:1/none',
                sha256: 'unused',
                row: false,
                staleLink: false,
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: { PATH_STUB_VERSION: LOCKED_VERSION, },
            },);

            expect(run.exitCode,).toBe(99,);
            expect(run.stdout.trim(),).toBe('ran from PATH: list',);
            expect(run.stderr,).toContain(`has no ${PROGRAM_NAME} archive for ${PLATFORM_ID}`,);
            expect(run.stderr,).toContain(`so ${PROGRAM_NAME} on PATH (${LOCKED_VERSION}) is used`,);
          },
        },),
        it({
          name: 'runs a newer copy on PATH on such a platform with the upgrade note',
          fn: async () => {
            using directory = makeDirectory();
            const {
              root,
              pathDirectory,
              dataHome,
              layout,
              toolId,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: 'http://127.0.0.1:1/none',
                sha256: 'unused',
                row: false,
                staleLink: false,
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: { PATH_STUB_VERSION: '0.2.9', },
            },);

            expect(run.exitCode,).toBe(99,);
            expect(run.stderr,).toContain(noteNaming({
              root,
              layout,
              toolId,
              usedVersion: '0.2.9',
            },),);
          },
        },),
        it({
          name: 'runs a version folder of its own store that only the marker of the era before the rename finished',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              layout,
              served,
            } = world;
            installFolder({
              toolDirectory,
              name: NEWER_VERSION,
              prints: NEWER_VERSION,
              finished: false,
              layout,
            },);
            writeFileSync(
              join(
                toolDirectory,
                NEWER_VERSION,
                LEGACY_LAYOUT.writeMarker,
              ),
              `${PROGRAM_NAME} ${NEWER_VERSION}\n`,
            );

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${NEWER_VERSION} ran: list`,);
            expect(served.requests.length,).toBe(0,);
          },
        },),
        it({
          name: 'runs only its own program: a newer mpm-shadow in the other era\'s store and on PATH is passed over, and its own archive is fetched',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              legacyToolDirectory,
              served,
            } = world;
            // The other era's program, newer than the lock, finished in its own store and first on PATH.
            installFolder({
              toolDirectory: legacyToolDirectory,
              name: NEWER_VERSION,
              prints: NEWER_VERSION,
              finished: true,
              layout: LEGACY_LAYOUT,
            },);
            writeExecutable({
              path: join(
                pathDirectory,
                LEGACY_PROGRAM_NAME,
              ),
              content: pathStub(LEGACY_PROGRAM_NAME,),
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: { PATH_STUB_VERSION: '9.0.0', },
            },);

            // Its own archive for the locked version, not the newer copy of the other era (which would exit 99 from PATH).
            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: list`,);
            expect(served.requests.length,).toBe(1,);
            // Nothing the other era installed was removed, and no note claims a newer copy ran.
            expect(readdirSync(legacyToolDirectory,)
              .toSorted(),).toEqual([NEWER_VERSION,],);
            expect(run.stderr,).not.toContain('ran from PATH',);
          },
        },),
        it({
          name: 'refuses when only the other era\'s program is on PATH and the lock has no archive row, running nothing',
          fn: async () => {
            using directory = makeDirectory();
            const {
              root,
              pathDirectory,
              dataHome,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: 'http://127.0.0.1:1/none',
                sha256: 'unused',
                row: false,
                staleLink: false,
                pathNames: [LEGACY_PROGRAM_NAME,],
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: { PATH_STUB_VERSION: '9.0.0', },
            },);

            // The newer copy of the other era is on the same PATH, and is still not this tree's program.
            expect(run.exitCode,).toBe(1,);
            expect(run.stdout,).toBe('',);
            expect(run.stderr,).toContain(`no ${PROGRAM_NAME} on PATH can run it`,);
            expect(run.stderr,).not.toContain('ran from PATH',);
          },
        },),
      ],
    },),

    //endregion The command-line entry, in a primary tree

    //region The command-line entry, in a tree of the era before the rename

    describe({
      name: 'command-line entry: which copy runs in a toolchain.lock.json tree',
      children: [
        it({
          name: 'fetches the old lock\'s archive, installs it under mpm-shadow with that era\'s marker, and runs it',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: true,
              layout: LEGACY_LAYOUT,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              layout,
              toolId,
              served,
              bytes,
            } = world;

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: install`,);
            expect(toolDirectory,).toBe(join(
              toolchainRootOf({ XDG_DATA_HOME: dataHome, },),
              LEGACY_LAYOUT.toolDirectoryName,
            ),);
            expect(run.stderr,).toContain(`names ${LEGACY_PROGRAM_NAME} ${LOCKED_VERSION} and no installed copy is at that version or above`,);
            expect(run.stderr,).toContain(`fetched and verified ${LEGACY_PROGRAM_NAME} ${LOCKED_VERSION} (SHA-256 ${sha256Hex(bytes,)})`,);
            // One marker, the old era's own: this install writes nothing a chromapm tree would read as finished.
            expect(readFileSync(
              join(
                toolDirectory,
                LOCKED_VERSION,
                LEGACY_LAYOUT.writeMarker,
              ),
              'utf8',
            ),).toBe(`${LEGACY_PROGRAM_NAME} ${LOCKED_VERSION}\n`,);
            /**
             Where a marker of the era since the rename would be.
             */
            const chromapmMarker = join(
              toolDirectory,
              LOCKED_VERSION,
              PRIMARY_LAYOUT.writeMarker,
            );
            expect(existsSync(chromapmMarker,),).toBe(false,);
            expect(
              readlinkSync(join(
                toolDirectory,
                CURRENT_LINK_NAME,
                LEGACY_PROGRAM_NAME,
              ),),
            ).toBe(join(
              `monochromatic-mpm-shadow-${LOCKED_VERSION}-test`,
              LEGACY_PROGRAM_NAME,
            ),);
            expect(readdirSync(toolDirectory,)
              .toSorted(),).toEqual([LOCKED_VERSION, CURRENT_LINK_NAME,],);
            expect(served.requests.length,).toBe(1,);
            expect(layout.programName,).toBe(LEGACY_PROGRAM_NAME,);
            expect(toolId,).toBe(LEGACY_PROGRAM_NAME,);
          },
        },),
        it({
          name: 'reads a lock whose row keeps the crates.io spelling of the old name',
          fn: async () => {
            using directory = makeDirectory();
            /**
             The crates.io request spelling, the old era's second row id, which some of its locks recorded.
             */
            const cargoToolId = LEGACY_LAYOUT.toolIds[1] ?? '';
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
              layout: LEGACY_LAYOUT,
              toolId: cargoToolId,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              served,
            } = world;

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: list`,);
            expect(served.requests.length,).toBe(1,);
          },
        },),
        it({
          name: 'refuses an old lock\'s archive whose SHA-256 differs, naming toolchain.lock.json, and installs nothing',
          fn: async () => {
            using directory = makeDirectory();
            /**
             The archive, and a lock that records another digest.
             */
            const bytes = buildArchive({
              directory: directory.path,
              version: LOCKED_VERSION,
              programName: LEGACY_PROGRAM_NAME,
            },);
            await using served = await serve(bytes,);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: served.url,
                sha256: sha256Hex(new Uint8Array([1, 2, 3,],),),
                row: true,
                staleLink: false,
                layout: LEGACY_LAYOUT,
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(1,);
            expect(run.stderr,).toContain(`${LEGACY_LOCK_FILE_NAME} records`,);
            expect(run.stderr,).toContain(`run \`${LEGACY_PROGRAM_NAME} update ${LEGACY_PROGRAM_NAME}\``,);
            expect(existsSync(toolDirectory,),).toBe(false,);
          },
        },),
        it({
          name: 'runs only its own program: a newer chromapm in the other era\'s store and on PATH is passed over, and its own archive is fetched',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
              layout: LEGACY_LAYOUT,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              chromapmToolDirectory,
              layout,
              served,
            } = world;
            installFolder({
              toolDirectory: chromapmToolDirectory,
              name: NEWER_VERSION,
              prints: NEWER_VERSION,
              finished: true,
              layout: PRIMARY_LAYOUT,
            },);
            // The other era's program, newer than the lock, is also first on PATH.
            writeExecutable({
              path: join(
                pathDirectory,
                PROGRAM_NAME,
              ),
              content: pathStub(PROGRAM_NAME,),
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: { PATH_STUB_VERSION: '9.0.0', },
            },);

            // Its own archive for the locked version, not the newer copy of the other era (which would exit 99 from PATH).
            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: list`,);
            expect(served.requests.length,).toBe(1,);
            expect(run.stderr,).not.toContain('ran from PATH',);
            // Its own store takes the install, with its own marker, and the other era's store keeps what it had.
            /**
             Where the tree's own marker is.
             */
            const ownMarker = join(
              toolDirectory,
              LOCKED_VERSION,
              layout.writeMarker,
            );
            expect(existsSync(ownMarker,),).toBe(true,);
            expect(readdirSync(chromapmToolDirectory,)
              .toSorted(),).toEqual([NEWER_VERSION,],);
          },
        },),
        it({
          name: 'refuses when only chromapm is on PATH and the lock has no archive row for this platform, running nothing',
          fn: async () => {
            using directory = makeDirectory();
            const {
              root,
              pathDirectory,
              dataHome,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: 'http://127.0.0.1:1/none',
                sha256: 'unused',
                row: false,
                staleLink: false,
                layout: LEGACY_LAYOUT,
                pathNames: [PROGRAM_NAME,],
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: { PATH_STUB_VERSION: '9.0.0', },
            },);

            expect(run.exitCode,).toBe(1,);
            expect(run.stdout,).toBe('',);
            expect(run.stderr,).toContain(`no ${LEGACY_PROGRAM_NAME} on PATH can run it`,);
            expect(run.stderr,).not.toContain('ran from PATH',);
          },
        },),
      ],
    },),

    //endregion The command-line entry, in a tree of the era before the rename

    //region The command-line entry: what is refused

    describe({
      name: 'command-line entry: what is refused',
      children: [
        it({
          name: 'refuses an archive whose SHA-256 differs from the lock, installs nothing, runs nothing, and prints one line',
          fn: async () => {
            using directory = makeDirectory();
            /**
             The archive, and a lock that records another digest.
             */
            const bytes = buildArchive({
              directory: directory.path,
              version: LOCKED_VERSION,
              programName: PROGRAM_NAME,
            },);
            await using served = await serve(bytes,);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: served.url,
                sha256: sha256Hex(new Uint8Array([1, 2, 3,],),),
                row: true,
                staleLink: true,
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(1,);
            expect(run.stdout,).toBe('',);
            expect(run.stderr,).toContain(`has SHA-256 ${sha256Hex(bytes,)}, but ${LOCK_FILE_NAME} records ${sha256Hex(new Uint8Array([1, 2, 3,],),)}`,);
            // A reported failure is one line, not a stack trace.
            expect(run.stderr,).not.toContain('\n    at ',);
            expect(existsSync(toolDirectory,),).toBe(false,);
          },
        },),
        it({
          name: 'refuses when the lock\'s own archive cannot be fetched, even with the other era\'s newer program installed and on PATH',
          fn: async () => {
            using directory = makeDirectory();
            const {
              root,
              pathDirectory,
              dataHome,
              legacyToolDirectory,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: 'http://127.0.0.1:1/none',
                sha256: 'unused',
                row: true,
                staleLink: false,
                pathNames: [PROGRAM_NAME, LEGACY_PROGRAM_NAME,],
              },
            },);
            installFolder({
              toolDirectory: legacyToolDirectory,
              name: NEWER_VERSION,
              prints: NEWER_VERSION,
              finished: true,
              layout: LEGACY_LAYOUT,
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: { PATH_STUB_VERSION: '9.0.0', },
            },);

            // A refused download is the failure, not a reason to run the other era's newer copy (which would exit 99).
            expect(run.exitCode,).toBe(1,);
            expect(run.stdout,).toBe('',);
            expect(run.stderr,).toContain('downloading http://127.0.0.1:1/none failed',);
            expect(run.stderr,).not.toContain('ran from PATH',);
            // Nothing the other era installed was removed or run.
            expect(readdirSync(legacyToolDirectory,)
              .toSorted(),).toEqual([NEWER_VERSION,],);
          },
        },),
        it({
          name: 'refuses an occupied stable entry without publishing or leaving the staged archive',
          fn: async () => {
            using directory = makeDirectory();
            /**
             An archive whose root already holds a folder named after the program.
             */
            const bytes = buildArchive({
              directory: directory.path,
              version: LOCKED_VERSION,
              programName: PROGRAM_NAME,
              layout: 'occupied',
            },);
            await using served = await serve(bytes,);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: served.url,
                sha256: sha256Hex(bytes,),
                row: true,
                staleLink: false,
              },
            },);
            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(1,);
            expect(run.stdout,).toBe('',);
            expect(run.stderr,).toContain(`cannot create the stable ${PROGRAM_NAME} entry`,);
            expect(run.stderr,).toContain(served.url,);
            expect(run.stderr,).toContain('EEXIST',);
            expect(readdirSync(toolDirectory,),).toEqual([],);
          },
        },),
        it({
          name: 'refuses an archive whose program prints another version than the lock names, and leaves nothing at the version\'s name',
          fn: async () => {
            using directory = makeDirectory();
            /**
             An archive of an older version, which the lock does not name.
             */
            const bytes = buildArchive({
              directory: directory.path,
              version: '0.2.1',
              programName: PROGRAM_NAME,
            },);
            await using served = await serve(bytes,);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: served.url,
                sha256: sha256Hex(bytes,),
                row: true,
                staleLink: false,
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(1,);
            expect(run.stderr,).toContain(`prints version 0.2.1, but ${LOCK_FILE_NAME} names ${LOCKED_VERSION}`,);
            expect(readdirSync(toolDirectory,),).toEqual([],);
          },
        },),
        it({
          name: 'does not run a finished-looking copy at the locked version\'s name that prints another version: replaces it with the verified archive',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              layout,
              served,
            } = world;
            installFolder({
              toolDirectory,
              name: LOCKED_VERSION,
              prints: STALE_VERSION,
              finished: true,
              layout,
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: install`,);
            expect(served.requests.length,).toBe(1,);
            expect(
              existsSync(join(
                toolDirectory,
                LOCKED_VERSION,
                'pkg',
              ),),
            ).toBe(false,);
            expect(readdirSync(toolDirectory,)
              .toSorted(),).toEqual([LOCKED_VERSION, CURRENT_LINK_NAME,],);
          },
        },),
        it({
          name: 'replaces an unfinished folder at the locked version\'s name (no marker) with the verified archive',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
              layout,
            } = world;
            installFolder({
              toolDirectory,
              name: LOCKED_VERSION,
              prints: STALE_VERSION,
              finished: false,
              layout,
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(run.stdout.trim(),).toBe(`locked ${LOCKED_VERSION} ran: install`,);
            expect(
              existsSync(join(
                toolDirectory,
                LOCKED_VERSION,
                PRIMARY_LAYOUT.writeMarker,
              ),),
            ).toBe(true,);
            expect(
              existsSync(join(
                toolDirectory,
                LOCKED_VERSION,
                'pkg',
              ),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'removes the hidden staging folder a killed task left (gone process, older than the stale age), and says so',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
            } = world;
            // A process id that is certainly gone: a child that has already exited.
            const gone = spawnSync('true',).pid;
            /**
             The leftover a killed task would have left.
             */
            const killed = join(
              toolDirectory,
              `.${LOCKED_VERSION}.staging.${String(gone,)}`,
            );
            mkdirSync(join(killed, 'half',), { recursive: true, },);
            /**
             A time older than the stale age.
             */
            const olderThanTheStaleAge = new Date(Date.now() - (2 * STALE_LEFTOVER_AGE_MS),);
            utimesSync(
              killed,
              olderThanTheStaleAge,
              olderThanTheStaleAge,
            );
            // And one that is alive: this test process, also old.
            /**
             A leftover of a process that is still here.
             */
            const alive = join(
              toolDirectory,
              `.0.1.0.staging.${String(process.pid,)}`,
            );
            mkdirSync(alive, { recursive: true, },);
            utimesSync(
              alive,
              olderThanTheStaleAge,
              olderThanTheStaleAge,
            );

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(existsSync(killed,),).toBe(false,);
            expect(existsSync(alive,),).toBe(true,);
            expect(run.stderr,).toContain('left by a task that was killed',);
          },
        },),
        it({
          name: 'leaves a recent leftover even when its process id is gone here, because it can belong to a live task in another namespace',
          fn: async () => {
            using directory = makeDirectory();
            await using world = await fetchingWorld({
              directory: directory.path,
              staleLink: false,
            },);
            const {
              root,
              pathDirectory,
              dataHome,
              toolDirectory,
            } = world;
            const gone = spawnSync('true',).pid;
            /**
             A leftover that was touched just now.
             */
            const recent = join(
              toolDirectory,
              `.${LOCKED_VERSION}.staging.${String(gone,)}`,
            );
            mkdirSync(join(recent, 'half',), { recursive: true, },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['install',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(0,);
            expect(existsSync(recent,),).toBe(true,);
            expect(run.stderr,).not.toContain('left by a task that was killed',);
          },
        },),
        it({
          name: 'refuses a copy on PATH that is older than the lock on a platform with no archive row, and runs nothing',
          fn: async () => {
            using directory = makeDirectory();
            const {
              root,
              pathDirectory,
              dataHome,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: 'http://127.0.0.1:1/none',
                sha256: 'unused',
                row: false,
                staleLink: true,
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: { PATH_STUB_VERSION: STALE_VERSION, },
            },);

            expect(run.exitCode,).toBe(1,);
            expect(run.stdout,).toBe('',);
            expect(run.stderr,).toContain(`no ${PROGRAM_NAME} on PATH can run it: it is ${STALE_VERSION}, older than the lock's ${LOCKED_VERSION}, which never runs`,);
            expect(run.stderr,).not.toContain('\n    at ',);
          },
        },),
        it({
          name: 'refuses when no copy of its own program is on PATH, and names that program alone',
          fn: async () => {
            using directory = makeDirectory();
            const {
              root,
              pathDirectory,
              dataHome,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: 'http://127.0.0.1:1/none',
                sha256: 'unused',
                row: false,
                staleLink: false,
                pathNames: [],
              },
            },);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(1,);
            expect(run.stderr,).toContain(`no ${PROGRAM_NAME} on PATH can run it`,);
            expect(run.stderr,).toContain('ENOENT',);
            // The remedy is one a machine without the program can follow, and it names the tree's own program only.
            expect(run.stderr,).toContain(`install ${PROGRAM_NAME} ${LOCKED_VERSION} or newer and put it on PATH`,);
          },
        },),
        it({
          name: 'fails with one line when the lock has no row for this tool, naming the id it looked for',
          fn: async () => {
            using directory = makeDirectory();
            const {
              root,
              pathDirectory,
              dataHome,
            } = makeRepository({
              directory: directory.path,
              options: {
                url: 'http://127.0.0.1:1/none',
                sha256: 'unused',
                row: false,
                staleLink: false,
              },
            },);
            writeFileSync(join(root, LOCK_FILE_NAME,), '{"tools":{}}',);

            const run = await runEntry({
              root,
              pathDirectory,
              dataHome,
              args: ['list',],
              environment: {},
            },);

            expect(run.exitCode,).toBe(1,);
            expect(run.stderr,).toContain(`has no row for this tool`);
            expect(run.stderr,).toContain(`"${PROGRAM_NAME}"`);
            expect(run.stderr,).not.toContain('\n    at ',);
          },
        },),
      ],
    },),

    //endregion The command-line entry: what is refused
  ],
},);
