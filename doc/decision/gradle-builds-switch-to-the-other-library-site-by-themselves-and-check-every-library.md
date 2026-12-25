# Gradle builds switch to the other library site by themselves, and check every library

**Written by Claude**,
session "CI setup coverage and rule enforcement",
from the owner's answers of 2026-12-24T20:10-05:00.

## Switching between Maven Central and Google's copy

The owner was asked where Gradle builds should look first for libraries:
at Maven Central,
which sometimes answers GitHub's machines with HTTP 429,
or at the copy of it that Google runs.
The question said that Google's copy did not refuse in our trials,
that all 170 files of the Kotlin linter's build were there,
that both ways took 52 to 53 seconds,
that 169 files were identical byte for byte,
and that the last one matches Maven Central's own version while today it comes from a third site.
The choices were "Google's copy first (Recommended)" and "Leave it as today".
The owner wrote instead:

> Auto failover.

Read as:
a Gradle build switches by itself to the other site when one refuses,
for the Android app and the Kotlin linter,
on GitHub and on this computer.
Which of the two is asked first is left to the work.

Gradle does not do that on its own.
It asks the next repository when one answers 404,
and stops the build on a 429
([what is known](../troubleshooting/gradle-compose-plugin-rate-limit.md)).

## Checksums

Asked whether Gradle should refuse a library whose content differs from what was recorded,
the owner chose:

> Record and check them (Recommended)

The option said:
one generated file for each Gradle build with a checksum for each library;
a replaced or damaged library stops the build;
every library update has to write the file anew,
which the daily update is to do by itself.

## State

- Switching:
  on `main` since 2026-12-24T23:47-05:00,
  as `package/gradle/switch-library-sites`,
  used by the Android app and the Kotlin linter.
  It wraps Gradle's internal downloader,
  because Gradle's own setting for this covers a library's description and not its files
  ([what was tried](../troubleshooting/gradle-does-not-take-a-file-from-another-repository-when-one-refuses-it.md)).
  When a Gradle has moved those internals,
  the build goes on without the switch,
  says so,
  and the push checks fail on that line.
  Written by Claude;
  the owner chose that builds switch,
  not how.
- Checksums:
  in work.
