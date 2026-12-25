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
# Only the builds whose library declarations changed since their file was committed
pants --no-pantsd export-codegen //package/gradle/write-library-checksums:write.moved
```

Run the first after changing a library version,
a plugin version or Gradle's own,
and commit the files with the change.
Until then the build stops with `Dependency verification failed`.
The daily update runs the second and commits what it wrote.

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
