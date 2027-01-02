/**
 Controls for our Git program being the `git` a `run-commit` command finds when
 it asks for the repository's pinned tools: the recipe installs the released
 program from `chromapm.lock.json` and links it as `git` in a folder the
 preparation puts first only after the checkout is done.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  devToolsPinsOf,
  devToolsRecipeOf,
  pinnedToolsAskedForByName,
  readToolchainPins,
  runCommitPreparationScriptOf,
  runCommitSetupScriptOf,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Folder holding the released Git policy CLI program.
 */
const GIT_POLICY_CLI_DIR = '/opt/mvm-dev-tools/git-policy-cli';

/**
 Folder holding the `git` link the preparation puts first on PATH.
 */
const GIT_POLICY_CLI_BIN_DIR = '/opt/mvm-dev-tools/git-policy-cli-bin';

/**
 Name of the released Git policy CLI program inside its archive.
 */
const GIT_POLICY_CLI_PROGRAM = 'monochromatic-git-policy-cli';

/**
 The recipe line that links the released program under the name `git`.
 */
const GIT_LINK_LINE = `link_tool ${GIT_POLICY_CLI_DIR}/${GIT_POLICY_CLI_PROGRAM} ${GIT_POLICY_CLI_BIN_DIR}/git`;

/**
 The preparation line that puts the link folder before every other PATH entry.
 */
const PATH_EXPORT_LINE = `export PATH='${GIT_POLICY_CLI_BIN_DIR}':$PATH`;

await describe({
  name: 'the released Git policy CLI of a checked-out run-commit machine',
  children: [
    it({
      name: 'is read from its lock row for both architectures',
      fn: async () => {
        const lock = JSON.parse(await readFile(join(REPO_ROOT, 'chromapm.lock.json',), 'utf8',),) as {
          tools: {
            'cargo:monochromatic-git-policy-cli': {
              version: string;
              artifacts: Record<string, { url: string; sha256: string }>;
            };
          };
        };
        const row = lock.tools['cargo:monochromatic-git-policy-cli'];
        const x64 = await devToolsPinsOf({ root: REPO_ROOT, },);
        const arm64 = await devToolsPinsOf({ architecture: 'arm64', root: REPO_ROOT, },);
        expect(x64.gitPolicyCli,).toEqual({
          release: row.version,
          sha256: row.artifacts['linux-x64']?.sha256,
          url: row.artifacts['linux-x64']?.url,
        },);
        expect(arm64.gitPolicyCli,).toEqual({
          release: row.version,
          sha256: row.artifacts['linux-arm64']?.sha256,
          url: row.artifacts['linux-arm64']?.url,
        },);
      },
    },),
    it({
      name: 'installs the lock archive into the image and links it as git in its own folder',
      fn: async () => {
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        expect(script,).toContain(pins.gitPolicyCli.url,);
        expect(script,).toContain(pins.gitPolicyCli.sha256,);
        expect(script,).toContain(GIT_LINK_LINE,);
      },
    },),
    it({
      name: 'leaves real Git in place for a command that only starts one of the pinned tools',
      fn: async () => {
        expect(pinnedToolsAskedForByName(['pants',],),).toBe(false,);
        expect(pinnedToolsAskedForByName([
          'pants',
          '--needs pinned-tools',
        ],),).toBe(true,);
      },
    },),
    it({
      name: 'puts the link folder first on the command PATH only when the pinned tools were asked for, after the checkout',
      fn: async () => {
        const { androidDigest, pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const withoutPinnedTools = await runCommitPreparationScriptOf({
          androidDigest,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },);
        expect(withoutPinnedTools,).not.toContain(PATH_EXPORT_LINE,);
        const withPinnedTools = await runCommitPreparationScriptOf({
          androidDigest,
          needsPinnedTools: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },);
        const recipeRun = withPinnedTools.findIndex(function installsRecipe(line,) {
          return line.includes('MVM_DEV_TOOLS_PREPARATION=1 sh ',);
        },);
        const exportLine = withPinnedTools.indexOf(PATH_EXPORT_LINE,);
        expect(recipeRun,).toBeGreaterThan(-1,);
        expect(exportLine,).toBeGreaterThan(recipeRun,);
        const setupLines = runCommitSetupScriptOf({
          preparation: withPinnedTools,
          source: {
            commit: 'a'.repeat(40,),
            remoteUrl: 'https://example.invalid/owner/repo.git',
          },
        },)
          .split('\n',);
        const basePathLine = setupLines.findIndex(function setsBasePath(line,) {
          return line.startsWith('export PATH=',);
        },);
        const checkoutLine = setupLines.findIndex(function checksOut(line,) {
          return line.includes('checkout --quiet --force --detach',);
        },);
        expect(basePathLine,).toBeGreaterThan(-1,);
        expect(setupLines[basePathLine],).not.toContain(GIT_POLICY_CLI_BIN_DIR,);
        expect(setupLines.indexOf(PATH_EXPORT_LINE,),).toBeGreaterThan(checkoutLine,);
        expect(checkoutLine,).toBeGreaterThan(basePathLine,);
      },
    },),
  ],
},);
