/**
 Guards the paths tracked IntelliJ configuration files name.

 The directory is shared across checkouts, so an absolute home path breaks on
 another machine, and a `$PROJECT_DIR$` path must name a folder or file that
 exists in this tree. The stale plural `packages/` spelling is the fault issue
 2187 recorded for the Gradle linked project path.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Repository root, four folders above this test file.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Folder holding tracked IntelliJ configuration.
 */
const ideaDirectory = '.idea';

/**
 Prefix identifying a `$PROJECT_DIR$`-relative path inside a configuration value.
 */
const projectDirectoryPrefix = '$PROJECT_DIR$/';

/**
 First path segments under which a `$PROJECT_DIR$` reference must resolve to a tracked folder.
 */
const packageFirstSegments = new Set(['package', 'packages',],);

/**
 Matches one `$PROJECT_DIR$/<relative path>` reference inside a configuration text.

 @returns each captured relative path in order

 @example
 ```ts
 projectRelativePaths("value='$PROJECT_DIR$/packages/linter/kotlin'"); // ['packages/linter/kotlin']
 ```
 */
function projectRelativePaths(text: string,): string[] {
  /**
   Captured relative paths in order.
   */
  const paths: string[] = [];
  for (const match of text.matchAll(/\$PROJECT_DIR\$\/([^'"\s<]+)/g,)) {
    /**
     Text captured after the project-directory prefix.
     */
    const candidate = match[1];
    if (candidate !== undefined)
      paths.push(candidate,);
  }
  return paths;
}

/**
 Tracked files under the IntelliJ configuration folder.

 @returns repository-relative paths in Git's output order

 @example
 ```ts
 trackedIdeaFilePaths(); // ['.idea/gradle.xml', ...]
 ```
 */
function trackedIdeaFilePaths(): string[] {
  return execFileSync(
    'git',
    ['ls-files', '-z', '--', ideaDirectory,],
    { cwd: repositoryRoot, encoding: 'utf8', },
  )
    .split('\0',)
    .filter(function nonEmpty(path,) {
      return path !== '';
    },);
}

/**
 Reads every tracked IntelliJ file and collects path defects.

 @returns one `file: defect` entry per violation

 @example
 ```ts
 await ideaPathViolations();
 ```
 */
async function ideaPathViolations(): Promise<string[]> {
  /**
   Path defects gathered so far.
   */
  const violations: string[] = [];
  for (const file of trackedIdeaFilePaths()) {
    /**
     Text of one tracked IntelliJ configuration file.
     */
    const text = await readFile(join(repositoryRoot, file,), 'utf8',);
    if (text.includes('/home/',) || text.includes('/var/home/',)) {
      violations.push(`${file}: absolute home path`,);
    }
    for (const relativePath of projectRelativePaths(text,)) {
      /**
       First segment of the `$PROJECT_DIR$` reference.
       */
      const firstSegment = relativePath.split('/',)[0];
      if ((firstSegment === undefined) || (!packageFirstSegments.has(firstSegment,)))
        continue;
      if (!existsSync(join(repositoryRoot, relativePath,),)) {
        violations.push(`${file}: ${projectDirectoryPrefix}${relativePath} does not exist`,);
      }
    }
  }
  return violations.toSorted();
}

await describe({
  name: '',
  children: [
    describe({
      name: 'tracked IntelliJ configuration',
      children: [
        it({
          name: 'names no absolute home path and links only existing package paths',
          fn: async () => {
            expect(trackedIdeaFilePaths().length,).toBeGreaterThan(0,);
            expect(await ideaPathViolations(),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
