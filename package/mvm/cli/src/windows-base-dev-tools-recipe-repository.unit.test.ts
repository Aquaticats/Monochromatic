/**
 The Windows dev-tools recipe reads the repository's lock pins, records a digest
 over the pins, the plain template and the script, and writes a PowerShell script
 that verifies every archive, puts the tools on the machine Path, enables long
 paths and writes a marker naming the digest and every release.

 Every case uses stand-in metadata only: a copied lock file in a disposable
 folder and made-up template bytes. No download, Windows guest or real lock file
 is touched.
 
 @module
 */

import {
  type SpawnSyncReturns,
  spawnSync,
} from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import { gitFixture, } from './fixture.pushed-commit.ts';

//region Disposable home

/**
 Disposable home for this process so the package's paths live in the scratch
 folder.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-windows-dev-tools-recipe-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  GIT_WINDOWS_RELEASE,
  GIT_WINDOWS_SHA256,
  GIT_WINDOWS_URL,
  MINGW_WINDOWS_RELEASE,
  MINGW_WINDOWS_SHA256,
  MINGW_WINDOWS_URL,
  POWERSHELL_WINDOWS_RELEASE,
  POWERSHELL_WINDOWS_SHA256,
  POWERSHELL_WINDOWS_URL,
  RUN_COMMIT_FETCH_BOUNDS,
  RUSTUP_WINDOWS_RELEASE,
  RUSTUP_WINDOWS_SHA256,
  RUSTUP_WINDOWS_URL,
  VC_REDIST_WINDOWS_RELEASE,
  VC_REDIST_WINDOWS_SHA256,
  VC_REDIST_WINDOWS_URL,
  WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,
  WINDOWS_DEV_TOOLS_MANIFEST_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,
  WINDOWS_DEV_TOOLS_ROOT,
  windowsBaseDevToolsRecipeOf,
  windowsDevToolsPinsOf,
  windowsDevToolsRecipeOf,
  windowsDevToolsScriptTemplateOf,
} = mvm;

//endregion Disposable home

//region Fixtures

/**
 Releases the stand-in lock names, so the script and digest assertions never
 depend on the repository's changing lock.
 */
const LOCK_NODE_RELEASE = '99.1.2';
const LOCK_PNPM_RELEASE = '98.3.4';
const LOCK_NEXTEST_RELEASE = '0.8.7';
const LOCK_RUST_RELEASE = 'nightly-2099-01-02';
/**
 Hexadecimal characters in a sha256 hex digest.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Hexadecimal characters in a recipe digest.
 */
const RECIPE_DIGEST_HEX_LENGTH = 32;

/**
 Characters a lower-case hexadecimal digest holds.
 */
const LOWER_HEX_CHARACTERS = '0123456789abcdef';

const LOCK_RUST_COMPONENTS = [
  'clippy',
  'llvm-tools',
  'rust-src',
  'rustc-dev',
  'rustfmt',
] as const;

/**
 One lock text with every field `readToolchainPins` reads.

 @param nodeRelease - node version word in the lock

 @param pnpmRelease - pnpm version word in the lock

 @returns lock file text

 @example
 ```ts
 const lockText = lockTextOf({ nodeRelease: '99.1.2', pnpmRelease: '98.3.4' });
 ```
 */
function lockTextOf({
  nodeRelease,
  pnpmRelease,
}: {
  readonly nodeRelease: string;
  readonly pnpmRelease: string;
},): string {
  return JSON.stringify({
    tools: {
      'android-sdk': {
        artifacts: {
          'linux-x64': {
            sha256: 'e'.repeat(64,),
            url: 'https://example.invalid/android-commandlinetools.zip',
          },
        },
        env: {
          ANDROID_HOME: 'android-sdk/24.0',
          ANDROID_SDK_ROOT: 'android-sdk/24.0',
        },
        options: {
          androidPackages: ['platform-tools',],
        },
        version: '24.0',
      },
      'cargo:cargo-nextest': {
        version: LOCK_NEXTEST_RELEASE,
      },
      'cargo:monochromatic-lint': {
        artifacts: {
          'linux-x64': {
            sha256: 'b'.repeat(64,),
            url: 'https://example.invalid/linter.tar.gz',
          },
        },
        version: '1.2.3',
      },
      java: {
        artifacts: {
          'linux-x64': {
            sha256: 'd'.repeat(64,),
            url: 'https://example.invalid/java.tar.gz',
          },
        },
        env: {
          JAVA_HOME: 'java/temurin-21.0.13.1+2.0.LTS',
        },
        version: 'temurin-21.0.13.1+2.0.LTS',
      },
      node: {
        artifacts: {
          'linux-x64': {
            sha256: 'a'.repeat(64,),
            url: 'https://example.invalid/node.tar.gz',
          },
        },
        version: nodeRelease,
      },
      pants: {
        artifacts: {
          'linux-x64': {
            sha256: 'f'.repeat(64,),
            url: 'https://example.invalid/pants',
          },
        },
        version: '2.33.2',
      },
      pnpm: {
        artifacts: {
          'linux-x64': {
            sha256: 'c'.repeat(64,),
            url: 'https://example.invalid/pnpm.tar.gz',
          },
        },
        version: pnpmRelease,
      },
      rust: {
        options: {
          rustComponents: [...LOCK_RUST_COMPONENTS,],
        },
        version: LOCK_RUST_RELEASE,
      },
    },
  },);
}

/**
 Writes one disposable lock root with a plain template beside it.

 @param nodeRelease - node release word in the lock

 @param templateBytes - bytes of the stand-in plain template

 @param templateName - file name of the stand-in plain template

 @returns folder holding the lock and template and the template path

 @example
 ```ts
 const { root, templatePath } = await writeProject({ nodeRelease: '99.1.2', templateBytes: 'plain\n', templateName: 'template-windows.qcow2' });
 ```
 */
async function writeProject({
  nodeRelease,
  nodeReleaseForPnpm = nodeRelease,
  templateBytes,
  templateName,
}: {
  readonly nodeRelease: string;
  readonly nodeReleaseForPnpm?: string;
  readonly templateBytes: string;
  readonly templateName: string;
},): Promise<{ readonly root: string; readonly templatePath: string; }> {
  /**
   Folder for this project's lock and template.
   */
  const root = await mkdtemp(join(
    home,
    'project-',
  ),);
  await mkdir(root, { recursive: true, },);
  /**
   Plain template path.
   */
  const templatePath = join(root, templateName,);
  await writeFile(templatePath, templateBytes,);
  await writeFile(
    join(root, 'chromapm.lock.json',),
    lockTextOf({
      nodeRelease,
      pnpmRelease: nodeReleaseForPnpm,
    },),
  );
  return {
    root,
    templatePath,
  };
}

/**
 Whether a text is exactly lower-case hexadecimal characters of one length.

 @param length - number of characters expected

 @param text - text to check

 @returns true when every character is lower-case hexadecimal of that length

 @example
 ```ts
 isLowerHexOfLength({ length: 3, text: 'abc' }); // true
 ```
 */
function isLowerHexOfLength({
  length,
  text,
}: {
  readonly length: number;
  readonly text: string;
},): boolean {
  const characters = Array.from(text,);
  return (characters.length === length)
    && characters.every(function isLowerHex(character,) {
      return LOWER_HEX_CHARACTERS.includes(character,);
    },);
}

/**
 File name of the pnpm Windows x64 archive in its GitHub release.
 */
const PNPM_WINDOWS_ARCHIVE_NAME = 'pnpm-win32-x64.zip';

/**
 One PowerShell function from the generated install script, copied with its
 closing brace at column zero.

 @param name - the function's name

 @param script - the generated install script

 @returns the function's definition

 @throws Error when the script does not hold the function
 */
function powerShellFunctionOf({
  name,
  script,
}: {
  readonly name: string;
  readonly script: string;
},): string {
  const marker = `function ${name} {`;
  const start = script.indexOf(marker,);
  if (start === (-1)) throw new Error(`the install script defines no ${name} function`,);
  const end = script.indexOf('\n}', start,);
  if (end === (-1)) throw new Error(`the ${name} function has no closing brace`,);
  return script.slice(
    start,
    end + 2,
  );
}

/**
 Runs the generated Get-GitHubAssetDigest function in pwsh over one release
 answer.

 The answer is a stand-in shaped like GitHub's REST release answer: an `assets`
 array whose entries carry `name` and `digest`.

 @param answer - the JSON value the function receives as text

 @param script - the generated install script holding the function

 @returns the pwsh process result
 */
async function runGitHubAssetDigestInPwsh({
  answer,
  script,
}: {
  readonly answer: unknown;
  readonly script: string;
},) {
  const folder = await mkdtemp(join(
    home,
    'pwsh-',
  ),);
  const file = join(folder, 'call.ps1',);
  const text = [
    powerShellFunctionOf({ name: 'Get-GitHubAssetDigest', script, },),
    '$answer = @\'',
    JSON.stringify(answer, undefined, 2,),
    '\'@',
    `Get-GitHubAssetDigest -Text $answer -Archive '${PNPM_WINDOWS_ARCHIVE_NAME}' -Tool 'pnpm' -Release '${LOCK_PNPM_RELEASE}'`,
  ].join('\n',);
  await writeFile(file, text, 'utf8',);
  return spawnSync(
    'pwsh',
    [
      '-NoLogo',
      '-NoProfile',
      '-NonInteractive',
      '-File',
      file,
    ],
    {
      encoding: 'utf8',
      timeout: 30_000,
    },
  );
}

/**
 One text as a PowerShell single-quoted literal.

 @param value - text to quote

 @returns quoted literal
 */
function powerShellQuotedOf(value: string,): string {
  return `'${value.replaceAll("'", "''")}'`;
}

/**
 Runs the generated repository object function in pwsh over one local remote.

 @param options - generated recipe script and the remote address

 @returns process result, store path and URL file path
 */
async function runRepositoryObjectsInPwsh({
  gitProgram = standingGitProgram,
  script,
  url,
}: {
  readonly gitProgram?: string;
  readonly script: string;
  readonly url: string;
},): Promise<{
  readonly ran: SpawnSyncReturns<string>;
  readonly store: string;
  readonly urlFile: string;
}> {
  const folder = await mkdtemp(join(home, 'pwsh-repository-',),);
  const store = join(folder, 'store.git',);
  const urlFile = join(folder, 'store-url',);
  const file = join(folder, 'call.ps1',);
  const text = [
    powerShellFunctionOf({ name: 'Invoke-MvmNative', script, },),
    powerShellFunctionOf({ name: 'Get-RepositoryObjects', script, },)
      .replaceAll('git.exe', gitProgram,),
    `Get-RepositoryObjects -Store ${powerShellQuotedOf(store,)} -UrlFile ${powerShellQuotedOf(urlFile,)} -Url ${powerShellQuotedOf(url,)}`,
  ].join('\n',);
  await writeFile(file, text, 'utf8',);
  const ran = spawnSync(
    'pwsh',
    ['-NoLogo', '-NoProfile', '-NonInteractive', '-File', file,],
    {
      encoding: 'utf8',
      env: {
        ...fixtureGitEnvironment(),
        HOME: folder,
        PATH: process.env.PATH ?? '',
      },
      timeout: 30_000,
    },
  );
  return {
    ran,
    store,
    urlFile,
  };
}

/**
 Builds the Hyper-V recipe for one stand-in plain template.

 @param options - lock folder, template path and template file name

 @returns Hyper-V recipe
 */
async function hyperVRecipeOf({
  root,
  templateName,
  templatePath,
}: {
  readonly root: string;
  readonly templateName: string;
  readonly templatePath: string;
},): Promise<{
  readonly digest: string;
  readonly script: string;
}> {
  const recipe = await windowsBaseDevToolsRecipeOf({
    plain: {
      fileName: templateName,
      size: (await stat(templatePath,)).size,
    },
    root,
  },);
  if ((typeof recipe) === 'symbol')
    throw new Error('the checkout holds no Hyper-V recipe',);
  return recipe;
}

//endregion Fixtures

await describe({
  name: 'the Windows dev tools recipe and pins',
  concurrency: 1,
  children: [
    it({
      name: 'puts the repository step only in the Hyper-V recipe and not in the libvirt recipe',
      fn: async () => {
        const templateName = 'template-windows.qcow2';
        const { root, templatePath, } = await writeProject({
          nodeRelease: LOCK_NODE_RELEASE,
          nodeReleaseForPnpm: LOCK_PNPM_RELEASE,
          templateBytes: 'plain template\n',
          templateName,
        },);
        const libvirt = await windowsDevToolsRecipeOf({
          plainTemplatePath: templatePath,
          root,
        },);
        const hyperV = await hyperVRecipeOf({ root, templateName, templatePath, },);
        for (const marker of [
          'Get-RepositoryObjects',
          WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,
          WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,
          WINDOWS_DEV_TOOLS_REPOSITORY_URL,
        ]) {
          expect(hyperV.script,).toContain(marker,);
          expect(libvirt.script,).not.toContain(marker,);
        }
        expect(hyperV.digest,).not.toBe(libvirt.digest,);
      },
    },),
    it({
      name: 'stores repository objects from the recorded remote in pwsh',
      fn: async () => {
        const templateName = 'template-windows.qcow2';
        const { root, templatePath, } = await writeProject({
          nodeRelease: LOCK_NODE_RELEASE,
          nodeReleaseForPnpm: LOCK_PNPM_RELEASE,
          templateBytes: 'plain template\n',
          templateName,
        },);
        const { script, } = await hyperVRecipeOf({ root, templateName, templatePath, },);
        expect(script,).toContain(WINDOWS_DEV_TOOLS_REPOSITORY_URL,);
        expect(script,).toContain(WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,);
        expect(script,).toContain(WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,);
        const fixture = await gitFixture();
        const result = await runRepositoryObjectsInPwsh({ script, url: fixture.bare, },);
        if (result.ran.status !== 0)
          throw new Error(`repository step failed: ${result.ran.stderr}`,);
        expect(result.ran.status,).toBe(0,);
        expect(result.ran.stdout,).toContain('mvm dev tools: stored repository objects',);
        expect(existsSync(result.store,),).toBe(true,);
        expect(await readFile(result.urlFile, 'utf8',),).toBe(fixture.bare,);
        expect(await readFile(join(result.store, 'FETCH_HEAD',), 'utf8',),).toContain(fixture.commit,);
      },
    },),
    it({
      name: 'continues and leaves no store when only the repository fetch fails in pwsh',
      fn: async () => {
        const templateName = 'template-windows.qcow2';
        const { root, templatePath, } = await writeProject({
          nodeRelease: LOCK_NODE_RELEASE,
          nodeReleaseForPnpm: LOCK_PNPM_RELEASE,
          templateBytes: 'plain template\n',
          templateName,
        },);
        const { script, } = await hyperVRecipeOf({ root, templateName, templatePath, },);
        const fixture = await gitFixture();
        const result = await runRepositoryObjectsInPwsh({
          script,
          url: join(fixture.root, 'missing-origin.git',),
        },);
        expect(result.ran.status,).toBe(0,);
        expect(result.ran.stdout,).toContain('repository objects not stored',);
        expect(existsSync(result.store,),).toBe(false,);
        expect(existsSync(result.urlFile,),).toBe(false,);
      },
    },),
    it({
      name: 'bounds the Hyper-V repository fetch with the setup low-speed abort in pwsh',
      fn: async () => {
        const templateName = 'template-windows.qcow2';
        const { root, templatePath, } = await writeProject({
          nodeRelease: LOCK_NODE_RELEASE,
          nodeReleaseForPnpm: LOCK_PNPM_RELEASE,
          templateBytes: 'plain template\n',
          templateName,
        },);
        const { script, } = await hyperVRecipeOf({ root, templateName, templatePath, },);
        const fixture = await gitFixture();
        const wrapperFolder = await mkdtemp(join(home, 'pwsh-git-',),);
        const wrapperPath = join(wrapperFolder, 'git',);
        const logPath = join(wrapperFolder, 'fetch-env.json',);
        const wrapper = [
          `#!${process.execPath}`,
          "const { writeFileSync } = require('node:fs');",
          "const { spawnSync } = require('node:child_process');",
          'const args = process.argv.slice(2);',
          "if (args.includes('fetch')) {",
          `  writeFileSync(${JSON.stringify(logPath,)}, JSON.stringify({`,
          '    limit: process.env.GIT_HTTP_LOW_SPEED_LIMIT,',
          '    time: process.env.GIT_HTTP_LOW_SPEED_TIME,',
          '  }));',
          '}',
          `const result = spawnSync(${JSON.stringify(standingGitProgram,)}, args, { stdio: 'inherit' });`,
          'process.exit(result.status ?? 1);',
          '',
        ].join('\n',);
        await writeFile(wrapperPath, wrapper, 'utf8',);
        await chmod(wrapperPath, 0o700,);
        const result = await runRepositoryObjectsInPwsh({
          gitProgram: wrapperPath,
          script,
          url: fixture.bare,
        },);
        if (result.ran.status !== 0)
          throw new Error(`repository step failed: ${result.ran.stderr}`,);
        expect(result.ran.status,).toBe(0,);
        const logged = JSON.parse(await readFile(logPath, 'utf8',),) as Readonly<Record<string, unknown>>;
        expect(logged.limit,).toBe(String(RUN_COMMIT_FETCH_BOUNDS.localLowSpeedLimitBytesPerSecond,),);
        expect(logged.time,).toBe(String(RUN_COMMIT_FETCH_BOUNDS.lowSpeedTimeSeconds,),);
      },
    },),
  ],
},);

await rm(
  home,
  {
    force: true,
    recursive: true,
  },
);
