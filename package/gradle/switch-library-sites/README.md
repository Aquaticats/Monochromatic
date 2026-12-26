# @monochromatic-dev/gradle-switch-library-sites

A Gradle script that switches a build between Google's copy of Maven Central and Maven Central by itself,
when one of the two does not serve a download.

**Written by Claude**,
unapproved and non-final.

## Which builds apply it

The Android app (`package/music-player/android-app`) and the Kotlin linter (`package/linter/kotlin`),
from the first block of their settings files,
so `./gradlew` run by hand has it too:

```kotlin
// settings.gradle.kts
pluginManagement {
    apply(from = "../../gradle/switch-library-sites/switch-library-sites.gradle.kts")
}
```

The same file works as an init script,
for a machine that wants it under every build:
copy it into the `init.d` folder of Gradle's user home under a name ending `.init.gradle.kts`.
A build that has it both ways switches in one layer.

## What it does

A download whose address starts with Maven Central's (`repo.maven.apache.org`,
`repo1.maven.org`) or with its copy's is asked of Google's copy first,
and of Maven Central second.
The addresses the build declares stay as they are,
so Gradle's caches stay valid.
Every other host passes through untouched,
and so does a repository declared with credentials.
A dynamic version or a snapshot is answered by the site asked first,
and the copy may lag behind;
neither build declares one.

- One site does not serve (429,
  500,
  any other error,
  a closed or broken connection,
  no answer):
  the other is asked.
- One site does not have the file (404):
  the other is asked.
  A release the copy has not taken over comes from Maven Central.
- One site does not have it and the other refuses:
  Maven Central's "not there" is believed.
  When only the copy says so and Maven Central refused,
  a library's description (`.pom`,
  `.module`,
  `maven-metadata.xml`) is reported as refused,
  since the copy may lag behind,
  and any other file is taken to be missing,
  since Gradle asks some only to see whether there are any.
- Neither has a library:
  the build fails,
  and a line names the library's file and both sites.
- Both refuse a file:
  the error names both sites.
- The first site does not serve three times in a row:
  the second is asked first for the rest of the build.

The lines it prints start with `library sites:`.
The push checks turn a site that did not serve into a notice,
and keep `DOWNLOAD REFUSED` for a build that ended on it.

Which site is first:
Google's copy.
Maven Central has answered GitHub's and rented machines with 429
([record](../../../doc/troubleshooting/gradle-compose-plugin-rate-limit.md)),
and the copy served every file of the trials.

## Why a script and not Gradle's own settings

`allowInsecureContinueWhenDisabled` covers a library's description and not its files,
and `artifactUrls` falls over on 404 alone
([finding](../../../doc/troubleshooting/gradle-does-not-take-a-file-from-another-repository-when-one-refuses-it.md)).

So the script stands in for Gradle's downloader of web addresses.
That means reaching into types Gradle promises nothing about.
A Gradle built otherwise makes it print `library sites: switching is off` and leave the build to Gradle alone.
The push checks fail on that line,
so a Gradle update that breaks the switch is seen.

## The plugin portal's redirects

The Gradle plugin portal answers a file it does not hold with `303 See Other` to Maven Central.
The Kotlin linter asks the portal before Maven Central for its plugins,
so a refusal by Maven Central came back under the portal's address and ended the build
(run 51711878199 on 2026-12-24).
When a repository's download fails and Gradle's error names an address of Maven Central or of its copy,
the script asks the two library sites for that file.
Gradle names the address it was sent to for a refused status alone:
a connection that breaks or stays silent behind a redirect is not recognised,
and ends the build as before.

## What it costs

- Nothing refuses:
  the requests of a build without it,
  plus one more for each file the copy does not have,
  since Maven Central is then asked too.
- The first site refuses for the whole build:
  three refused requests,
  and those already under way.
- The first site never answers:
  each of those waits Gradle's read timeout,
  30 s unless a build sets it.
  With the stand-in build's 3 s read timeout,
  the speed test measured the wait at 3006.2 to 3008.9 ms.
- A Gradle user home without compiled scripts,
  a GitHub run among them:
  compiling the script took 4.0 to 5.7 s in three traced builds under Gradle 9.9.3.
  With the compiled script kept,
  the speed test compares Gradle's own total build time from its profile report,
  five turns each with and without the script in one Gradle daemon:
  five runs on a rented Google Cloud `n2-standard-2` (2 vCPUs,
  8 GiB) measured 0.97 to 1.03 times the build without
  it,
  with the fastest turn 1038 to 1098 ms against 1022 to 1080 ms.
  The test's bound is 1.6.

## What it does not cover

A refusal by one of these ends the build as before:

- Google's own repository (`dl.google.com`,
  `google()`).
- The Gradle plugin portal (`plugins.gradle.org`).
  The linter asks it before Maven Central for its plugins,
  and Gradle gives up the search when it refuses.
- The download of Gradle itself (`services.gradle.org`),
  which the wrapper does before Gradle runs.

Also outside it:
a program that downloads by itself,
a `buildSrc` or included build whose settings do not apply it,
and publishing.

## Test

```bash
# From the repository root
pants --no-pantsd export-codegen //package/gradle/switch-library-sites:test.unit
```

It runs both builds' Gradle against two repositories on this machine that misbehave as told,
and takes about five minutes here and three on a GitHub runner.
It needs a JDK that Gradle runs on (`JAVA_HOME`) and each build's Gradle,
which its wrapper fetches when it is not there.

`src/how-long-a-build-with-the-script-takes.unit.test.ts` times the Android app's Gradle 9.9.3.
It compares Gradle's own total build time from its profile report with the script against the same small build without
it,
alternating turns in one Gradle daemon while both stand-in sites serve at once,
and checks that a silent first site costs the read timeout the stand-in build declares.
The bound is 1.6,
one and a half times the highest of five runs measured on unchanged code,
rounded up to a tenth.
A planted 1.5 s processor cost made the build with the script take 2.55 times the control and fail that bound.

The push checks' package tests job runs it when this package,
what it depends on,
or either build's Gradle wrapper changes,
so a Gradle update that moves what the script reaches into is seen there too.
It needs nothing the job's runner does not already have.
The system property `monochromatic.librarySites`,
two addresses with a comma between,
puts stand-ins in place of the two sites;
no build sets it.
