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
 Characters that end a `$PROJECT_DIR$` path inside an XML attribute.
 */
const pathStoppers = new Set([
  '\'',
  '"',
  ' ',
  '\t',
  '\r',
  '\n',
  '<',
  '>',
],);

/**
 First path segments under which a `$PROJECT_DIR$` reference must resolve in this tree.
 */
const packageFirstSegments = new Set(['package', 'packages',],);

/**
 Captures every `$PROJECT_DIR$/<relative path>` reference inside a configuration text.

 @param text - text of one IntelliJ configuration file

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
  /**
   Offset where the next search starts.
   */
  let searchFrom = 0;
  /**
   Offset of the next project-directory prefix, absent when -1.
   */
  let prefixIndex = text.indexOf(projectDirectoryPrefix, searchFrom,);
  while (prefixIndex !== (-1)) {
    /**
     Offset where the relative path text starts.
     */
    const pathStart = prefixIndex + projectDirectoryPrefix.length;
    /**
     Offset where the relative path text ends.
     */
    let pathEnd = pathStart;
    while ((pathEnd < text.length) && (!pathStoppers.has(text[pathEnd] ?? '',)))
      pathEnd += 1;
    paths.push(text.slice(pathStart, pathEnd,),);
    searchFrom = pathEnd;
    prefixIndex = text.indexOf(projectDirectoryPrefix, searchFrom,);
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
 Path defects one tracked IntelliJ file holds.

 @param file - repository-relative path of the file

 @param text - whole text of the file

 @returns one defect entry per violation

 @example
 ```ts
 violationsInFile({ file: '.idea/gradle.xml', text });
 ```
 */
function violationsInFile({
  file,
  text,
}: {
  readonly file: string;
  readonly text: string;
},): string[] {
  /**
   Defects found in this file.
   */
  const violations: string[] = [];
  if (text.includes('/home/',) || text.includes('/var/home/',))
    violations.push(`${file}: absolute home path`,);
  for (const relativePath of projectRelativePaths(text,)) {
    /**
     First segment of the project-directory reference.
     */
    const [firstSegment,] = relativePath.split('/',);
    if ((firstSegment === undefined) || (!packageFirstSegments.has(firstSegment,)))
      continue;
    if (!existsSync(join(repositoryRoot, relativePath,),)) {
      violations.push(`${file}: ${projectDirectoryPrefix}${relativePath} does not exist`,);
    }
  }
  return violations;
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
   Defects from every tracked file, flattened.
   */
  const violations = await Promise.all(trackedIdeaFilePaths()
    .map(async function violationsOfFile(file,) {
      /**
       Text of one tracked IntelliJ configuration file.
       */
      const text = await readFile(join(repositoryRoot, file,), 'utf8',);
      return violationsInFile({ file, text, },);
    },),);
  return violations.flat().toSorted();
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
