# Library checksums of the Gradle builds

Writes `gradle/verification-metadata.xml` of the Android app's build and of the Kotlin linter's build:
a SHA-256 checksum of every library file each build downloads.
Gradle checks every download and every cached library against it
and stops the build when one does not match,
so a library a repository replaced,
or a copy damaged on a disk,
never reaches a build
([the decision](../../../doc/decision/gradle-builds-switch-to-the-other-library-site-by-themselves-and-check-every-library.md)).

## Write the files

```bash
# From the repository root: both builds
pants --no-pantsd export-codegen //package/gradle/write-library-checksums:write
# Only the builds whose library declarations are not those their file was written from
pants --no-pantsd export-codegen //package/gradle/write-library-checksums:write.moved
# Name those builds and write nothing: a line each, the build's name, a tab and its folder
node package/gradle/write-library-checksums/src/write-library-checksums.ts --list-moved
```

Run the first after changing a library version,
a plugin version or Gradle's own,
and commit the files with the change.
Until then the build stops with `Dependency verification failed`.
The daily update lists the builds that are due,
runs the second command for them on a rented machine,
and commits what it wrote.

It needs what the builds need (the locked JDK,
Android SDK and Rust toolchain of `chromapm install`) and the network,
and it builds the app and the linter,
since Android's build fetches some tools only while a task runs.

## When content changed under the same version

A file is written from nothing,
so a library no longer used leaves it.
Before the new file replaces the old one,
the two are compared:
a library file both name,
under the same version,
with a checksum the old file does not accept,
is not recorded.
The program puts the old file back,
names each such file and fails.
A repository that replaced a published library,
or a damaged download,
is the reason to expect.
To accept the new content after finding out which,
delete those entries from the file and run again.

## Two repositories, one version

A checksum names a file's content,
whichever repository it came from.
On 2026-12-25 every file of the two builds that Maven Central holds had the same content on Google's copy of it,
so [the switch between the two](../switch-library-sites/README.md) never changes what a build gets.
Should the copy ever differ for a file,
a build that takes it from there stops with `Dependency verification failed`,
which names the file and the repository:
that is the check doing its work,
and nothing here accepts a second content for a file.
The plugin portal does differ from Maven Central in two plugin marker files
([what differs](../../../doc/troubleshooting/gradle-plugin-portal-and-maven-central-serve-different-marker-poms.md));
each build records the one its own repository order asks for.

## What is not checked

- The first record of a library is what the repository served when the file was written.
- `-sources` and `-javadoc` archives pass unchecked:
  an editor fetches them to show documentation,
  and no build runs them.
- Signatures are not checked,
  only checksums.
- The files are written on Linux,
  so a library with a file per operating system (Android's `aapt2`) has the Linux one.
  A build of the app on another system stops until that file is recorded too.

## Test

```bash
# From the repository root
pants --no-pantsd export-codegen //package/gradle/write-library-checksums:test.unit
```

It writes a file for a small build against a repository on this machine,
under each build's Gradle,
then replaces,
damages and updates the library and checks what Gradle and this program do.

It also checks that reading and comparing checksum files takes time in proportion to the libraries they record.
