/**
 A key set in a start file of fish, zsh or PowerShell is masked as one from a bash start file is: the files are read where the
 variables of the person put them, and a file that is not there is no value while one that cannot be read stops the run.

 Every home here is disposable and every value is a stand-in.

 @module
 */

import { chmod, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  SecretEnvironmentUnreadableError,
  valuesInShellStartFiles,
} from '../dist/final/node/index.mjs';
import {
  makeDisposableHome,
  writeFileInHome,
} from './a-home-of-a-test-with-shell-start-files-fixture.ts';

//region Fixtures

/**
 One start file and what a run must find in it.
 */
type StartFileCase = {
  /**
   What the case is called.
   */
  readonly called: string;

  /**
   The file's path relative to the home folder.
   */
  readonly relativePath: string;

  /**
   The line the file holds.
   */
  readonly text: string;

  /**
   Variables that put the file where this case puts it, beyond the home folder.
   *
   @param home - the disposable home
   *
   @returns the environment the driver would have
   */
  readonly environment?: (params: { readonly home: string }) => Record<string, string>;

  /**
   The variable name the file sets.
   */
  readonly name: string;

  /**
   The stand-in value it sets.
   */
  readonly value: string;
};

/**
 The start files of every shell, each set in one of the ways that shell writes an exported variable.
 */
const CASES: readonly StartFileCase[] = [
  {
    called: 'fish config.fish with set -gx',
    relativePath: '.config/fish/config.fish',
    text: 'set -gx STAND_IN_FISH_TOKEN "fish config value"\n',
    name: 'STAND_IN_FISH_TOKEN',
    value: 'fish config value',
  },
  {
    called: 'fish config.fish with set --export',
    relativePath: '.config/fish/config.fish',
    text: `set --export STAND_IN_FISH_EXPORT_TOKEN 'fish export value'\n`,
    name: 'STAND_IN_FISH_EXPORT_TOKEN',
    value: 'fish export value',
  },
  {
    called: 'fish config.fish with set -Ux',
    relativePath: '.config/fish/config.fish',
    text: 'set -Ux STAND_IN_FISH_UNIVERSAL_TOKEN fish\\ universal\\ value\n',
    name: 'STAND_IN_FISH_UNIVERSAL_TOKEN',
    value: 'fish universal value',
  },
  {
    called: 'fish config.fish with export',
    relativePath: '.config/fish/config.fish',
    text: 'export STAND_IN_FISH_OLD_EXPORT_TOKEN=fish-old-export-value\n',
    name: 'STAND_IN_FISH_OLD_EXPORT_TOKEN',
    value: 'fish-old-export-value',
  },
  {
    called: 'a file of fish conf.d',
    relativePath: 'xdg/fish/conf.d/a-stand-in-token.fish',
    text: 'set -gx STAND_IN_FISH_CONF_D_TOKEN fish-conf-d-value\n',
    environment: function environmentOf({ home, },) {
      return { XDG_CONFIG_HOME: join(home, 'xdg',), };
    },
    name: 'STAND_IN_FISH_CONF_D_TOKEN',
    value: 'fish-conf-d-value',
  },
  {
    called: 'fish fish_variables with a universal exported variable',
    relativePath: 'xdg/fish/fish_variables',
    text: 'SETUVAR --export STAND_IN_FISH_VARIABLES_TOKEN:fish\\x20variables\\x20value\n',
    environment: function environmentOf({ home, },) {
      return { XDG_CONFIG_HOME: join(home, 'xdg',), };
    },
    name: 'STAND_IN_FISH_VARIABLES_TOKEN',
    value: 'fish variables value',
  },
  {
    called: 'fish config.fish under XDG_CONFIG_HOME',
    relativePath: 'xdg/fish/config.fish',
    text: 'set -gx STAND_IN_XDG_FISH_TOKEN xdg-fish-value\n',
    environment: function environmentOf({ home, },) {
      return { XDG_CONFIG_HOME: join(home, 'xdg',), };
    },
    name: 'STAND_IN_XDG_FISH_TOKEN',
    value: 'xdg-fish-value',
  },
  {
    called: 'zsh .zshrc with export',
    relativePath: '.zshrc',
    text: 'export STAND_IN_ZSH_TOKEN="zsh zshrc value"\n',
    name: 'STAND_IN_ZSH_TOKEN',
    value: 'zsh zshrc value',
  },
  {
    called: 'zsh .zshenv with export',
    relativePath: '.zshenv',
    text: `export STAND_IN_ZSH_ENV_TOKEN='zsh env value'\n`,
    name: 'STAND_IN_ZSH_ENV_TOKEN',
    value: 'zsh env value',
  },
  {
    called: 'zsh .zprofile with export',
    relativePath: '.zprofile',
    text: 'export STAND_IN_ZSH_PROFILE_TOKEN=zsh\\ profile\\ value\n',
    name: 'STAND_IN_ZSH_PROFILE_TOKEN',
    value: 'zsh profile value',
  },
  {
    called: 'zsh .zshrc under ZDOTDIR',
    relativePath: 'zdot/.zshrc',
    text: 'export STAND_IN_ZDOTDIR_TOKEN=zdotdir-value\n',
    environment: function environmentOf({ home, },) {
      return { ZDOTDIR: join(home, 'zdot',), };
    },
    name: 'STAND_IN_ZDOTDIR_TOKEN',
    value: 'zdotdir-value',
  },
  {
    called: 'PowerShell profile with a single-quoted value',
    relativePath: '.config/powershell/Microsoft.PowerShell_profile.ps1',
    text: `$env:STAND_IN_PWSH_TOKEN = 'powershell single value'\n`,
    name: 'STAND_IN_PWSH_TOKEN',
    value: 'powershell single value',
  },
  {
    called: 'PowerShell profile with a double-quoted value',
    relativePath: '.config/powershell/profile.ps1',
    text: '$env:STAND_IN_PWSH_ALL_HOSTS_TOKEN = "powershell double value"\n',
    name: 'STAND_IN_PWSH_ALL_HOSTS_TOKEN',
    value: 'powershell double value',
  },
  {
    called: 'PowerShell profile under XDG_CONFIG_HOME',
    relativePath: 'xdg/powershell/Microsoft.PowerShell_profile.ps1',
    text: `$env:STAND_IN_XDG_PWSH_TOKEN = 'xdg powershell value'\n`,
    environment: function environmentOf({ home, },) {
      return { XDG_CONFIG_HOME: join(home, 'xdg',), };
    },
    name: 'STAND_IN_XDG_PWSH_TOKEN',
    value: 'xdg powershell value',
  },
];

/**
 Names a read found, by the stand-in value they carry.

 @param read - what reading the start files gave

 @returns the value by the variable name a marker gives it
 */
function valuesByName(read: Awaited<ReturnType<typeof valuesInShellStartFiles>>,): ReadonlyMap<string, string> {
  return new Map(read.values.map(function entryOf(value,) {
    return [value.name, value.value,] as const;
  },),);
}

/**
 Says whether a read found the variable under its start file and held its value.

 @param read - what reading the start files gave

 @param name - the variable's own name

 @param value - the stand-in value
 */
function expectTheValue(read: Awaited<ReturnType<typeof valuesInShellStartFiles>>, name: string, value: string,): void {
  /**
   The values found, by the name a marker gives each.
   */
  const found = valuesByName(read,);
  /**
   The names that end in the variable's own name.
   */
  const names = [...found.keys(),].filter(function endsWithVariable(candidate,) {
    return candidate.endsWith(` ${name}`,);
  },);
  expect(names.length,).toBeGreaterThan(0,);
  expect(names.map(function valueOf(candidate,) {
    return found.get(candidate,);
  },),).toContain(value,);
}

//endregion Fixtures

await describe({
  name: 'a key in a start file of every shell',
  children: [
    ...CASES.map(function eachCase(testCase,) {
      return it({
        name: `reads ${testCase.called}`,
        fn: async () => {
          await using home = await makeDisposableHome({ prefix: 'pi-shell-start-file-', },);
          await writeFileInHome({
            home: home.path,
            relativePath: testCase.relativePath,
            text: testCase.text,
          },);
          /**
           What reading the start files gave.
           */
          const read = await valuesInShellStartFiles({
            home: home.path,
            environment: testCase.environment?.({ home: home.path, },) ?? {},
          },);
          expectTheValue(read, testCase.name, testCase.value,);
        },
      },);
    },),
    it({
      name: 'reads zsh files from ZDOTDIR instead of the home folder when ZDOTDIR is set',
      fn: async () => {
        await using home = await makeDisposableHome({ prefix: 'pi-shell-zdotdir-', },);
        await writeFileInHome({
          home: home.path,
          relativePath: '.zshrc',
          text: 'export STAND_IN_HOME_ZSH_TOKEN=home-zsh-value\n',
        },);
        await writeFileInHome({
          home: home.path,
          relativePath: 'zdot/.zshrc',
          text: 'export STAND_IN_ZDOT_ZSH_TOKEN=zdot-zsh-value\n',
        },);
        /**
         What reading gave with ZDOTDIR set.
         */
        const read = await valuesInShellStartFiles({
          home: home.path,
          environment: { ZDOTDIR: join(home.path, 'zdot',), },
        },);
        expectTheValue(read, 'STAND_IN_ZDOT_ZSH_TOKEN', 'zdot-zsh-value',);
        expect(read.values.some(function holdsHomeFile(value,) {
          return value.name.endsWith(' STAND_IN_HOME_ZSH_TOKEN',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'treats absent files of every shell as no values',
      fn: async () => {
        await using home = await makeDisposableHome({ prefix: 'pi-shell-absent-', },);
        /**
         What reading an empty home gave.
         */
        const read = await valuesInShellStartFiles({
          home: home.path,
          environment: {},
        },);
        expect(read.values,).toEqual([],);
        expect(read.unread,).toEqual([],);
      },
    },),
    it({
      name: 'stops the run when a start file of fish is there and cannot be read',
      fn: async () => {
        await using home = await makeDisposableHome({ prefix: 'pi-shell-unreadable-', },);
        /**
         A fish start file the operating system refuses to read.
         */
        const path = await writeFileInHome({
          home: home.path,
          relativePath: '.config/fish/config.fish',
          text: 'set -gx STAND_IN_UNREADABLE_TOKEN=a-value\n',
        },);
        await chmod(path, 0o000,);
        await expect(valuesInShellStartFiles({
          home: home.path,
          environment: {},
        },),).rejects.toBeInstanceOf(SecretEnvironmentUnreadableError,);
      },
    },),
    it({
      name: 'stops the run when a profile of PowerShell is there and cannot be read',
      fn: async () => {
        await using home = await makeDisposableHome({ prefix: 'pi-shell-profile-unreadable-', },);
        /**
         A PowerShell profile the operating system refuses to read.
         */
        const path = await writeFileInHome({
          home: home.path,
          relativePath: '.config/powershell/Microsoft.PowerShell_profile.ps1',
          text: `$env:STAND_IN_UNREADABLE_PWSH_TOKEN = 'a-value'\n`,
        },);
        await chmod(path, 0o000,);
        await expect(valuesInShellStartFiles({
          home: home.path,
          environment: {},
        },),).rejects.toBeInstanceOf(SecretEnvironmentUnreadableError,);
      },
    },),
  ],
},);
