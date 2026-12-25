/**
 The setup line that takes every file Git ignores out of a kept checkout, apart
 from the folders of tools that check them on their own.

 A checkout in a kept template holds what earlier runs built. A test that reads
 such a file without building it first would read the build of another commit,
 or of a change somebody made on the machine, and its result would be about that
 tree. So a later run starts with the same files as a first one, and only what
 cannot mislead stays, because it makes the later run fast.

 @module
 */

//region Folders that stay

/**
 Names of the folders that stay: the tool that writes each compares it with its
 sources before it uses it. pnpm checks `node_modules` against the lock file,
 Cargo its `target`, Pants its `.pants.d`, and Gradle and Kotlin their own.
 */
const FOLDERS_THEIR_TOOL_CHECKS: readonly string[] = [
  'node_modules',
  'target',
  '.pants.d',
  '.gradle',
  '.kotlin',
];

/**
 Files that make the `build` folder beside them Gradle's, which checks it.
 */
const GRADLE_BUILD_FILES: readonly string[] = [
  'build.gradle',
  'build.gradle.kts',
];

//endregion Folders that stay

//region The line

/**
 Answers the shell line that removes them.

 Git names each ignored folder once and nothing inside it, so a folder that
 stays stays whole. `git clean` cannot do this: told to spare `node_modules`,
 it goes into the folder and removes what is ignored in there.

 @param dir - quoted folder of the checkout

 @param git - words that start Git for that checkout

 @returns the shell line

 @example
 ```ts
 removeIgnoredFilesNoToolChecksLineOf({ dir: "'/root/r'", git: "git -C '/root/r'" });
 ```
 */
export function removeIgnoredFilesNoToolChecksLineOf({
  dir,
  git,
}: {
  readonly dir: string;
  readonly git: string;
},): string {
  /**
   Patterns of the folders that stay.
   */
  const staying = FOLDERS_THEIR_TOOL_CHECKS
    .map(function patternOf(name,) {
      return `*/${name}/`;
    },)
    .join('|',);
  /**
   Condition that holds for a `build` folder of Gradle's.
   */
  const gradles = GRADLE_BUILD_FILES
    .map(function testOf(name,) {
      return `test -e "\${path%build/}${name}"`;
    },)
    .join(' || ',);
  return `( cd ${dir} && ${git} ls-files --others --ignored --exclude-standard --directory -z | xargs --null --no-run-if-empty sh -c 'for path do case "/$path" in ${staying}) continue;; */build/) if ${gradles}; then continue; fi;; esac; rm --recursive --force -- "$path" || exit 1; done' sh )`;
}

//endregion The line
