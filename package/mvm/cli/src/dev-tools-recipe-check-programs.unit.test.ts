/**
 Unit test of the dev-tools recipe against the programs the repository's checks
 ask for: every program a check-like BUILD target requests must be provided by
 the recipe or named in the short list of deliberate exceptions with its reason.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  DEV_TOOLS_CACHYOS_PACKAGES,
  DEV_TOOLS_PACKAGES,
  devToolsRecipeOf,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the BUILD files and the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Words in a target name that make it a check-like target.
 */
const CHECK_TARGET_WORDS: readonly string[] = [
  'build',
  'check',
  'lint',
  'test',
];

/**
 Programs the image is deliberately not asked to carry, each with its reason.
 */
const LEFT_OUT_PROGRAMS: Readonly<Record<string, string>> = {
  'agent-browser': 'needs a browser too, which the dev-tools image does not carry',
  'bash': 'provided by the base Ubuntu and CachyOS system images',
  'busctl': 'provided by the base Ubuntu and CachyOS system images',
  'changeset': 'installed by the workspace pnpm install, not by the dev-tools image',
  'codex': 'a tool of the owner\'s checkout, not installed by the dev-tools image',
  'ffmpeg': 'a desktop or media tool, not installed by the dev-tools image',
  'ffplay': 'a desktop or media tool, not installed by the dev-tools image',
  'gh': 'a tool of the owner\'s checkout, not installed by the dev-tools image',
  'ip': 'provided by the base Ubuntu and CachyOS system images',
  'ip6tables': 'provided by the base Ubuntu and CachyOS system images',
  'iptables': 'provided by the base Ubuntu and CachyOS system images',
  'magick': 'a desktop or media tool, not installed by the dev-tools image',
  'pagefind': 'installed by chromapm from its lock row on the owner\'s checkout, not by the dev-tools image',
  'pandoc': 'a documentation tool of the owner\'s checkout, not installed by the dev-tools image',
  'pi': 'a tool of the owner\'s checkout, not installed by the dev-tools image',
  'ps': 'provided by the base Ubuntu and CachyOS system images',
  'rg': 'installed by chromapm from its lock row on the owner\'s checkout, not by the dev-tools image',
  'rm': 'provided by the base Ubuntu and CachyOS system images',
  'rolldown': 'installed by the workspace pnpm install, not by the dev-tools image',
  'rsync': 'provided by the base Ubuntu and CachyOS system images',
  'setpriv': 'provided by the base Ubuntu and CachyOS system images',
  'sh': 'provided by the base Ubuntu and CachyOS system images',
  'sops': 'installed by chromapm from its lock row on the owner\'s checkout, not by the dev-tools image',
  'sudo': 'provided by the base Ubuntu and CachyOS system images',
  'systemctl': 'provided by the base Ubuntu and CachyOS system images',
  'systemd-run': 'provided by the base Ubuntu and CachyOS system images',
  'tofu': 'installed by chromapm from its lock row on the owner\'s checkout, not by the dev-tools image',
  'tsrs': 'installed by the workspace pnpm install, not by the dev-tools image',
  'unshare': 'provided by the base Ubuntu and CachyOS system images',
  'uv': 'installed by chromapm from its lock row on the owner\'s checkout, not by the dev-tools image',
  'xdg-user-dir': 'provided by the base Ubuntu and CachyOS system images',
};

/**
 Distribution packages the recipe installs that provide a program, by program.
 */
const DISTRIBUTION_PROGRAM_PACKAGES: Readonly<Record<string, string>> = {
  'desktop-file-validate': 'desktop-file-utils',
  'fc-match': 'fontconfig',
};

/**
 Programs a recipe archive links through a loop rather than a literal link line.
 */
const ARCHIVE_LOOP_PROGRAMS: ReadonlySet<string> = new Set([
  'podman',
],);

/**
 Whether a character can be part of an identifier.
 */
function isIdentifierCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_');
}

/**
 Splits one BUILD file into its top-level target blocks.
 */
function targetBlocksOf(text: string,): readonly string[] {
  /**
   Offsets where each top-level target declaration starts.
   */
  const starts: number[] = [];
  let offset = 0;
  for (const line of text.split('\n',)) {
    const first = line[0] ?? '';
    /**
     Whether the line starts a top-level call.
     */
    const startsTarget = (((first >= 'a') && (first <= 'z'))
      || (first === '_'))
      && line.includes('(',);
    if (startsTarget)
      starts.push(offset,);
    offset += line.length + 1;
  }
  return starts.map(function blockAt(start, index,) {
    return text.slice(
      start,
      starts[index + 1] ?? text.length,
    );
  },);
}

/**
 The declaration word of one target block.
 */
function kindOf(block: string,): string {
  const at = block.indexOf('(',);
  return (at < 0) ? '' : block.slice(
    0,
    at,
  );
}

/**
 Reads the quoted value of one assignment in a target block.
 */
function stringAssignmentOf({
  argument,
  block,
}: {
  readonly argument: string;
  readonly block: string;
},): string | undefined {
  const marker = `${argument}=`;
  let search = 0;
  while (search < block.length) {
    const at = block.indexOf(marker, search,);
    if (at < 0)
      return undefined;
    const before = block[at - 1] ?? '';
    if ((before !== '') && isIdentifierCharacter(before,)) {
      search = at + 1;
      continue;
    }
    let valueAt = at + marker.length;
    while ((valueAt < block.length) && ((block[valueAt] === ' ') || (block[valueAt] === '\n')))
      valueAt += 1;
    if (block[valueAt] !== '"') {
      search = at + 1;
      continue;
    }
    let end = valueAt + 1;
    while ((end < block.length) && (block[end] !== '"'))
      end += 1;
    return block.slice(
      valueAt + 1,
      end,
    );
  }
  return undefined;
}

/**
 Every quoted string in a slice of BUILD text.
 */
function quotedStringsIn(text: string,): readonly string[] {
  const strings: string[] = [];
  let at = 0;
  while (at < text.length) {
    const open = text.indexOf('"', at,);
    if (open < 0)
      break;
    let end = open + 1;
    while ((end < text.length) && (text[end] !== '"'))
      end += 1;
    strings.push(text.slice(
      open + 1,
      end,
    ),);
    at = end + 1;
  }
  return strings;
}

/**
 Reads the quoted values of a list assignment in a target block.
 */
function listAssignmentOf({
  argument,
  block,
}: {
  readonly argument: string;
  readonly block: string;
},): readonly string[] {
  const marker = `${argument}=`;
  let search = 0;
  while (search < block.length) {
    const at = block.indexOf(marker, search,);
    if (at < 0)
      return [];
    const before = block[at - 1] ?? '';
    if ((before !== '') && isIdentifierCharacter(before,)) {
      search = at + 1;
      continue;
    }
    let valueAt = at + marker.length;
    while ((valueAt < block.length) && ((block[valueAt] === ' ') || (block[valueAt] === '\n')))
      valueAt += 1;
    if (block[valueAt] === '[') {
      const close = block.indexOf(']', valueAt,);
      return quotedStringsIn(block.slice(
        valueAt + 1,
        (close < 0) ? block.length : close,
      ),);
    }
    if (block[valueAt] === '"') {
      let end = valueAt + 1;
      while ((end < block.length) && (block[end] !== '"'))
        end += 1;
      return [
        block.slice(
          valueAt + 1,
          end,
        ),
      ];
    }
    search = at + 1;
  }
  return [];
}

/**
 Program labels a target asks for through its runnable fields.
 */
function requestedLabelsOf(block: string,): readonly string[] {
  const labels: string[] = [];
  const runnable = stringAssignmentOf({
    argument: 'runnable',
    block,
  },);
  if (runnable !== undefined)
    labels.push(runnable,);
  labels.push(...listAssignmentOf({
    argument: 'runnable_dependencies',
    block,
  },),);
  return labels;
}

/**
 Program name of a root system-binary label, when the label names one.
 */
function programOfLabel({
  label,
  systemBinaryLabels,
}: {
  readonly label: string;
  readonly systemBinaryLabels: ReadonlyMap<string, string>;
},): string | undefined {
  return systemBinaryLabels.get(label,);
}

/**
 Reads the root BUILD's system-binary labels to their program names.
 */
function systemBinariesOf(rootBuildText: string,): ReadonlyMap<string, string> {
  const labels = new Map<string, string>();
  for (const block of targetBlocksOf(rootBuildText,)) {
    if (kindOf(block,) !== 'system_binary')
      continue;
    const name = stringAssignmentOf({
      argument: 'name',
      block,
    },);
    if (name === undefined)
      continue;
    const binaryName = stringAssignmentOf({
      argument: 'binary_name',
      block,
    },);
    labels.set(
      `//:${name}`,
      binaryName ?? name,
    );
  }
  return labels;
}

/**
 Every program a check-like target asks for, with one target that asks for it.
 */
function checkProgramsOf({
  buildFiles,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
},): ReadonlyMap<string, string> {
  const rootBuild = buildFiles.get('BUILD',) ?? '';
  const systemBinaryLabels = systemBinariesOf(rootBuild,);
  const requested = new Map<string, string>();
  for (const [path, text,] of buildFiles) {
    for (const block of targetBlocksOf(text,)) {
      const name = stringAssignmentOf({
        argument: 'name',
        block,
      },);
      if (name === undefined)
        continue;
      if (!CHECK_TARGET_WORDS.some(function namesCheck(word,) {
        return name.includes(word,);
      },))
        continue;
      const address = (path === 'BUILD')
        ? `//:${name}`
        : `//${path.slice(
          0,
          path.lastIndexOf('/',),
        )}:${name}`;
      for (const label of requestedLabelsOf(block,)) {
        const program = programOfLabel({
          label,
          systemBinaryLabels,
        },);
        if ((program !== undefined) && (!requested.has(program,)))
          requested.set(program, address,);
      }
    }
  }
  return requested;
}

await describe({
  name: '',
  children: [
    it({
      name: 'provides through the dev-tools recipe or names as left out every program a check-like target asks for',
      fn: async () => {
        /**
         Every BUILD file in the active packages and the root.
         */
        const buildPaths = [
          ...await Array.fromAsync(glob('BUILD', { cwd: REPO_ROOT, },),),
          ...await Array.fromAsync(glob('package/*/*/BUILD', { cwd: REPO_ROOT, },),),
        ];
        /**
         Text of each BUILD file by its workspace-relative path.
         */
        const buildFiles = new Map<string, string>();
        for (const path of buildPaths) {
          buildFiles.set(
            path,
            await readFile(
              join(
                REPO_ROOT,
                path,
              ),
              'utf8',
            ),
          );
        }
        /**
         Programs the check-like targets request, with one target for each.
         */
        const checkPrograms = checkProgramsOf({ buildFiles, },);
        /**
         The dev-tools recipe script of this checkout.
         */
        const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Programs the recipe installs or links directly.
         */
        function recipeProvides(program: string,): boolean {
          if (script.includes(`/usr/local/bin/${program}`,)
            || script.includes(`/usr/local/sbin/${program}`,))
            return true;
          if (ARCHIVE_LOOP_PROGRAMS.has(program,))
            return true;
          const packageName = DISTRIBUTION_PROGRAM_PACKAGES[program];
          return (packageName !== undefined)
            && DEV_TOOLS_PACKAGES.includes(packageName,)
            && DEV_TOOLS_CACHYOS_PACKAGES.includes(packageName,)
            && script.includes(packageName,);
        }
        /**
         One line per gap: the program, one target that asks for it, and both ways to answer it.
         */
        const gaps: string[] = [];
        for (const [program, target,] of checkPrograms) {
          if (recipeProvides(program,) || (program in LEFT_OUT_PROGRAMS))
            continue;
          gaps.push(
            `${program} asked by ${target}: neither provided by the dev-tools recipe nor in LEFT_OUT_PROGRAMS; `
            + 'install it in the dev-tools recipe (dev-tools-recipe-pins.ts, -shell-lines.ts and -tool-lines.ts, '
            + 'or its distribution package list) or add it to LEFT_OUT_PROGRAMS with the reason it is left out',
          );
        }
        expect(gaps.toSorted(),).toEqual([],);
      },
    },),
    it({
      name: 'leaves agent-browser out because it needs a browser too',
      fn: async () => {
        expect(LEFT_OUT_PROGRAMS['agent-browser'],).toContain('browser',);
      },
    },),
  ],
},);
