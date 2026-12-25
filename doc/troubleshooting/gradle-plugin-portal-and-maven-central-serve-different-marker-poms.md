# The Gradle Plugin Portal and Maven Central serve different marker POMs for one plugin version

Seen with Gradle 9.9.3 and 9.8.1 on 2026-12-25,
for the Kotlin `2.4.21` JVM plugin and the Compose compiler `2.5.0` plugin.
A checksum recorded from one repository's marker does not match the other's,
so a build with dependency verification refuses the marker if it comes from the repository it was not recorded from.

## Symptom

None in the builds as they are:
each asks its repositories in a fixed order,
so the marker comes from the same one each time.

Gradle's report would be `Dependency verification failed for configuration ':classpath'`
naming `<plugin id>.gradle.plugin-<version>.pom`.
It can be expected after a change to the order of a build's plugin repositories,
or if the repository asked first answered that it does not have the marker.
Neither was run.

## What differs

A plugin marker is a POM with nothing but a dependency on the plugin's library.
For both plugins the two copies declare the same single dependency,
and differ in size and in the other elements:

- `org.jetbrains.kotlin.jvm.gradle.plugin-2.4.21.pom`:
  673 bytes from the portal,
  1376 from Maven Central,
  both depending on `org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21`.
- `org.jetbrains.kotlin.plugin.compose.gradle.plugin-2.5.0.pom`:
  703 bytes from the portal,
  1432 from Maven Central,
  both depending on `org.jetbrains.kotlin:compose-compiler-gradle-plugin:2.5.0`.

Maven Central's copy carries project metadata (a name among it) that the portal's does not.
Why the two publications differ was not traced:
the portal's side is a service whose source was not read.

Google's copy of Maven Central serves the same bytes as Maven Central for both.

## Verification

```bash
# From any folder
m=org/jetbrains/kotlin/jvm/org.jetbrains.kotlin.jvm.gradle.plugin/2.4.21/org.jetbrains.kotlin.jvm.gradle.plugin-2.4.21.pom
for base in https://plugins.gradle.org/m2/ https://repo.maven.apache.org/maven2/ https://maven-central.storage-download.googleapis.com/maven2/; do
  curl --silent --location "$base$m" | sha256sum
done
```

The first line differs from the other two,
which are equal.

Which repository each build takes its marker from,
read from the order in its `settings.gradle.kts`
and confirmed by which checksum Gradle recorded:

- The Kotlin linter asks the portal first:
  the portal's JVM marker is recorded.
- The Android app asks Google's repository,
  then Maven Central,
  then the portal:
  Maven Central's Compose marker is recorded.

The portal was asked for each of the 1093 distinct files the two checksum files name:
it answered `200` for these two markers and redirected (`303`) for the other 1091.

## Workaround

None needed.
The switch between Maven Central and Google's copy does not change which content a build gets,
since the two serve the same bytes,
and [the program that writes the files](../../package/gradle/write-library-checksums/README.md) records what each
build's own order asks for.

If a build ever needs both,
Gradle's guide has `also-trust` for it:
["It's common to have different checksums for the same artifact in different repositories"](https://docs.gradle.org/9.9.3/userguide/securing_dependencies.html#sec:trusting-several-checksums).
The tradeoff:
the program writes each file from nothing,
so an `also-trust` entry added by hand is lost at the next write until the program learns to keep it.
The quoted sentence and its anchor were found in the page fetched with `curl`;
the link was not opened in a browser.

## What does not work

Nothing was tried and rejected.

## Upstream filing decision

Nothing to file.

1. Upstream's fault:
   no defect is shown.
   Two publications of one version with different metadata and the same dependency is what the guide cited under
   "Workaround" calls common.
2. Can upstream fix it:
   not assessed,
   since the first constraint fails.
3. Supported use case:
   Gradle supports it with `also-trust`.
4. to 6.
   Not assessed;
   no prototype was made,
   as there is nothing to fix.

`.out-of-scope/` names no exemption for this.
`gh search issues` in `gradle/gradle` on 2026-12-25,
for "plugin marker pom differs maven central checksum
verification",
"marker pom plugin portal maven central different checksum" and "dependency verification plugin marker
different checksum",
returned no issue.
