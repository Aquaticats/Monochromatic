/**
 Integration test for the one-time credential migration across the start files of every shell.

 The test builds a disposable home with an encrypted store and old provider-key exports in bash, zsh, fish and
 PowerShell 7, runs the built `migrate.mjs` there, and checks the rewritten files, backups, output and real shells.

 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  readFile,
  readdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  createIdentityFixture,
  writeEncryptedStore,
} from './config-store-fixture.ts';

//region Fixtures

/**
 Stand-in Exa key written into every old start-file shape.
 */
const EXA_SENTINEL = 'migrate-shell-exa-sentinel';

/**
 Stand-in Linkup key written into every old start-file shape.
 */
const LINKUP_SENTINEL = 'migrate-shell-linkup-sentinel';

/**
 Path to the built migration entry.
 */
const MIGRATE_ENTRY = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'migrate.mjs',
);

/**
 Relative paths of the shell start files the test writes.
 */
const FILES = {
  bashrc: '.bashrc',
  zshrc: '.zshrc',
  fishConfig: '.config/fish/config.fish',
  fishConfD: '.config/fish/conf.d/old-linkup.fish',
  pwshProfile: '.config/powershell/Microsoft.PowerShell_profile.ps1',
} as const;

/**
 Original text written to each shell start file, with unrelated lines kept.
 */
const OLD_FILE_TEXTS = {
  bashrc: `export EXA_API_KEY='${EXA_SENTINEL}'\nexport LINKUP_API_KEY='${LINKUP_SENTINEL}'\nexport PATH="$HOME/bin:$PATH"\n`,
  zshrc: `export EXA_API_KEY='${EXA_SENTINEL}'\ntypeset -x LINKUP_API_KEY='${LINKUP_SENTINEL}'\nexport ZSH_KEEP='keep'\n`,
  fishConfig: `set -gx EXA_API_KEY '${EXA_SENTINEL}'\nset -gx FISH_KEEP keep\n`,
  fishConfD: `set --export LINKUP_API_KEY '${LINKUP_SENTINEL}'\nset -gx CONF_D_KEEP keep\n`,
  pwshProfile: `$env:EXA_API_KEY = '${EXA_SENTINEL}'\n$env:LINKUP_API_KEY = "${LINKUP_SENTINEL}"\n$env:PWSH_KEEP = 'keep'\n`,
} as const;

/**
 Write one fixture file after making its parent folders.

 @param path - destination path

 @param text - file contents

 @param mode - mode bits when the file should be private
 */
async function writeFixtureFile(path: string, text: string, mode?: number,): Promise<void> {
  await mkdir(dirname(path,), { recursive: true, },);
  await writeFile(path, text, 'utf8',);
  if (mode !== undefined)
    await chmod(path, mode,);
}

/**
 Run the built migration entry against a disposable home.

 @param fixtureRoot - working folder

 @param env - child environment

 @returns standard output of the migration
 */
function runMigration({ fixtureRoot, env, }: {
  readonly fixtureRoot: string;
  readonly env: NodeJS.ProcessEnv;
},): string {
  return execFileSync(
    process.execPath,
    [MIGRATE_ENTRY,],
    {
      cwd: fixtureRoot,
      env,
      encoding: 'utf8',
    },
  );
}

//endregion Fixtures

await describe({
  name: 'credential migration in every shell start file',
  children: [
    it({
      name: 'cleans, backs up and pins all shell start files, names every changed file and loads in each real shell',
      fn: async () => {
        await using fixture = await createIdentityFixture();
        /**
         Disposable home for this test.
         */
        const home = join(fixture.root, 'home',);
        /**
         Path of the old plaintext Pi config.
         */
        const piConfigPath = join(home, '.pi', 'agent', 'extensions', 'pi-search-fetch.json',);
        /**
         Original text of the Pi config before migration.
         */
        const oldPiConfig = JSON.stringify({
          exaApiKey: EXA_SENTINEL,
          linkupApiKey: LINKUP_SENTINEL,
          blocklist: ['badwikipedia.invalid',],
        },);
        await writeFixtureFile(piConfigPath, oldPiConfig, 0o600,);
        /**
         Synthetic encrypted store.
         */
        const encrypted = await writeEncryptedStore({
          root: fixture.root,
          identityPath: fixture.identityPath,
          values: { OTHER: 'keep-other-sentinel', },
        },);
        /**
         Absolute path of each shell start file.
         */
        const paths = {
          bashrc: join(home, FILES.bashrc,),
          zshrc: join(home, FILES.zshrc,),
          fishConfig: join(home, FILES.fishConfig,),
          fishConfD: join(home, FILES.fishConfD,),
          pwshProfile: join(home, FILES.pwshProfile,),
        } as const;
        await writeFixtureFile(paths.bashrc, OLD_FILE_TEXTS.bashrc,);
        await writeFixtureFile(paths.zshrc, OLD_FILE_TEXTS.zshrc, 0o600,);
        await writeFixtureFile(paths.fishConfig, OLD_FILE_TEXTS.fishConfig,);
        await writeFixtureFile(paths.fishConfD, OLD_FILE_TEXTS.fishConfD,);
        await writeFixtureFile(paths.pwshProfile, OLD_FILE_TEXTS.pwshProfile,);
        /**
         Ciphertext of the store before migration, to match its backup copy.
         */
        const oldStore = await readFile(encrypted.storePath, 'utf8',);
        /**
         Child environment that keeps host start-file paths and Pi profile settings out.
         */
        const migrationEnvironment: NodeJS.ProcessEnv = {
          ...process.env,
          HOME: home,
          XDG_CONFIG_HOME: join(home, '.config',),
          ZDOTDIR: '',
          PI_CODING_AGENT_DIR: '',
          SOPS_AGE_KEY_FILE: fixture.identityPath,
          ENV_LOCAL_JSON_PATH: encrypted.storePath,
        };
        /**
         Output printed by the migration.
         */
        const output = runMigration({
          fixtureRoot: fixture.root,
          env: migrationEnvironment,
        },);
        /**
         Rewritten content of each start file.
         */
        const texts = {
          bashrc: await readFile(paths.bashrc, 'utf8',),
          zshrc: await readFile(paths.zshrc, 'utf8',),
          fishConfig: await readFile(paths.fishConfig, 'utf8',),
          fishConfD: await readFile(paths.fishConfD, 'utf8',),
          pwshProfile: await readFile(paths.pwshProfile, 'utf8',),
        } as const;
        /**
         Every mismatch found by the checks below, so one red run names them all.
         */
        const mismatches: string[] = [];
        /**
         Record one failed check by name.

         @param condition - what the migration must satisfy

         @param message - what failed when the condition is false
         */
        function check(condition: boolean, message: string,): void {
          if (!condition)
            mismatches.push(message,);
        }
        /**
         Expected pin line for bash and zsh.
         */
        const posixPin = `export ENV_LOCAL_JSON_PATH='${encrypted.storePath}'`;
        /**
         Expected pin line for fish.
         */
        const fishPin = `set -gx ENV_LOCAL_JSON_PATH '${encrypted.storePath}'`;
        /**
         Expected pin line for PowerShell.
         */
        const pwshPin = `$env:ENV_LOCAL_JSON_PATH = '${encrypted.storePath}'`;

        check(texts.bashrc.includes(posixPin,), 'bashrc pins the store path',);
        check(texts.zshrc.includes(posixPin,), 'zshrc pins the store path',);
        check(texts.fishConfig.includes(fishPin,), 'fish config.fish pins the store path',);
        check(texts.fishConfD.includes(fishPin,), 'fish conf.d file pins the store path',);
        check(texts.pwshProfile.includes(pwshPin,), 'PowerShell profile pins the store path',);
        for (const [shell, text,] of Object.entries(texts,)) {
          check(!text.includes(EXA_SENTINEL,), `${shell} still holds the Exa key`,);
          check(!text.includes(LINKUP_SENTINEL,), `${shell} still holds the Linkup key`,);
          check(!text.includes('EXA_API_KEY=',), `${shell} still exports EXA_API_KEY`,);
          check(!text.includes('LINKUP_API_KEY=',), `${shell} still exports LINKUP_API_KEY`,);
        }
        check(texts.zshrc.includes(`export ZSH_KEEP='keep'`,), 'zshrc keeps an unrelated line',);
        check(texts.fishConfig.includes('set -gx FISH_KEEP keep',), 'fish config.fish keeps an unrelated line',);
        check(texts.fishConfD.includes('set -gx CONF_D_KEEP keep',), 'fish conf.d file keeps an unrelated line',);
        check(texts.pwshProfile.includes(`$env:PWSH_KEEP = 'keep'`,), 'PowerShell profile keeps an unrelated line',);
        check(((await stat(paths.zshrc,)).mode & 0o777) === 0o600, 'zshrc mode stays 0600',);
        for (const relativePath of Object.values(FILES,)) {
          check(output.includes(relativePath,), `output names changed file ${relativePath}`,);
        }
        check(!output.includes(EXA_SENTINEL,), 'output holds no Exa key value',);
        check(!output.includes(LINKUP_SENTINEL,), 'output holds no Linkup key value',);
        check(
          (await readFile(piConfigPath, 'utf8',)) === `${JSON.stringify({ blocklist: ['badwikipedia.invalid',], }, null, 2,)}\n`,
          'Pi config keeps only the blocklist',
        );
        /**
         Backup folder the migration created under the disposable home.
         */
        const backupFolders = await readdir(join(home, 'temp', 'agent',),);
        check(backupFolders.length === 1, 'migration creates one backup folder',);
        /**
         Backup folder path.
         */
        const backupFolder = join(home, 'temp', 'agent', backupFolders[0] ?? '',);
        /**
         Text of every backup copy.
         */
        const backupTexts = await Promise.all((await readdir(backupFolder,)).map(async function readBackup(name,) {
          return await readFile(join(backupFolder, name,), 'utf8',);
        },),);
        for (const [name, original,] of [
          ['bashrc', OLD_FILE_TEXTS.bashrc,],
          ['zshrc', OLD_FILE_TEXTS.zshrc,],
          ['fish config.fish', OLD_FILE_TEXTS.fishConfig,],
          ['fish conf.d file', OLD_FILE_TEXTS.fishConfD,],
          ['PowerShell profile', OLD_FILE_TEXTS.pwshProfile,],
          ['Pi config', oldPiConfig,],
          ['store', oldStore,],
        ] as const) {
          check(backupTexts.includes(original,), `backup set holds the original ${name}`,);
        }
        /**
         Minimal environment in which each real shell loads its own start files.
         */
        const shellEnvironment: NodeJS.ProcessEnv = {
          PATH: process.env.PATH,
          HOME: home,
          XDG_CONFIG_HOME: join(home, '.config',),
          ZDOTDIR: '',
        };
        /**
         Answer every real shell must print.
         */
        const expectedLoad = `${encrypted.storePath}|absent|absent`;
        /**
         Result printed by bash after loading the cleaned `.bashrc`.
         */
        const bash = execFileSync(
          'bash',
          [
            '--noprofile',
            '--norc',
            '-c',
            '. "$HOME/.bashrc"; printf "%s|" "$ENV_LOCAL_JSON_PATH"; if printenv EXA_API_KEY >/dev/null; then printf present; else printf absent; fi; printf "|"; if printenv LINKUP_API_KEY >/dev/null; then printf present; else printf absent; fi',
          ],
          { env: shellEnvironment, encoding: 'utf8', timeout: 60_000, },
        );
        /**
         Result printed by zsh after loading the cleaned `.zshrc`.
         */
        const zsh = execFileSync(
          'zsh',
          [
            '-f',
            '-c',
            '. "$HOME/.zshrc"; printf "%s|" "$ENV_LOCAL_JSON_PATH"; if printenv EXA_API_KEY >/dev/null; then printf present; else printf absent; fi; printf "|"; if printenv LINKUP_API_KEY >/dev/null; then printf present; else printf absent; fi',
          ],
          { env: shellEnvironment, encoding: 'utf8', timeout: 60_000, },
        );
        /**
         Result printed by fish after its own startup read `config.fish` and `conf.d`.
         */
        const fish = execFileSync(
          'fish',
          [
            '-c',
            'printf "%s|%s|%s" "$ENV_LOCAL_JSON_PATH" (set -q EXA_API_KEY; and echo present; or echo absent) (set -q LINKUP_API_KEY; and echo present; or echo absent)',
          ],
          { env: shellEnvironment, encoding: 'utf8', timeout: 60_000, },
        );
        /**
         Result printed by pwsh after its own startup read the user profile.
         */
        const pwsh = execFileSync(
          'pwsh',
          [
            '-Command',
            'Write-Output ("{0}|{1}|{2}" -f $env:ENV_LOCAL_JSON_PATH, $(if ($null -eq $env:EXA_API_KEY) { "absent" } else { "present" }), $(if ($null -eq $env:LINKUP_API_KEY) { "absent" } else { "present" }))',
          ],
          { env: shellEnvironment, encoding: 'utf8', timeout: 60_000, },
        );
        check(bash === expectedLoad, `bash loaded "${bash}"`,);
        check(zsh === expectedLoad, `zsh loaded "${zsh}"`,);
        check(fish === expectedLoad, `fish loaded "${fish}"`,);
        check(pwsh.trim() === expectedLoad, `PowerShell loaded "${pwsh.trim()}"`,);
        expect(mismatches,).toEqual([],);
      },
      timeout: 600_000,
    },),
    it({
      name: 'writes a PowerShell pin line for a store path holding U+2019 that PowerShell loads back as the path',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'migrate-shell-pwsh-curly-quote-', },);
        /**
         Disposable home for this test.
         */
        const home = join(folder.path, 'home',);
        /**
         Store path holding the curly single quotation mark PowerShell 7 ends a single-quoted text at.
         */
        const storePath = join(folder.path, 'store\u2019s.env.local.json',);
        await writeFile(storePath, '{}\n', 'utf8',);
        await writeFixtureFile(
          join(home, FILES.pwshProfile,),
          `$env:PWSH_KEEP = 'keep'\n`,
        );
        runMigration({
          fixtureRoot: folder.path,
          env: {
            ...process.env,
            HOME: home,
            XDG_CONFIG_HOME: join(home, '.config',),
            ZDOTDIR: '',
            PI_CODING_AGENT_DIR: '',
            ENV_LOCAL_JSON_PATH: storePath,
          },
        },);
        /**
         Path PowerShell loaded from the profile the migration wrote.
         */
        const loaded = execFileSync(
          'pwsh',
          [
            '-Command',
            'Write-Output $env:ENV_LOCAL_JSON_PATH',
          ],
          {
            env: {
              PATH: process.env.PATH,
              HOME: home,
              XDG_CONFIG_HOME: join(home, '.config',),
            },
            encoding: 'utf8',
            timeout: 60_000,
          },
        );
        expect(loaded.trim(),).toBe(storePath,);
      },
      timeout: 600_000,
    },),
    it({
      name: 'names no file and rewrites nothing when every start file is already cleaned and pinned',
      fn: async () => {
        await using fixture = await createIdentityFixture();
        /**
         Disposable home for this test.
         */
        const home = join(fixture.root, 'home',);
        await writeFixtureFile(
          join(home, '.pi', 'agent', 'extensions', 'pi-search-fetch.json',),
          JSON.stringify({ blocklist: [], },),
          0o600,
        );
        /**
         Synthetic encrypted store.
         */
        const encrypted = await writeEncryptedStore({
          root: fixture.root,
          identityPath: fixture.identityPath,
          values: { OTHER: 'keep-other-sentinel', },
        },);
        /**
         Pinned and cleaned text of every start file.
         */
        const cleanTexts = {
          bashrc: `export ENV_LOCAL_JSON_PATH='${encrypted.storePath}'\nexport PATH="$HOME/bin:$PATH"\n`,
          zshrc: `export ENV_LOCAL_JSON_PATH='${encrypted.storePath}'\nexport ZSH_KEEP='keep'\n`,
          fishConfig: `set -gx ENV_LOCAL_JSON_PATH '${encrypted.storePath}'\nset -gx FISH_KEEP keep\n`,
          fishConfD: `set -gx ENV_LOCAL_JSON_PATH '${encrypted.storePath}'\nset -gx CONF_D_KEEP keep\n`,
          pwshProfile: `$env:ENV_LOCAL_JSON_PATH = '${encrypted.storePath}'\n$env:PWSH_KEEP = 'keep'\n`,
        } as const;
        /**
         Each cleaned start file and the text it must already hold.
         */
        const cleanPairs: readonly (readonly [string, string])[] = [
          [FILES.bashrc, cleanTexts.bashrc,],
          [FILES.zshrc, cleanTexts.zshrc,],
          [FILES.fishConfig, cleanTexts.fishConfig,],
          [FILES.fishConfD, cleanTexts.fishConfD,],
          [FILES.pwshProfile, cleanTexts.pwshProfile,],
        ];
        await Promise.all(cleanPairs.map(function writeOne(pair,) {
          const [relativePath, text,] = pair;
          return writeFixtureFile(join(home, relativePath,), text,);
        },),);
        /**
         Output printed by the migration.
         */
        const output = runMigration({
          fixtureRoot: fixture.root,
          env: {
            ...process.env,
            HOME: home,
            XDG_CONFIG_HOME: join(home, '.config',),
            ZDOTDIR: '',
            PI_CODING_AGENT_DIR: '',
            SOPS_AGE_KEY_FILE: fixture.identityPath,
            ENV_LOCAL_JSON_PATH: encrypted.storePath,
          },
        },);
        /**
         Every mismatch found by the checks below.
         */
        const mismatches: string[] = [];
        for (const relativePath of Object.values(FILES,)) {
          if (output.includes(relativePath,))
            mismatches.push(`unchanged file ${relativePath} is named`,);
        }
        const readTexts = await Promise.all(cleanPairs.map(async function readOne(pair,) {
          const [relativePath, expectedText,] = pair;
          /**
           File text after migration.
           */
          const text = await readFile(join(home, relativePath,), 'utf8',);
          return text !== expectedText ? `unchanged file ${relativePath} was rewritten` : '';
        },),);
        for (const message of readTexts) {
          if (message !== '')
            mismatches.push(message,);
        }
        expect(mismatches,).toEqual([],);
      },
      timeout: 600_000,
    },),
  ],
},);
