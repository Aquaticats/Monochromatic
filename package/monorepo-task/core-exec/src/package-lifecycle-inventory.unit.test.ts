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
    } | null;
  };
};

/**
 Every package manifest directly below `tree` at `<category>/<name>/package.json`, in path order.
 */
async function lifecycleManifests(tree: 'package-paused' | 'package-deprecated',): Promise<readonly LifecycleManifest[]> {
  const found: LifecycleManifest[] = [];
  for await (const path of glob(`${tree}/*/*/package.json`, { cwd: repositoryRoot, },)) {
    const text = await readFile(join(repositoryRoot, path,), 'utf8',);
    found.push({
      directory: dirname(path,).replaceAll('\\', '/',),
      manifest: JSON.parse(text,),
    },);
  }
  found.sort(function byDirectory(left, right,): number {
    return left.directory < right.directory ? (-1) : 1;
  },);
  return found;
}

/**
 Quoted glob entries in the `packages` list of `pnpm-workspace.yaml`.
 */
function workspaceGlobs(yaml: string,): readonly string[] {
  const section = /^packages:[ \t]*\r?\n((?:[ \t]+.*(?:\r?\n|$))*)/mu.exec(yaml,)?.[1] ?? '';
  return [...section.matchAll(/^\s*-\s*['"]([^'"]+)['"]/gmu,)].map(function value(match,): string {
    return match[1] as string;
  },);
}

/**
 Quoted entries of `mise.toml`'s `task.monorepo_exclude_dirs` array.
 */
function miseExcludeDirs(toml: string,): readonly string[] {
  const array = /\ntask\.monorepo_exclude_dirs\s*=\s*\[([\s\S]*?)\]/u.exec(toml,)?.[1] ?? '';
  return [...array.matchAll(/"([^"]+)"/gu,)].map(function value(match,): string {
    return match[1] as string;
  },);
}

/**
 Fenced code blocks of a Markdown document, each with the opening fence's language label.
 */
function fencedBlocks(markdown: string,): readonly string[] {
  const blocks: string[] = [];
  let open: { marker: string; length: number; body: string[]; } | null = null;
  for (const line of markdown.split('\n',)) {
    const fence = /^ {0,3}(`{3,}|~{3,})(.*)$/u.exec(line,);
    if (open === null) {
      if (fence !== null) {
        const fenceText = fence[1] as string;
        const marker = fenceText[0] as string;
        const info = fence[2] ?? '';
        if (marker === '~' || !info.includes('`',)) {
          open = {
            marker,
            length: fenceText.length,
            body: [],
          };
        }
      }
      continue;
    }
    const close = /^ {0,3}(`{3,}|~{3,})[ \t]*$/u.exec(line,);
    if (close !== null && (close[1] as string)[0] === open.marker && (close[1] as string).length >= open.length) {
      blocks.push(open.body.join('\n',),);
      open = null;
      continue;
    }
    open.body.push(line,);
  }
  if (open !== null) {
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
            expect(globs.filter(function inactive(glob,): boolean {
              return glob.includes('package-deprecated',) || glob.includes('package-paused',);
            },),).toStrictEqual([],);
            expect(toml,).not.toMatch(/^\s*config_roots\s*=/mu,);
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
            expect(guide,).toMatch(/package-deprecated[\s\S]{0,240}(excluded|not a)/iu,);
            expect(guide,).toContain('task.monorepo_exclude_dirs',);
            expect(guide,).not.toMatch(/^\s*config_roots = \[/mu,);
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
            for (const tree of ['package-paused', 'package-deprecated',] as const) {
              for (const { directory, manifest, } of await lifecycleManifests(tree,)) {
                const repository = manifest.repository;
                if (typeof repository !== 'object' || repository === null) {
                  continue;
                }
                if (repository.directory !== directory) {
                  mismatches.push(`${directory}: repository.directory is ${String(repository.directory,)}`,);
                }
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
