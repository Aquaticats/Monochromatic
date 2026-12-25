# kotlin-linter

Monorepo-wide [detekt][] rule set enforcing KDoc on every Kotlin declaration,
the Kotlin counterpart of the repo's `require-tsdoc` oxlint rule for TypeScript.
It is the Kotlin sibling of `package/linter/monochromatic-lint`:
a standalone linter that each package's `lint:detekt` task runs over that package's Kotlin source root,
fanned out from the root `lint:detekt` task.

## Why this exists

detekt ships `UndocumentedPublicClass`,
`UndocumentedPublicFunction`,
and `UndocumentedPublicProperty`,
but they only cover the public API surface and cannot be configured down to private or local declarations.
The repo's documentation standard is "everywhere",
so a custom rule is required.

## The rule contract

`RequireKDoc` reports any declaration of a covered kind that has no preceding KDoc
(`KtDeclaration.docComment == null`).

Covered kinds:

- classes,
  interfaces,
  annotation classes (`KtClass`)
- objects and companion objects (`KtObjectDeclaration`)
- named functions,
  including member and local ones (`KtNamedFunction`)
- properties,
  including member and local `val`/`var` (`KtProperty`)
- secondary constructors (`KtSecondaryConstructor`)
- type aliases (`KtTypeAlias`)
- enum entries (`KtEnumEntry`)

Deliberately skipped,
mirroring `require-tsdoc`:

- parameters (documented via the owner's `@param`)
- primary constructors (documented by the class KDoc)
- property accessors (documented by the property)
- anonymous object literals,
  destructuring entries,
  and `init` blocks

The implementation replaces the walk that `Rule` comes with (it overrides `visit`):
it goes over every node of the file once,
children before their parent,
which reaches local and nested declarations,
and looks at each node that is a `KtDeclaration`.
The inherited walk calls itself once per level of the syntax tree,
so deeply nested source overflowed the stack;
this one follows the tree's own links and takes no stack for depth.
It looks for a declaration's KDoc among its own child nodes,
because the compiler's `docComment` property climbs to the top of the file for every declaration.

detekt itself still recurses on deeply nested source,
in its metrics,
its built-in rules and its `@Suppress` filter:
[what overflows and at what depth](../../../doc/troubleshooting/detekt-stack-overflow-on-deeply-nested-source.md).

### Tests on large and deeply nested sources

The package's `test` task runs the rule on small sources,
on very long and very deeply nested ones,
and through detekt's command line with the built jar as a plugin,
there also on sources that break off inside a comment,
a string or a class.
The timing tests compare one round's runs at half and full size,
never a number of milliseconds.

## How it runs monorepo-wide

The root `//:lint.detekt` target (in `BUILD`,
part of the `lint` aggregate through each package's `lint` task) fans out to each package's own `lint:detekt`,
which invokes the detekt CLI over that package's Kotlin source root with this module's jar on `--plugins`.
Detekt's default config stays active,
and this package adds `require-kdoc` on top:

```sh
pants --no-pantsd export-codegen //:lint.detekt    # scan every package's Kotlin sources
```

Global excludes drop build output,
`.gradle` caches,
build scripts (`.kts`),
and test sources (`**/src/test/**`,
`**/src/androidTest/**`) before parsing.

## Configuration

`detekt.yml` activates `require-kdoc` and leaves findings at detekt 2's default `error` severity,
so missing KDoc fails the run.
See the [default-config troubleshooting note](../../../doc/troubleshooting/detekt-default-config.md)
for the source trace.
The `allowOverride` rule option (default false) can let `override` members inherit documentation.

## Package tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/linter/kotlin:<task>`.
The Gradle wrapper reads the locked JDK path from `chromapm.lock.json` when
`JAVA_HOME` is unset or invalid,
so it finds the toolchain `chromapm` installed without a runner exporting it.

## Tests

`pants --no-pantsd export-codegen //package/linter/kotlin:test` runs them,
and the log names each test.
The task never counts as up to date,
because the tests read files all over the repository that Gradle does not track.

The push checks run them when a push changes this package or anything else they open
([which changes those are](../../monorepo-task/core-exec/README.md#the-kotlin-linters-tests)),
and the publish workflow runs them before it uploads.

## Maven Central publication

The published coordinates are `cat.aquati.monochromatic:detekt-rules:<version>`.
The release version is the `version` entry in `gradle.properties`.

A push to `main` that changes that value runs `.github/workflows/kotlin-linter-publish.yml`.
The workflow:

- builds the compiled,
  sources,
  and documentation JARs;
- generates the required POM metadata;
- signs every published artifact with OpenPGP;
- verifies MD5,
  SHA-1,
  SHA-256,
  and SHA-512 checksums;
- uploads one Maven-layout ZIP through Sonatype's Portal Publisher API with `AUTOMATIC` publishing;
- waits until Sonatype reports `PUBLISHED` or `FAILED`.

Maven Central versions are immutable.
Change `gradle.properties` to a version that has never been published.
Changing another line in that file without changing `version` does not publish.
If GitHub cannot read the pre-push version,
the workflow skips automatic publication and emits a warning;
use a manual non-dry run after confirming the intended version.

Use the `kotlin-linter-publish` workflow's **Run workflow** control for manual operation.
Its `dry-run` input defaults to `true`,
which builds and validates without contacting Sonatype.
Set `dry-run` to `false` to retry a release upload manually.

The repository's GitHub Actions secrets are:

- `MAVEN_CENTRAL_USERNAME`:
  Sonatype Portal user-token username;
- `MAVEN_CENTRAL_PASSWORD`:
  Sonatype Portal user-token password;
- `MAVEN_SIGNING_KEY`:
  ASCII-armored private OpenPGP key;
- `MAVEN_SIGNING_PASSWORD`:
  private-key passphrase.

The matching public key has fingerprint `5BB5 727B E92B 6283 BBD7 DA85 5E8E 6D8D 791B 1B45`
and is published on `keyserver.ubuntu.com`.
It expires on `2028-08-15`.
Extend or replace it before that date,
republish the public key,
and update both `MAVEN_SIGNING_*` secrets together.
A local recovery copy is held outside the repository.
Its passphrase is stored separately in the desktop secret service.

Sonatype's current requirements and API contract are documented in:

- <https://central.sonatype.org/publish/requirements/>;
- <https://central.sonatype.org/publish/publish-portal-api/>.

## Pants task environment declarations

`.github/workflows/kotlin-linter-publish.yml` runs
`pants --no-pantsd export-codegen //package/linter/kotlin:verify.publication`.
This rewritten workflow line is unapproved and non-final;
it has not run in GitHub Actions yet,
so the next real release tries it.
It was checked locally with `pants --no-pantsd list //package/linter/kotlin::`
and a probe that the target receives its declared environment variables;
the signed bundle build itself was not run,
because it needs the signing secrets.

[`pants-tasks.json`](pants-tasks.json) declares in `pants.tasks.env`
the environment names Pants copies into this package's tasks,
because a generated `BUILD` target receives only its `extra_env_vars` names.
`publish:bundle` declares `ORG_GRADLE_PROJECT_signingKey`
and `ORG_GRADLE_PROJECT_signingPassword`,
which the Gradle signing plugin reads as project properties;
the first step of `verify:publication` is planned from `publish:bundle`,
so the workflow's target receives them there.
The credentials are passed through by name because they come from
the GitHub Actions repository secrets `MAVEN_SIGNING_KEY` and `MAVEN_SIGNING_PASSWORD`
that the workflow's `Build and resolve signed Central bundle` step maps into its environment,
and the Gradle signing plugin reads them as project properties
rather than through the Node `@monochromatic-dev/env-local-json-core` reader
of the local encrypted `.env.local.json` store.
`FORBIDDEN_STRINGS_RULES`,
`PNPM_CONFIG_STORE_DIR`,
`SLINT_EMIT_DEBUG_INFO`
and `SLINT_ENABLE_EXPERIMENTAL_FEATURES`
are repository task settings that the package tasks already declare.
`JAVA_HOME` does not need passing:
`gradlew` finds the locked JDK from `chromapm.lock.json` when `JAVA_HOME`
is unset or invalid,
and the workflow puts its installed JDK on `PATH`,
which the generated target already copies.
The generator copies `JAVA_HOME` into this package's Gradle targets anyway,
which is harmless.

## Adding a rule

Add the rule class beside `RequireKDoc.kt`,
then register its factory in the map inside `KdocRuleSetProvider.kt`.
The `dev.detekt.api.RuleSetProvider` service file under `src/main/resources/META-INF/services/`
only needs the provider,
not individual rules.

[detekt]: https://detekt.dev
