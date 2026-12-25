# Gradle 9.9.3 and 9.8.1 do not take a library's file from another repository when one refuses it

**Written by Claude** on 2026-12-24,
unapproved and non-final.

## Symptom

A build declares two repositories that hold the same libraries.
One of them answers `429 Too Many Requests` or `500`,
closes the connection,
or does not answer.
The build ends,
although the other repository has the file.

Against stand-in repositories on this machine,
under Gradle 9.9.3,
the errors read:

```text
# first repository refuses everything, no property set
- Plugin Repositories (could not resolve plugin artifact 'test.standin.plugin:test.standin.plugin.gradle.plugin:1.0')

# first repository serves the POM and refuses the JAR, property set on both
> Could not download lib-1.0.jar (test.standin:lib:1.0)
   > Could not get resource 'http://127.0.0.1:39773/test/standin/lib/1.0/lib-1.0.jar'.
      > Could not GET 'http://127.0.0.1:39773/test/standin/lib/1.0/lib-1.0.jar'.
         > Received status code 429 from server: Too Many Requests

# first repository serves every JAR and refuses one other POM, property set on both
> Could not download lib-1.0.jar (test.standin:lib:1.0): Repository first is disabled due to earlier error below:
```

## Root cause

Gradle has a setting that continues past a repository it gave up on:
[`UrlArtifactRepository.getAllowInsecureContinueWhenDisabled()`][property],
`false` by default,
since 9.3.0.
It is what `isContinueOnConnectionFailure()` reads in the excerpt of
[the Compose plugin record](gradle-compose-plugin-rate-limit.md).

It covers the search for a library's description (POM or module file),
and not the library's files.
[`ErrorHandlingModuleComponentRepository.java`][disabled] says so:

```java
// ErrorHandlingModuleComponentRepository.java
// Artifact can only be resolved from the same repository as the metadata
// So continue does not make sense here
boolean disabledIsFatal = !continueOnConnectionFailure || result instanceof BuildableArtifactFileResolveResult;
```

So once a repository is disabled,
every file of a library it described fails,
also a file it would still have served.

A repository that is not yet disabled gets no second chance elsewhere either.
[`DefaultExternalResourceArtifactResolver.java`][coords] walks the address patterns,
`artifactUrls` among them,
and moves on only when one answers "not there":

```java
// DefaultExternalResourceArtifactResolver.java
} catch (Exception e) {
    throw ResourceExceptions.getFailed(location.getUri(), e);
}
```

## Verification

Versions:
Gradle 9.9.3 (the Android app) and 9.8.1 (the Kotlin linter),
JDK Temurin 21.0.13.1,
against two repositories on `127.0.0.1` with no other network.

The observations of Gradle's own setting come from a one-off probe against stand-ins under Gradle 9.9.3,
whose scratch build is not kept;
for 9.8.1 they rest on the same line in its source.
The test of [`package/gradle/switch-library-sites`](../../package/gradle/switch-library-sites/README.md)
drives both versions against stand-ins with the script,
and shows that without it a refusing first site fails the build:

```bash
# From the repository root
pants --no-pantsd export-codegen //package/gradle/switch-library-sites:test.unit
```

Observed with `allowInsecureContinueWhenDisabled` set on both repositories and no script,
Gradle 9.9.3:

### Continues with the second repository

- The first answers 429 or 500,
  or closes the connection,
  for everything:
  plugin marker,
  `buildscript` classpath,
  the plugin of a settings file's own `plugins {}` block and a plain dependency.
- The first never answers:
  continues,
  after 378 s for four libraries at Gradle's default 30 s read timeout.

### Fails

- The first serves every POM and answers 429 for a JAR.
- The first answers 429 for one POM and serves everything else:
  the files of libraries described earlier fail with "Repository first is disabled".
- `artifactUrls(second)` on the first,
  with its JAR answering 429.
  With the JAR answering 404 it does take the file from the second.

Without the property the first failing answer ends the build,
for plugin markers as for the rest.

## Verified workaround

[`package/gradle/switch-library-sites`](../../package/gradle/switch-library-sites/README.md):
a script that stands in for Gradle's downloader and asks the second site for any request the first does not serve.

It reaches into [`RepositoryTransportFactory`][factory]'s private list of downloaders,
which moved from [another package in 9.8.1][older].
Tradeoffs:

- Gradle promises nothing about these types.
  A Gradle built otherwise makes the script print `library sites: switching is off` and do nothing,
  which the push checks treat as a failure.
- It applies to Maven Central's content alone,
  which two sites hold.
- A file one site lacks while the other refuses is taken to be missing.

## What does not work

- The property alone:
  it leaves every refused file,
  and costs a hanging repository's timeout once for each repository declaration.
- `artifactUrls`:
  falls over to the next address on 404 alone.
- A second run with the order turned round:
  the owner asked for builds that switch by themselves.
- A small proxy inside the build,
  declared as the repository:
  Gradle's caches are keyed by the repository's address,
  so the port would have to be fixed,
  and builds of several worktrees run at once on one machine.
  This was reasoned from the source and not tried.

## Upstream filing decision

Nothing filed,
and no draft:
the first constraint fails.

- Upstream's fault:
  no.
  The source says a file is taken only from the repository that described its library,
  and the [user guide](https://docs.gradle.org/9.9.3/userguide/graph_resolution.html#sec:repository-disabling)
  gives reproducibility as the reason for giving a repository up.
- Whether upstream could change it,
  supports this use,
  takes outside contributions or would accept it,
  and a prototype:
  not assessed,
  because the first constraint already fails.
- `.out-of-scope/` holds no entry for Gradle.
- Searched on 2026-12-24:
  `gh search issues --repo gradle/gradle` for `allowInsecureContinueWhenDisabled`,
  "Repository is disabled due to earlier error artifact next repository",
  "download artifact from next repository on 429" and "fallback to next repository when artifact download fails":
  no issue.
  `gh search prs` found [the pull request that added the property](https://github.com/gradle/gradle/pull/36060),
  merged,
  whose description names no file download.
- Filing anything would put a person's account in front of the maintainers,
  and is that person's decision.

[property]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/subprojects/core-api/src/main/java/org/gradle/api/artifacts/repositories/UrlArtifactRepository.java#L87-L96
[disabled]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/platforms/software/dependency-management/src/main/java/org/gradle/api/internal/artifacts/ivyservice/ivyresolve/ErrorHandlingModuleComponentRepository.java#L217-L228
[coords]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/platforms/software/dependency-management/src/main/java/org/gradle/api/internal/artifacts/repositories/resolver/DefaultExternalResourceArtifactResolver.java#L139-L158
[factory]: https://github.com/gradle/gradle/blob/0dd6ee0b627383856db81ba6635c3fc6718160ce/platforms/software/dependency-management-resources/src/main/java/org/gradle/internal/resource/transport/RepositoryTransportFactory.java#L55-L56
[older]: https://github.com/gradle/gradle/blob/39daf39feb60a18b1b6ddccde53366522fef516f/platforms/software/dependency-management/src/main/java/org/gradle/api/internal/artifacts/repositories/transport/RepositoryTransportFactory.java#L52-L53
