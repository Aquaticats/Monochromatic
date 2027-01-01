/**
 The Gradle init script `mvm run-commit` writes on every machine it prepares for
 Gradle or Android work: the repository's one switch of library sites,
 `package/gradle/switch-library-sites`, which asks Google's copy of Maven Central
 first and Maven Central second for each download.

 Maven Central answered downloads to the shared addresses of Beam's machines
 with `429 Too Many Requests`. What the switch does and does not cover, and the
 Gradle releases it is tested with, are in that package's `README.md`.

 The script is read from the workspace package with `readFile`, not imported
 with `{ type: 'text' }`: the `mvm` command runs this source with Node, which
 refuses that import without `--experimental-import-text`, so every backend that
 runs commits would fail to load.

 @module
 */

import { readFile, } from 'node:fs/promises';

//region Constants

/**
 The switch script, as the workspace package exports it.
 */
const SCRIPT_SPECIFIER = '@monochromatic-dev/gradle-switch-library-sites/switch-library-sites.gradle.kts';

/**
 Folder Gradle reads init scripts from, as the machine's shell expands it.
 Gradle applies every `*.init.gradle.kts` file of it to every build.
 */
const INIT_FOLDER = `"\${GRADLE_USER_HOME:-$HOME/.gradle}/init.d"`;

/**
 The name the switch script stands under in the machine's `init.d`.
 */
const INIT_SCRIPT_NAME = 'switch-library-sites.init.gradle.kts';

/**
 The name of the init script earlier `mvm` releases wrote, which a kept template
 may still hold.
 */
const FORMER_INIT_SCRIPT_NAME = 'mvm-maven-central-mirror.init.gradle.kts';

/**
 Delimiter of the init script's here-document, which no script line equals.
 */
const HEREDOC_END = 'MVM_GRADLE_SWITCH_END';

//endregion Constants

//region Lines

/**
 The lines that write the init script, run on every preparation so a machine
 booted from an earlier run's template gets the current script too. They remove
 the former script of such a template, so no build runs both.

 The script is read when the lines are asked for, so a checkout that lacks the
 package's link fails only a preparation for Gradle, not every command.

 @returns the shell lines, in order

 @throws Error when the workspace package cannot be resolved or read

 @example
 ```ts
 await gradleMirrorLinesOf();
 ```
 */
export async function gradleMirrorLinesOf(): Promise<readonly string[]> {
  /**
   The switch script as the workspace package holds it.
   */
  const script = await readFile(
    new URL(import.meta.resolve(SCRIPT_SPECIFIER,),),
    'utf8',
  );
  return [
    `mkdir --parents ${INIT_FOLDER}`,
    `rm --force ${INIT_FOLDER}/${FORMER_INIT_SCRIPT_NAME}`,
    `cat > ${INIT_FOLDER}/${INIT_SCRIPT_NAME} <<'${HEREDOC_END}'`,
    // The here-document adds the final line end back.
    ...script
      .trimEnd()
      .split('\n',),
    HEREDOC_END,
  ];
}

//endregion Lines
