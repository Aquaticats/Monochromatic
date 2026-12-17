/**
 Holds the package lifecycle documents and manifest metadata to the workspace configuration.

 pnpm includes only active package category globs, and mise leaves out `package-deprecated` and
 `package-paused` through `task.monorepo_exclude_dirs`, so the deprecation and pause guides,
 the paused-package inventory, and every paused or deprecated manifest must agree with that exclusion.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Paths and readers

/**
 Absolute path of the worktree root; this file sits four folders below it.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One package manifest below a lifecycle tree, with its repository-relative directory.
 */
type LifecycleManifest = {
  readonly directory: string;
  readonly manifest: {
    readonly repository?: {
      readonly directory?: string;
    };
  };
};

/**
 Read the subset of a package manifest the lifecycle inventory checks.
 */
function parseLifecycleManifest(text: string,): LifecycleManifest['manifest'] {
  const parsed: unknown = JSON.parse(text,);
  if (!isRecord(parsed,)) {
    return {};
  }
  const repositoryValue = parsed.repository;
  if (!isRecord(repositoryValue,)) {
    return {};
  }
  const { directory, } = repositoryValue;
  if ((typeof directory) !== 'string') {
    return { repository: {}, };
  }
  return { repository: { directory, }, };
}

/**
 Whether a parsed JSON value is an object whose fields can be read by name.
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Every package manifest directly below `tree` at `<category>/<name>/package.json`, in path order.
 */
async function lifecycleManifests(tree: 'package-paused' | 'package-deprecated',): Promise<readonly LifecycleManifest[]> {
  const paths: string[] = [];
  for await (const path of glob(`${tree}/*/*/package.json`, { cwd: repositoryRoot, },)) {
    paths.push(path,);
  }
  const found: LifecycleManifest[] = await Promise.all(paths.map(async function read(path,) {
    const text = await readFile(join(repositoryRoot, path,), 'utf8',);
    return {
      directory: dirname(path,).replaceAll('\\', '/',),
      manifest: parseLifecycleManifest(text,),
    };
  },),);
  found.sort(function byDirectory(left, right,): number {
    return left.directory < right.directory ? (-1) : 1;
  },);
  return found;
}

/**
 Quoted values in a text, in order, using double quotes.
 */
function quotedStrings(text: string,): readonly string[] {
  const values: string[] = [];
  for (let index = 0; index < text.length;) {
    const quoteIndex = text.indexOf('"', index,);
    if (quoteIndex === (-1)) {
      break;
    }
    const end = text.indexOf('"', quoteIndex + 1,);
    if (end === (-1)) {
      break;
    }
    values.push(text.slice(quoteIndex + 1, end,),);
    index = end + 1;
  }
  return values;
}

/**
 The text inside a bracket-delimited array that starts at `marker`.
 */
function bracketedArrayAfter(toml: string, marker: string,): string {
  const markerIndex = toml.indexOf(marker,);
  if (markerIndex === (-1)) {
    return '';
  }
  const start = markerIndex + marker.length;
  const end = toml.indexOf(']', start,);
  if (end === (-1)) {
    return '';
  }
  return toml.slice(start, end,);
}

/**
 Whether a TOML or Markdown document assigns `config_roots` as a live line, not in prose.
 */
function hasConfigRootsAssignment(text: string,): boolean {
  return text.split('\n',).some(function isAssignment(line,): boolean {
    const trimmed = line.trimStart();
    if (!trimmed.startsWith('config_roots',)) {
      return false;
    }
    return trimmed.slice('config_roots'.length,).trimStart().startsWith('=',);
  },);
}

/**
 Whether the guide mentions `package-deprecated` within a nearby exclusion phrase.
 */
function hasDeprecatedExclusionNearby(guide: string,): boolean {
  const lower = guide.toLowerCase();
  const phrase = 'package-deprecated';
  for (let index = lower.indexOf(phrase,); index !== (-1); index = lower.indexOf(phrase, index + 1,)) {
    const nearby = lower.slice(index, index + 240,);
    if (nearby.split('excluded',).length > 1) {
      return true;
    }
    if (nearby.split('not a',).length > 1) {
      return true;
    }
  }
  return false;
}

/**
 Quoted glob entries in the `packages` list of `pnpm-workspace.yaml`.
 */
function workspaceGlobs(yaml: string,): readonly string[] {
  const lines = yaml.replaceAll('\r', '',).split('\n',);
  const section: string[] = [];
  let inside = false;
  for (const line of lines) {
    if (!inside) {
      if (line.trimEnd() === 'packages:') {
        inside = true;
      }
      continue;
    }
    const trimmedStart = line.trimStart();
    const startsKey = (trimmedStart.length > 0) && (!trimmedStart.startsWith('#',));
    const indented = line.startsWith(' ',) || line.startsWith('\t',);
    if (startsKey && (!indented)) {
      break;
    }
    section.push(line,);
  }
  const globs: string[] = [];
  for (const line of section) {
    const trimmed = line.trim();
    if (!trimmed.startsWith('-',)) {
      continue;
    }
    const afterDash = trimmed.slice(1,).trimStart();
    const quote = afterDash.charAt(0,);
    if ((quote !== "'") && (quote !== '"')) {
      continue;
    }
    const end = afterDash.indexOf(quote, 1,);
    if (end === (-1)) {
      continue;
    }
    globs.push(afterDash.slice(1, end,),);
  }
  return globs;
}

/**
 Quoted entries of `mise.toml`'s `task.monorepo_exclude_dirs` array.
 */
function miseExcludeDirs(toml: string,): readonly string[] {
  return quotedStrings(bracketedArrayAfter(toml, 'task.monorepo_exclude_dirs = [',),);
}

type Fence = {
  readonly marker: string;
  readonly length: number;
  readonly info: string;
};

const noFence: Fence = {
  marker: '',
  length: 0,
  info: '',
};

/**
 Count the leading spaces a fence delimiter may have, capped at three.
 */
function leadingSpaceCount(line: string,): number {
  if (!line.startsWith(' ',)) {
    return 0;
  }
  if (!line.startsWith('  ',)) {
    return 1;
  }
  if (!line.startsWith('   ',)) {
    return 2;
  }
  return 3;
}

/**
 Read a line as a fence delimiter when it has up to three leading spaces and a marker run of at least three.
 */
function readFence(line: string,): Fence {
  const index = leadingSpaceCount(line,);
  const marker = line[index] ?? '';
  if ((marker !== '`') && (marker !== '~')) {
    return noFence;
  }
  const remainder = line.slice(index,);
  const firstOther = Array.from(remainder,).findIndex(function different(character,): boolean {
    return character !== marker;
  },);
  const length = firstOther === (-1) ? remainder.length : firstOther;
  if (length < 3) {
    return noFence;
  }
  return {
    marker,
    length,
    info: line.slice(index + length,),
  };
}

/**
 Whether a fence delimiter's trailing text is only spaces and tabs, as a closing fence requires.
 */
function blankInfo(info: string,): boolean {
  for (const character of info) {
    if ((character !== ' ') && (character !== '\t')) {
      return false;
    }
  }
  return true;
}

/**
 Whether a fence closes the given open block.
 */
function closesBlock(fence: Fence, open: OpenBlock,): boolean {
  return (fence.marker === open.marker)
    && (fence.length >= open.length)
    && blankInfo(fence.info,);
}

type OpenBlock = {
  readonly marker: string;
  readonly length: number;
  readonly body: readonly string[];
};

const noOpenBlock: OpenBlock = {
  marker: '',
  length: 0,
  body: [],
};

/**
 Fenced code blocks of a Markdown document, each with the opening fence's language label.
 */
function fencedBlocks(markdown: string,): readonly string[] {
  const blocks: string[] = [];
  let open: OpenBlock = noOpenBlock;
  for (const line of markdown.split('\n',)) {
    const fence = readFence(line,);
    if (open.marker.length === 0) {
      if (fence.marker.length === 0) {
        continue;
      }
      if ((fence.marker === '~') || (!fence.info.includes('`',))) {
        open = {
          marker: fence.marker,
          length: fence.length,
          body: [],
        };
      }
      continue;
    }
    if (closesBlock(fence, open,)) {
      blocks.push(open.body.join('\n',),);
      open = noOpenBlock;
      continue;
    }
    open = {
      ...open,
      body: [...open.body, line,],
    };
  }
  if (open.marker.length > 0) {
    blocks.push(open.body.join('\n',),);
  }
  return blocks;
}

//endregion Paths and readers

//region Checks

await describe({
  name: '',
  children: [
    describe({
      name: 'package lifecycle configuration',
      children: [
        it({
          name: 'includes only the active package glob in pnpm and mise',
          fn: async function check(): Promise<void> {
            const yaml = await readFile(join(repositoryRoot, 'pnpm-workspace.yaml',), 'utf8',);
            const toml = await readFile(join(repositoryRoot, 'mise.toml',), 'utf8',);
            const globs = workspaceGlobs(yaml,);
            expect(globs,).toContain('package/*/*',);
            expect(globs.filter(function inactive(entry,): boolean {
              return entry.includes('package-deprecated',) || entry.includes('package-paused',);
            },),).toStrictEqual([],);
            expect(hasConfigRootsAssignment(toml,),).toBe(false,);
            const excluded = miseExcludeDirs(toml,);
            expect(excluded,).toContain('package-paused',);
            expect(excluded,).toContain('package-deprecated',);
          },
        },),
        it({
          name: 'the deprecation how-to describes the exclusion and names no undiscoverable task',
          fn: async function check(): Promise<void> {
            const guide = await readFile(join(repositoryRoot, 'doc/howto/deprecate-package.md',), 'utf8',);
            const wiringFences = fencedBlocks(guide,).filter(function wiresDeprecated(block,): boolean {
              return block.includes('package-deprecated/*/*',);
            },);
            expect(wiringFences,).toStrictEqual([],);
            expect(guide,).not.toContain('//package-deprecated/',);
            expect(hasDeprecatedExclusionNearby(guide,),).toBe(true,);
            expect(guide,).toContain('task.monorepo_exclude_dirs',);
            expect(hasConfigRootsAssignment(guide,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'paused package inventory',
      children: [
        it({
          name: 'lists every paused package directory',
          fn: async function check(): Promise<void> {
            const readme = await readFile(join(repositoryRoot, 'package-paused/README.md',), 'utf8',);
            const missing: string[] = [];
            for (const { directory, } of await lifecycleManifests('package-paused',)) {
              const relative = directory.slice('package-paused/'.length,);
              if (!readme.includes(relative,)) {
                missing.push(relative,);
              }
            }
            expect(missing,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'lifecycle manifest metadata',
      children: [
        it({
          name: 'matches repository.directory to the directory of every paused and deprecated manifest',
          fn: async function check(): Promise<void> {
            const mismatches: string[] = [];
            const manifests = await Promise.all(
              (['package-paused', 'package-deprecated',] as const).map(async function read(tree,) {
                return lifecycleManifests(tree,);
              },),
            );
            for (const { directory, manifest, } of manifests.flat()) {
              const { repository, } = manifest;
              if (repository === undefined) {
                continue;
              }
              if (repository.directory !== directory) {
                mismatches.push(`${directory}: repository.directory is ${String(repository.directory,)}`,);
              }
            }
            expect(mismatches,).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);

//endregion Checks
