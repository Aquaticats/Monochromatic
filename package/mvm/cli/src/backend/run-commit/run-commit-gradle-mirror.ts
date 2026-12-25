/**
 The Gradle init script `mvm --backend beam run-commit` writes on every machine
 it prepares for Gradle or Android work.

 Maven Central answered downloads to the shared addresses of Beam's machines
 with `429 Too Many Requests`, so the script sends every repository that points
 at Maven Central to Google's mirror of it, and keeps Maven Central as the last
 repository for a release the mirror does not hold yet: Gradle asks the next
 repository when one answers `404`, and stops the build on a `429`.

 It does not cover:

 - Google's Maven repository, the Gradle plugin portal or any other repository,
   which keep their addresses; so does the download of the Gradle distribution.
 - A library only Maven Central holds, newer than the mirror's copy: Gradle then
   asks Maven Central, which may still refuse.
 - A plugin of a settings file's own `plugins {}` block and a classpath of a
   build file's `buildscript {}` block, which Gradle resolves before Maven
   Central is added back.
 - A program that downloads from Maven Central by itself, outside Gradle.

 @module
 */

//region Constants

/**
 Google's mirror of Maven Central.
 */
const MIRROR_URL = 'https://maven-central.storage-download.googleapis.com/maven2/';

/**
 The init script. Gradle applies every `*.init.gradle.kts` file of the
 `init.d` folder in its user home to every build.
 */
const INIT_SCRIPT = `val mirror = uri("${MIRROR_URL}")
val central = uri("https://repo.maven.apache.org/maven2/")
val centralLast = "MavenCentralAfterTheMirror"
fun RepositoryHandler.fromTheMirror() {
    all { if (this is MavenArtifactRepository && name != centralLast && url.host in setOf("repo.maven.apache.org", "repo1.maven.org")) { url = mirror } }
}
fun RepositoryHandler.thenCentral() {
    if (findByName(centralLast) == null && any { it is MavenArtifactRepository && it.url == mirror }) {
        maven { name = centralLast; url = central }
    }
}
beforeSettings { pluginManagement.repositories.fromTheMirror() }
settingsEvaluated {
    pluginManagement.repositories.fromTheMirror()
    pluginManagement.repositories.thenCentral()
    @Suppress("UnstableApiUsage") dependencyResolutionManagement.repositories.fromTheMirror()
    @Suppress("UnstableApiUsage") dependencyResolutionManagement.repositories.thenCentral()
}
beforeProject {
    buildscript.repositories.fromTheMirror()
    repositories.fromTheMirror()
}
afterProject { repositories.thenCentral() }`;

/**
 Folder Gradle reads init scripts from, as the machine's shell expands it.
 */
const INIT_FOLDER = `"\${GRADLE_USER_HOME:-$HOME/.gradle}/init.d"`;

/**
 Delimiter of the init script's here-document, which no script line equals.
 */
const HEREDOC_END = 'MVM_GRADLE_MIRROR_END';

//endregion Constants

//region Lines

/**
 The lines that write the init script, run on every preparation so a machine
 booted from an earlier run's template gets the current script too.

 @returns the shell lines, in order

 @example
 ```ts
 gradleMirrorLinesOf();
 ```
 */
export function gradleMirrorLinesOf(): readonly string[] {
  return [
    `mkdir --parents ${INIT_FOLDER}`,
    `cat > ${INIT_FOLDER}/mvm-maven-central-mirror.init.gradle.kts <<'${HEREDOC_END}'`,
    ...INIT_SCRIPT.split('\n',),
    HEREDOC_END,
  ];
}

//endregion Lines
