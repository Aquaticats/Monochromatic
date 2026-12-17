/**
 Policy invariants for the shared Oxlint configuration and its documentation.
 */

import {
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  join,
  matchesGlob,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import config from '../dist/final/node/index.mjs';

/**
 Package folder holding the Oxlint configuration and its docs.
 */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/**
 Repository root holding the migration and root config documents.
 */
const REPO_ROOT = join(PACKAGE_ROOT, '..', '..', '..',);

/**
 Reads one UTF-8 text file.
 
 @param path - file path to read
 
 @returns file contents
 */
async function readText(path: string,): Promise<string> {
  return readFile(path, 'utf8',);
}

/**
 Expands the brace alternatives of one glob pattern.
 
 @param pattern - glob pattern that may hold `{a,b}` alternatives
 
 @returns one pattern per expanded alternative
 */
function expandBraces(pattern: string,): readonly string[] {
  const open = pattern.indexOf('{',);
  if (open === (-1))
    return [pattern,];
  const close = pattern.indexOf('}', open,);
  if (close === (-1))
    return [pattern,];
  const before = pattern.slice(0, open,);
  const after = pattern.slice(close + 1,);
  const options = pattern.slice(open + 1, close,).split(',',);
  return options.flatMap(function expandOption(option,) {
    return expandBraces(`${before}${option}${after}`,);
  },);
}

/**
 Builds one representative path that matches a glob pattern.
 
 @param pattern - brace-expanded glob pattern
 
 @returns sample path the pattern covers
 */
function samplePathForPattern(pattern: string,): string {
  const withDirectoryContent = pattern.endsWith('/**',)
    ? `${pattern.slice(0, -3,)}/sample.ts`
    : pattern;
  const withoutLeadingGlobstar = withDirectoryContent.startsWith('**/',)
    ? withDirectoryContent.slice(3,)
    : withDirectoryContent;
  return withoutLeadingGlobstar.replaceAll('*', 'sample',);
}

/**
 Tells whether any ignore pattern covers a path or one of its parent folders.
 
 @param path - repository-relative path to test
 
 @param patterns - glob patterns from `ignorePatterns`
 
 @returns true when one pattern excludes the path
 */
function matchesAnyPattern(path: string, patterns: readonly string[],): boolean {
  return patterns.some(function matches(pattern,) {
    if (matchesGlob(path, pattern,))
      return true;
    const segments = path.split('/',);
    for (let index = 1; index < segments.length; index += 1) {
      const parent = segments.slice(0, index,).join('/',);
      if (matchesGlob(parent, pattern,))
        return true;
    }
    return false;
  },);
}

await describe({
  name: 'config-oxlint configuration policy',
  children: [
    //region Warning severity

    it({
      name: 'warn severity is documented as failing lint under denyWarnings',
      fn: async () => {
        expect(config.options?.denyWarnings,).toBe(true,);
        const readme = await readText(join(PACKAGE_ROOT, 'README.md',),);
        const migration = await readText(join(REPO_ROOT, 'doc', 'migration', 'no-class.md',),);
        const restriction = await readText(
          join(PACKAGE_ROOT, 'src', 'rule', 'restriction.ts',),
        );

        expect(readme,).toContain('denyWarnings',);
        expect(readme,).toContain('Warnings and errors both fail a lint run.',);
        expect(migration,).toContain('denyWarnings',);
        expect(migration,).not.toContain('without blocking CI',);
        expect(restriction,).not.toContain('without blocking',);
      },
    },),

    //endregion Warning severity

    //region Overrides and ignores

    it({
      name: 'every override is reachable because no ignore pattern covers its file domain',
      fn: async () => {
        const ignorePatterns = config.ignorePatterns ?? [];
        const overrides = config.overrides ?? [];
        const collisions = overrides.flatMap(function overrideCollisions(override,) {
          const files = (typeof override.files) === 'string'
            ? [override.files,]
            : [...override.files,];
          return files.flatMap(function patternCollisions(pattern,) {
            return expandBraces(pattern,).flatMap(function sampleCollisions(expanded,) {
              const sample = samplePathForPattern(expanded,);
              return matchesAnyPattern(sample, ignorePatterns,)
                ? [`${expanded} reaches ${sample}, which an ignore pattern excludes`,]
                : [];
            },);
          },);
        },);

        expect(collisions,).toEqual([],);
      },
    },),

    it({
      name: 'Astro override is reachable and no ignore pattern excludes Astro files',
      fn: async () => {
        const overrides = config.overrides ?? [];
        const overridePatterns = overrides.flatMap(function overrideFiles(override,) {
          return (typeof override.files) === 'string'
            ? [override.files,]
            : [...override.files,];
        },);

        expect(overridePatterns,).toContain('**/*.astro',);
        expect(
          matchesAnyPattern('package/example/Probe.astro', config.ignorePatterns ?? [],),
        ).toBe(false,);
      },
    },),

    it({
      name: 'no extension-wide JS or CJS ignore excludes handwritten source',
      fn: async () => {
        const ignorePatterns = config.ignorePatterns ?? [];
        expect(ignorePatterns,).not.toContain('**/*.js',);
        expect(ignorePatterns,).not.toContain('**/*.cjs',);

        const extensionOnly = ignorePatterns.filter(function isExtensionOnly(pattern,) {
          const last = pattern.split('/',).at(-1,) ?? '';
          const targetsJs = last.endsWith('.js',) || last.endsWith('.cjs',);
          if (!targetsJs)
            return false;
          return !pattern.split('/').some(function isLiteral(segment,) {
            return (segment !== '')
              && (!segment.includes('*',))
              && (!segment.includes('{',))
              && (!segment.includes('?',));
          },);
        },);

        expect(extensionOnly,).toEqual([],);
      },
    },),

    it({
      name: 'the KWin runtime script has a narrow documented exclusion',
      fn: async () => {
        const kwinPath = 'package/kwin/key-helper/kwin-script/contents/code/main.js';
        const ignorePatterns = config.ignorePatterns ?? [];
        const coveringPatterns = ignorePatterns.filter(function covers(pattern,) {
          return matchesAnyPattern(kwinPath, [pattern,],);
        },);
        const readme = await readText(
          join(REPO_ROOT, 'package', 'kwin', 'key-helper', 'README.md',),
        );

        expect(coveringPatterns.length,).toBeGreaterThan(0,);
        expect(
          coveringPatterns.every(function isNarrow(pattern,) {
            return pattern.includes('kwin-script',);
          },),
        ).toBe(true,);
        expect(readme,).toContain('Oxlint',);
        expect(readme,).toContain('kwin-script',);
      },
    },),

    //endregion Overrides and ignores

    //region Documentation inventory

    it({
      name: 'config docs describe extends and Figma Kiwi coverage as configured',
      fn: async () => {
        const readme = await readText(join(PACKAGE_ROOT, 'README.md',),);
        const rootConfig = await readText(join(REPO_ROOT, 'oxlint.config.ts',),);
        const noClass = await readText(join(REPO_ROOT, 'doc', 'migration', 'no-class.md',),);
        const kiwiMise = await readText(
          join(REPO_ROOT, 'package', 'figma', 'kiwi', 'mise.toml',),
        );

        expect(readme,).not.toContain('only merges rules',);
        expect(rootConfig,).not.toContain('only merges rules',);
        expect(kiwiMise,).toContain('[tasks."lint:oxlint"]',);
        expect(noClass,).not.toContain('does not declare a `lint:oxlint` mise task',);
        expect(noClass,).not.toContain('Lint blind spot',);
      },
    },),

    it({
      name: 'README sidecar inventory matches the sidecar entries',
      fn: async () => {
        const readme = await readText(join(PACKAGE_ROOT, 'README.md',),);
        const entries = await readdir(join(PACKAGE_ROOT, 'src',), { withFileTypes: true, },);
        const sidecarEntries = entries.filter(function isSidecar(entry,) {
          return entry.isFile()
            && entry.name.startsWith('plugin-',)
            && entry.name.endsWith('.ts',);
        },).map(function entryName(entry,) {
          return entry.name;
        },);

        const readmeSidecars = readme.split('\n',).map(function lineParts(line,) {
          return line.trim().split(' ',).find(function nonEmpty(part,) {
            return part !== '';
          },) ?? '';
        },).filter(function isSidecarEntry(name,) {
          return name.startsWith('plugin-',) && name.endsWith('.ts',);
        },);

        expect(readme,).not.toContain('three co-located plugin sidecars',);
        expect(readmeSidecars.toSorted(),).toEqual(sidecarEntries.toSorted(),);
      },
    },),

    //endregion Documentation inventory
  ],
},);
