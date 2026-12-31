# detekt 2.0.0-alpha.6 rejects slint-compose's generated Kotlin and copied trial host with 1,455 default-rule and RequireKDoc findings

## Symptom

The repository's Kotlin linter reports error findings on the trial `screensonce` app's copies of
slint-compose's generated Kotlin support files and on `PhoneCheck.kt`,
although those files are copied
generator output and a short trial host,
not player code written for this repository's style.

The run on the Beam machine for the trial commit reported:

```text
e: .../app/src/screensonce/kotlin/screens/support/Enums.kt:4:12 Class and Object names should match the pattern: [A-Z][a-zA-Z0-9]* [ClassNaming]
e: .../app/src/screensonce/kotlin/trial/screensonce/PhoneCheck.kt:9:1 androidx.compose.foundation.layout.* is a wildcard import. Replace it with fully qualified imports. [WildcardImport]
e: .../app/src/screensonce/kotlin/trial/screensonce/PhoneCheck.kt:25:18 Missing KDoc on function 'onCreate'. [RequireKDoc]
```

The default rules fired (`ClassNaming`,
`MaxLineLength`,
`VariableNaming`,
`WildcardImport`,
`FunctionNaming`,
`MagicNumber`,
and others) and the custom `RequireKDoc` rule fired 947 times.
The same run also reported
`detektCheck` finished with exit code 2.

## Root cause

`package/linter/kotlin/build.gradle.kts` runs detekt over the whole input root a package passes with
`-PdetektInput`,
here `app/src`:

```kotlin
"--input", inputPath.get(),
"--config", configFile,
"--build-upon-default-config",
"--plugins", ruleJar.get().asFile.absolutePath,
"--excludes",
"**/build/**,**/.gradle/**,**/node_modules/**,**/*.kts,**/src/test/**,**/src/androidTest/**",
```

Those excludes are the only file-level excludes,
and `package/linter/kotlin/detekt.yml` has no exclude list.
The trial app stores the generated Kotlin under `app/src/screensonce/kotlin`,
which is not a `.kts` file,
test
source,
or build output.
slint-compose's `SongList.kt` already carries `@file:Suppress("ALL")`,
which is why
it produced no findings,
while its support files and the trial host did not.

The generated support files are produced by a generator trial that is never merged into the player release,
and the owner's `PhoneCheck.kt` is a trial host copied from `example/PhoneCheck.kt`.
Rewriting a thousand lines
of generated support code to satisfy detekt's style and KDoc rules would diverge from the generator output
and from the owner's trial.
A per-file annotation is the narrowest change available without widening the
monorepo linter's excludes or disabling its rules.

## Verification

Tool and versions:
detekt `2.0.0-alpha.6` (`package/linter/kotlin/gradle.properties`),
Kotlin sources under `package/music-player/android-app/app/src/screensonce/kotlin`.

Failing catalog before the suppression:
`./gradlew detektCheck -PdetektInput=../../music-player/android-app/app/src --no-daemon --console=plain`
in `package/linter/kotlin` on the Beam machine reported 1,455 findings across `screens/support/*.kt` and
`trial/screensonce/PhoneCheck.kt` and exited with failure.

Passing catalog after adding `@file:Suppress("ALL")` to those files:
the same `detektCheck` command reports no findings from the trial files and succeeds.
