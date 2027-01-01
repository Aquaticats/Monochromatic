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
  'agent-browser': 'it drives a web browser, and the dev-tools image carries no web browser',
  'bash': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'busctl': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'changeset': 'it comes with the repository\'s JavaScript dependencies, which pnpm installs into a checkout, not with the dev-tools image',
  'codex': 'a program installed on the owner\'s own computer, not by the dev-tools image',
  'ffmpeg': 'a desktop or media program the dev-tools image does not install, since the image carries only the repository\'s development tools',
  'ffplay': 'a desktop or media program the dev-tools image does not install, since the image carries only the repository\'s development tools',
  'gh': 'a program installed on the owner\'s own computer, not by the dev-tools image',
  'ip': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'ip6tables': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'iptables': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'magick': 'a desktop or media program the dev-tools image does not install, since the image carries only the repository\'s development tools',
  'oxlint': 'it comes with the repository\'s JavaScript dependencies, which pnpm installs into a checkout, not with the dev-tools image',
  'pagefind': 'only the owner\'s own computer installs it, through chromapm, the repository\'s tool installer, from the repository lock file, not the dev-tools image',
  'pandoc': 'a documentation program installed on the owner\'s own computer for writing documents, not by the dev-tools image',
  'pi': 'the agent program the owner runs on their own computer, not one the dev-tools image carries',
  'ps': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'rm': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'rolldown': 'it comes with the repository\'s JavaScript dependencies, which pnpm installs into a checkout, not with the dev-tools image',
  'rsync': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'setpriv': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'sh': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'sudo': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'systemctl': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'systemd-run': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'tofu': 'only the owner\'s own computer installs it, through chromapm, the repository\'s tool installer, from the repository lock file, not the dev-tools image',
  'tsrs': 'it comes with the repository\'s JavaScript dependencies, which pnpm installs into a checkout, not with the dev-tools image',
  'unshare': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
  'uv': 'only the owner\'s own computer installs it, through chromapm, the repository\'s tool installer, from the repository lock file, not the dev-tools image',
  'xdg-user-dir': 'already installed in the Ubuntu and CachyOS systems the image starts from, so the recipe does not install it',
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
 Returned when a target block holds no assignment of the argument asked for.
 */
const NO_STRING_ASSIGNMENT: unique symbol = Symbol('the target block holds no such string assignment',);

/**
 Returned when a root system-binary label names no program.
 */
const NO_PROGRAM_LABEL: unique symbol = Symbol('the label names no root system binary',);

/**
 Splits one BUILD file into its top-level target blocks.
 */
function targetBlocksOf(text: string,): readonly string[] {
  const lines = text.split('\n',);
  /**
   Offsets and start offsets collected line by line.
   */
  const { starts, } = lines.reduce<{
    readonly offset: number;
    readonly starts: readonly number[];
  }>(
    function nextStart(state, line,) {
      const first = line[0] ?? '';
      /**
       Whether the line starts a top-level call.
       */
      const startsTarget = (((first >= 'a') && (first <= 'z'))
        || (first === '_'))
        && line.includes('(',);
      return {
        offset: state.offset + line.length + 1,
        starts: startsTarget ? [...state.starts, state.offset,] : state.starts,
      };
    },
    { offset: 0, starts: [], },
  );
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
  return (at === (-1)) ? '' : block.slice(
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
},): string | typeof NO_STRING_ASSIGNMENT {
  const marker = `${argument}=`;
  for (let search = 0; search < block.length;) {
    const at = block.indexOf(marker, search,);
    if (at === (-1))
      return NO_STRING_ASSIGNMENT;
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
  return NO_STRING_ASSIGNMENT;
}

/**
 Every quoted string in a slice of BUILD text.
 */
function quotedStringsIn(text: string,): readonly string[] {
  const strings: string[] = [];
  for (let at = 0; at < text.length;) {
    const open = text.indexOf('"', at,);
    if (open === (-1))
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
  for (let search = 0; search < block.length;) {
    const at = block.indexOf(marker, search,);
    if (at === (-1))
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
        (close === (-1)) ? block.length : close,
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
  if ((typeof runnable) === 'string')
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
},): string | typeof NO_PROGRAM_LABEL {
  return systemBinaryLabels.get(label,) ?? NO_PROGRAM_LABEL;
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
    if ((typeof name) !== 'string')
      continue;
    const binaryName = stringAssignmentOf({
      argument: 'binary_name',
      block,
    },);
    labels.set(
      `//:${name}`,
      ((typeof binaryName) === 'string') ? binaryName : name,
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
      if ((typeof name) !== 'string')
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
        if (((typeof program) === 'string') && (!requested.has(program,)))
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
        const buildFiles = new Map(
          await Promise.all(buildPaths.map(async function textOfBuildFile(path,) {
            return [
              path,
              await readFile(
                join(
                  REPO_ROOT,
                  path,
                ),
                'utf8',
              ),
            ] as const;
          },),),
        );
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
