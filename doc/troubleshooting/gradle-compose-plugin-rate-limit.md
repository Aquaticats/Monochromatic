# Gradle 9.9.3 can report a missing Kotlin Compose plugin when Maven Central returns HTTP 429

## Symptom

The owner asked why a second attempt on the same GitHub runner failed.
Codex reproduced the failure in the [paired runner experiment][experiment] on 2026-12-17T00:08:45-05:00.
These lines came from the same Gradle invocation.
The first line is shortened after the host.

```text
# package/music-player/android-app, Gradle help log
Failed to get resource: GET. [HTTP 429: https://repo.maven.apache.org/…
- Plugin Repositories (could not resolve plugin artifact 'org.jetbrains.kotlin.plugin.compose:org.jetbrains.kotlin.plugin.compose.gradle.plugin:2.5.0')
```

The earlier release attempts in runs 49964574402 and 49976778274 lacked that HTTP evidence.
Their cause remains unknown.
There is no evidence here of a repository change breaking GitHub or of which identifier the service rate limits.

## Root cause

The runner needs the plugin marker POM before Gradle can configure the Android project.
The Maven Central request for that POM returned **429 Too Many Requests**.
In [`NetworkingIssueVerifier.java:52-64`][classify] Gradle treats 429 as transient.

```java
// NetworkingIssueVerifier.java
return statusCode == HttpStatus.SC_REQUEST_TIMEOUT || statusCode == HttpStatus.SC_TOO_MANY_REQUESTS;
```

The retry loop in [`ErrorHandlingModuleComponentRepository.java:266-280`][retry] has a limit.

```java
// ErrorHandlingModuleComponentRepository.java
boolean transientNetworkingIssue = NetworkingIssueVerifier.isLikelyTransientNetworkingIssue(failure);
boolean doNotRetry = NetworkingIssueVerifier.isLikelyPermanentNetworkIssue(failure) || !transientNetworkingIssue;
if (doNotRetry || retries == maxTentativesCount) {
```

A direct request to the Plugin Portal succeeded.
That alone says nothing about whether Gradle reaches that repository.
[`RepositoryChainComponentMetaDataResolver.java:165-174`][queue] can stop the search on a disabled repository.

```java
// RepositoryChainComponentMetaDataResolver.java
if (request.isRepositoryDisabled() && !request.isContinueOnConnectionFailure()) {
    // Clear the queue only if repo is now disabled, and we can't continue with it disabled
    queue.clear();
    failures.markFatalError();
}
```

[`ArtifactRepositoriesPluginResolver.java:179-186`][exists] reduces resolution failures to a Boolean.

```java
// ArtifactRepositoriesPluginResolver.java
ArtifactView lenientView = configuration.getIncoming().artifactView(view -> {
    view.setLenient(true);
});
return lenientView.getArtifacts().getFailures().isEmpty();
```

When the check fails for this requested plugin,
[`ArtifactRepositoriesPluginResolver.java:65-73`][missing] produces the same summary as a missing coordinate.

```java
// ArtifactRepositoriesPluginResolver.java
return handleNotFound("could not resolve plugin artifact '" + getNotation(markerDependency) + "'");
```

## Verification

Read the [recorded experiment][experiment] to reproduce the comparison independently of today's rate limit.
To test the current path use a disposable Gradle home on an Android build host.
The local probe needs no signing key.
A warm cache may skip the request entirely.

```bash
# From the repository root
gh run view 49981048907 --repo Aquaticats/Monochromatic --log
cd -- package/music-player/android-app
mkdir --parents "$HOME/temp/agent"
chmod 700 "$HOME/temp/agent"
export GRADLE_USER_HOME="$(mktemp --directory "$HOME/temp/agent/compose-resolution-XXXXXXXX")"
./gradlew help --no-daemon --info --stacktrace
```

### Working requests

One Ubuntu 24.04 runner received HTTP 200 from Maven Central,
resolved Compose 2.5.0 and completed `help`.
Both runners saw 404 at Google's repository and 200 from the Plugin Portal.
Those responses alone did not distinguish the outcomes.

### Failing requests

The other runner saw HTTP 429 on both direct `HEAD` and `GET` requests to Maven Central.
Gradle logged three 429 responses for the Compose marker per invocation.
Inspect the resource failures before treating the summary as a bad version.

## Verified workarounds

### The builds switch library sites by themselves

The Android app and the Kotlin linter apply
[`package/gradle/switch-library-sites`](../../package/gradle/switch-library-sites/README.md):
Maven Central's content is asked of Google's copy first and of Maven Central second,
for plugin markers,
`buildscript` blocks,
libraries and their files.
A refusal by one is served by the other,
within one run.
It does not cover the plugin portal,
Google's own repository or the Gradle distribution.
Why Gradle's own setting is not enough:
[a refused file is not taken from another repository](gradle-does-not-take-a-file-from-another-repository-when-one-refuses-it.md).

### The plugin portal sends Gradle on to Maven Central

A refusal that reads as Maven Central's can come through the plugin portal:
`plugins.gradle.org` answers a file it does not hold with `303 See Other` to `repo.maven.apache.org`
(read with `curl --head` on 2026-12-24 for `kotlin-gradle-plugins-bom-2.4.21.pom`).
The Kotlin linter asks the portal first for its plugins.
In run 51711878199 on 2026-12-24 its build ended with
`Could not get resource 'https://plugins.gradle.org/m2/…'` over
`Could not GET 'https://repo.maven.apache.org/maven2/…'` and status 429,
while the Android app's builds in the same job switched to Google's copy and passed.
The switching script takes such a refused file from the two library sites.

### Rerunning the job

Rerunning the failed jobs of 49976778274 succeeded while retaining the completed desktop jobs.
For an affected run with intact artifacts use the [release runbook](../runbook/release-the-music-player.md).

```bash
# From the repository root, with the failed run's identifier in RUN_ID
gh run rerun "$RUN_ID" --failed
```

The [handoff fixture][handoff] exercised an injected plugin error on the primary job.
The replacement alone reached the simulated upload.
It spends another Android job and may encounter the same limit.
It cannot repair a missing plugin version.
The fixture did not sign or publish a release.

The [download cache](../decision/ci-caching.md#gradle-downloads-for-the-player) lets warm builds reuse dependencies.
Codex ran the same 53 Gradle tasks with a cold home and with a restored home offline.
The offline exercise excluded production signing and the native engine.
A new dependency or cache miss can still require the network.

### Google's mirror on a rented machine

On Beam,
Maven Central refused downloads with `Received status code 429 from server: Too Many Requests`,
and two Android runs in a row ended before their first test on 2026-12-24.
`mvm run-commit` therefore writes a Gradle init script on every machine it prepares for Gradle
(`package/mvm/cli/src/backend/run-commit/run-commit-gradle-mirror.ts`):
a repository that points at Maven Central loads from `https://maven-central.storage-download.googleapis.com/maven2/`,
and Maven Central is added back as the last repository.

Seen on Beam on 2026-12-24,
with the Android app's `:app:testDebugUnitTest`:
a run on a new machine and a second one from its saved state ended without a 429,
and the Gradle cache of that state named the mirror 398 times and Maven Central never.

Seen with Gradle 9.9.3 against local stand-in repositories:
a library the mirror answers `404` for is looked for in the later repositories
and then in Maven Central,
and a library another repository holds does not reach Maven Central.

What it costs:

- A library only Maven Central holds,
  newer than the mirror's copy,
  is still asked of Maven Central,
  which may refuse.
- Google's repository,
  the plugin portal and the Gradle distribution keep their addresses.
- A plugin of a settings file's own `plugins {}` block
  and a classpath of a build file's `buildscript {}` block are resolved before Maven Central is added back,
  so they come from the mirror or another repository.
- The downloads depend on a mirror that Maven Central's operator does not run.

The GitHub job of the Android app does not write this init script:
the builds apply the switching script from their settings files.

## What does not work

On the affected runner another invocation,
`--refresh-dependencies` and an empty Gradle home each produced the same error.
Deleting a working cache can increase the number of requests.

## Upstream filing decision

Nothing to add to [Gradle issue 23836][diagnostic] or [issue 25125][repository].
The former covers plugin failure details and the latter covers misleading repository failures.
Codex searched the tracker and found 32421 already marked as a duplicate.
The owner requested deeper investigation and runner resilience.
This record cites no approval for an external filing.

### Six constraints and readiness (2026-12-17T00:40:07-05:00)

- Attribution fails for the 429 itself.
  The response came from Maven Central.
- Gradle can improve the diagnostic where it discards the cause.
- Plugin marker resolution is exercised by the wrapper here.
  The test does not establish a promise to continue after 429.
- Existing reports are the right discussion.
  Contribution policy and intake automation were not audited for a new submission.
- Open reports show prior interest.
  No acceptance or delivery date is inferred.
- No upstream rate-limit prototype applies.
  The runner handoff is a consumer change.

Codex checked the installed version,
the pinned source,
the reproduction logs and the repository's `.out-of-scope/` records.
No matching exemption was found.
Other maintained versions,
upstream forks and a filing workflow were not tested.
No issue or comment was sent.

[experiment]: https://github.com/Aquaticats/Monochromatic/actions/runs/49981048907
[handoff]: https://github.com/Aquaticats/Monochromatic/actions/runs/49981820746
[diagnostic]: https://github.com/gradle/gradle/issues/23836
[repository]: https://github.com/gradle/gradle/issues/25125
[missing]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/platforms/extensibility/plugin-use/src/main/java/org/gradle/plugin/use/resolve/internal/ArtifactRepositoriesPluginResolver.java#L65-L73
[exists]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/platforms/extensibility/plugin-use/src/main/java/org/gradle/plugin/use/resolve/internal/ArtifactRepositoriesPluginResolver.java#L179-L186
[classify]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/platforms/software/dependency-management/src/main/java/org/gradle/api/internal/artifacts/repositories/transport/NetworkingIssueVerifier.java#L52-L64
[retry]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/platforms/software/dependency-management/src/main/java/org/gradle/api/internal/artifacts/ivyservice/ivyresolve/ErrorHandlingModuleComponentRepository.java#L266-L280
[queue]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/platforms/software/dependency-management/src/main/java/org/gradle/api/internal/artifacts/ivyservice/ivyresolve/RepositoryChainComponentMetaDataResolver.java#L165-L174
