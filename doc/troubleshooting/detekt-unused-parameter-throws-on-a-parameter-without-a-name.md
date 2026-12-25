# detekt 2.0.0-alpha.6 ends a run with an exception when a function has a parameter without a name

Observed on 2026-12-24 with detekt `2.0.0-alpha.6` and Temurin `21.0.13`,
while giving `package/linter/kotlin` broken sources.

## Symptom

A run over a file holding half-written Kotlin ends with exit status 1 and no findings:

```text
java.lang.IllegalStateException: Analyzing <file> led to an exception.
Caused by: java.lang.IllegalStateException: not identifier: <no name provided>
```

The smallest source seen to do it is one line:

```kotlin
// Probe.kt
fun f(: Int) {}
```

`fun f(class) {}` does the same.

## Root cause

The built-in rule `UnusedParameter`
[reads each parameter's name as an identifier](https://github.com/detekt/detekt/blob/401c64bf232db0dcb054a7cfd0ca5fed3a095bc6/detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnusedParameter.kt#L92-L99):

```kotlin
// detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnusedParameter.kt
function.valueParameterList?.parameters?.forEach { parameter ->
    val name = parameter.nameAsSafeName.identifier
```

A parameter the parser could not name has the special name `<no name provided>`,
and asking a special name for its identifier throws.

## Verification

Run from `package/linter/kotlin`.

```sh
# doc/troubleshooting/detekt-unused-parameter-throws-on-a-parameter-without-a-name.md: reproduction
mkdir --parents "${HOME}/temp/agent/detekt-nameless/src"
printf 'fun f(: Int) {}\n' > "${HOME}/temp/agent/detekt-nameless/src/Probe.kt"
./gradlew detektCheck -PdetektInput="${HOME}/temp/agent/detekt-nameless/src" --offline --no-daemon
```

- Fails:
  the two sources under "Symptom",
  with the default rules on.
- Works:
  a file ending inside a comment or a string,
  and a class without its closing brace,
  are read and reported
  (`reportsTheDeclarationsOfSourcesThatBreakOff` in `RequireKDocThroughDetektCommandLineTest`).
  The package's own rule alone also reads `)))} fun ( class {{{ val = ` without an exception.

## Verified workarounds

Turn the rule off in the configuration:

```yaml
# detekt.yml
style:
  UnusedParameter:
    active: false
```

The tradeoff is that unused parameters are no longer reported.
The source that triggers it does not compile,
so the compiler reports it anyway.
This repository does not turn the rule off.

## What does not work

Nothing else was tried.

## Upstream filing decision

Do not file.

1. Upstream's fault:
   yes,
   a rule should not end a run on a parameter without a name.
2. Can upstream fix it:
   yes,
   by skipping a parameter whose `nameIdentifier` is absent.
3. Supported use:
   not met.
   detekt analyses sources that compile.
4. Contributions welcome:
   yes,
   with a person's review and a disclosure
   ([`CONTRIBUTING.md`](https://github.com/detekt/detekt/blob/d8ea649f0970a2b0b2ecdfd5e95d17a700220550/.github/CONTRIBUTING.md)).
5. Likely to be fixed:
   no signal either way.
6. Prototype:
   not built.
   Constraint 3 fails.

`gh search issues` and `gh search prs` on `detekt/detekt` on 2026-12-24 for `not identifier UnusedParameter`,
`"no name provided"` and `UnusedParameter identifier` gave no issue about this.
`main` at `d8ea649f09` still reads `nameAsSafeName.identifier` in that rule.
The releases `2.0.0-alpha.7` and `2.0.0-alpha.8` were not run.

Filing would put a person's account in front of the maintainers;
whether to do so is that person's decision.
