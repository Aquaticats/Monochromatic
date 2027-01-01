/**
 The npm route of `.github/actions/repo-tools-setup`: a locked tool the npm registry serves is installed with
 `npm install --global` at the version `chromapm.lock.json` records.

 `pagefind` and `agent-browser` are such tools. Their rows name a version and the programs, and hold no archive
 (`chromapm.lock.json`, `.tools."npm:pagefind"` and `.tools."npm:agent-browser"`), because the check chooser asks for an
 npm package, not for a release asset. There is no checksum of this route in the lock, so there is
 none to check here; the registry serves the tarball and npm checks it against the integrity the registry publishes, which
 is what a global install outside the repository's own `pnpm-lock.yaml` can check.

 `electron` comes the other way: `package/nested-wayland-session/cli` depends on the `electron` package, so the job's
 `pnpm install --frozen-lockfile` already holds it at the version `pnpm-lock.yaml` records, checked against that lock's
 integrity value, and no second copy or second version pin is needed. That package does not hold the program either: its
 `install.js` downloads it and checks it against the package's own `checksums.json`, and its `cli.js` is what a command
 line runs (`electron` 45.8.2, `install.js` and `index.js`). The step runs the first and links the second.

 `agent-browser` drives a browser its own package does not carry, and its own README's "Install" section is the source for
 how it gets one: `agent-browser install` downloads Chrome for Testing, and on Linux `--with-deps` also installs the system
 libraries the browser needs (`agent-browser install --help`). That call runs after the version check, so a package whose
 program does not start fails the step before the browser download begins.

 Imports only `node:` modules and sibling files that do, because the action runs on a runner with no dependencies
 installed.

 @module
 */

import {
  rm,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  lockedProgram,
  lockedVersion,
} from './repo-tools-setup-lock-rows.ts';
import {
  COMMAND_NOT_FOUND_STATUS,
  pathFacts,
  runProgram,
  runProgramOrEnd,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

//region The tools this route installs

/**
 Name the `tools` input takes for each locked npm tool, and the package that name installs.

 The lock row of a package is `npm:<package>`, so the value is the row's own suffix; the key is the name the input and
 every message use.
 */
export const NPM_INSTALL_TOOLS: ReadonlyMap<string, string> = new Map([
  [
    'pagefind',
    'pagefind',
  ],
  [
    'agent-browser',
    'agent-browser',
  ],
],);

/**
 A tool the workspace's own install already holds, as an npm package of one of its members.
 */
export type WorkspaceNpmTool = {
  /**
   Package folder of the member that depends on the package.
   */
  readonly dependingFolder: string;

  /**
   Name of the package.
   */
  readonly npmPackage: string;

  /**
   Script of the package that downloads its program.
   */
  readonly installScript: string;

  /**
   File of the package that starts the program.
   */
  readonly program: string;
};

/**
 Name the `tools` input takes for each tool the workspace's own install holds, and where it stands.
 */
export const WORKSPACE_NPM_TOOLS: ReadonlyMap<string, WorkspaceNpmTool> = new Map([
  [
    'electron',
    {
      dependingFolder: 'package/nested-wayland-session/cli',
      npmPackage: 'electron',
      installScript: 'install.js',
      program: 'cli.js',
    },
  ],
],);

/**
 Program that installs a package, which the action's own job gets from the Node setup step before this one.
 */
const NPM_PROGRAM = 'npm';

/**
 Installer words every install runs with: a global install, so the program lands on `PATH` through a folder this step
 names, and never in the checkout's own dependency tree.

 `--prefix` is what keeps it out of the runner's shared global root: the program lands in `<prefix>/bin`, inside this
 step's own temporary folder, so one tool cannot replace another job's copy of a package of the same name.
 */
const NPM_FLAGS = [
  'install',
  '--global',
  '--prefix',
] as const;

/**
 Words to run the installed program with, per tool, when installing the package is not the whole of installing the tool.

 `agent-browser` fetches the browser it drives this way. The lock records no version of that browser, so the tool's own
 default is what runs, which is what the sweep was measured against on a developer machine.
 */
const POST_INSTALL_ARGUMENTS: ReadonlyMap<string, readonly string[]> = new Map([
  [
    'agent-browser',
    [
      'install',
      '--with-deps',
    ],
  ],
],);

//endregion The tools this route installs

//region Running the installer

/**
 Runs the installer, and ends the step with a message naming the step that puts `npm` on `PATH` when there is none.

 @param arguments_ - Words the installer runs with

 @throws {@link StepExitError} With status 127 when `npm` could not be started, or with the installer's own status

 @example
 ```ts
 await installPackage({ arguments_: ['install', '--global', '--prefix', prefix, 'pagefind@1.6.0',], },);
 ```
 */
async function installPackage({ arguments_ }: { readonly arguments_: readonly string[]; },): Promise<void> {
  /**
   What the installer left.
   */
  const { status, } = await runProgram({
    file: NPM_PROGRAM,
    args: arguments_,
    cwd: process.cwd(),
  },);
  // A step's job gets `npm` from the Node that `.github/actions/pants-setup` installs, so a runner that has none ran
  // this step first: say which step to move rather than leave the generic missing-program line as the only hint.
  if (status === COMMAND_NOT_FOUND_STATUS) {
    sayOnStandardError(
      '::error::repo-tools-setup: npm is not on PATH, so no npm-route tool could be installed. Run ./.github/actions/pants-setup before this step in the same job: it installs the Node and pnpm versions chromapm.lock.json records, and npm comes with that Node.',
    );
  }
  if (status !== 0)
    throw new StepExitError(status,);
}

//endregion Running the installer

//region Installing one tool

/**
 Installs one locked npm package at the version the lock records, proves the installed program runs, and runs whatever
 else the tool needs.

 @param lock - Parsed `chromapm.lock.json`

 @param tool - Name from {@link NPM_INSTALL_TOOLS}, which decides what else the install runs

 @param npmPackage - Package the tool's row installs, the value of that name

 @param work - Empty folder to install into

 @returns The folder that holds the installed program, which the caller puts on `PATH`

 @throws {@link StepExitError} With status 1 for a lock without the package's version or program, with 127 when `npm` is
   not on `PATH`, or with the status of the failing installer or program

 @example
 ```ts
 const binFolder = await installNpmTool({ lock, tool: 'pagefind', npmPackage: 'pagefind', work, },);
 ```
 */
export async function installNpmTool(
  {
    lock,
    tool,
    npmPackage,
    work,
  }: {
    readonly lock: unknown;
    readonly tool: string;
    readonly npmPackage: string;
    readonly work: string;
  },
): Promise<string> {
  /**
   Lock row id of the package this tool installs.
   */
  const row = `npm:${npmPackage}`;
  // Both fields are read before anything is installed, so a lock that names no version or no program fails the step
  // instead of after the download.
  /**
   The version the lock records for the package.
   */
  const version = lockedVersion({
    lock,
    row,
  },);
  /**
   The program the package's row names.
   */
  const program = lockedProgram({
    lock,
    row,
  },);
  /**
   Folder the package is installed into, inside this step's own temporary folder.
   */
  const prefix = join(
    work,
    'npm-prefix',
  );
  await installPackage({
    arguments_: [
      ...NPM_FLAGS,
      prefix,
      `${npmPackage}@${version}`,
    ],
  },);
  /**
   Where the installer leaves the package's programs.
   */
  const binFolder = join(
    prefix,
    'bin',
  );
  await runProgramOrEnd({
    file: join(
      binFolder,
      program,
    ),
    args: ['--version',],
    cwd: process.cwd(),
  },);
  /**
   What else this tool needs beyond its package, empty for a tool whose package is the whole install.
   */
  const afterInstall = POST_INSTALL_ARGUMENTS.get(tool,) ?? [];
  if (afterInstall.length > 0) {
    await runProgramOrEnd({
      file: join(
        binFolder,
        program,
      ),
      args: [...afterInstall,],
      cwd: process.cwd(),
    },);
  }
  return binFolder;
}

//endregion Installing one tool

//region Linking a tool the workspace holds

/**
 Downloads the program of a package the workspace's install holds, puts a link to its command-line file under the tool's
 name, and proves the linked program runs.

 @param tool - Name from {@link WORKSPACE_NPM_TOOLS}, which the link takes

 @param source - Where the package stands and which of its files run, the value of that name

 @param binDirectory - Folder that receives the link

 @returns The folder that holds the link, which the caller puts on `PATH`

 @throws {@link StepExitError} With status 1 when the workspace's install holds no such package, or with the status of the
   failing script or program

 @example
 ```ts
 const binFolder = await installWorkspaceNpmTool({ tool: 'electron', source, binDirectory, },);
 ```
 */
export async function installWorkspaceNpmTool(
  {
    tool,
    source,
    binDirectory,
  }: {
    readonly tool: string;
    readonly source: WorkspaceNpmTool;
    readonly binDirectory: string;
  },
): Promise<string> {
  /**
   The package as the workspace member sees it, a link into pnpm's store.
   */
  const packageFolder = join(
    process.cwd(),
    source.dependingFolder,
    'node_modules',
    source.npmPackage,
  );
  /**
   The file that starts the program.
   */
  const program = join(
    packageFolder,
    source.program,
  );
  if (!(await pathFacts(program,)).isFile) {
    sayOnStandardError(
      `::error::repo-tools-setup: ${tool} comes from the workspace's own install, and ${program} is not there. Run ./.github/actions/pants-setup with its dependency install before this step in the same job.`,
    );
    throw new StepExitError(1,);
  }
  // The script is run with the Node running this step, as the package's own command-line file runs it.
  await runProgramOrEnd({
    file: process.execPath,
    args: [join(
      packageFolder,
      source.installScript,
    ),],
    cwd: process.cwd(),
  },);
  /**
   The name on `PATH`.
   */
  const command = join(
    binDirectory,
    tool,
  );
  // A job may run the step twice, and `symlink` refuses a name an earlier run left.
  await rm(
    command,
    { force: true, },
  );
  await symlink(
    program,
    command,
  );
  await runProgramOrEnd({
    file: command,
    args: ['--version',],
    cwd: process.cwd(),
  },);
  return binDirectory;
}

//endregion Linking a tool the workspace holds
