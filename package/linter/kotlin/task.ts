/**
 Package tasks mirrored from the matching `mise.toml` for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  "build": {
    "description": "Compile the Kotlin linter jar",
    "run": "./gradlew jar --no-daemon --console=plain"
  },
  "publish:bundle": {
    "description": "Build the signed Central bundle",
    "run": "./gradlew centralBundle --no-daemon --console=plain"
  },
  "verify:publication": {
    "description": "Build the signed Central bundle and resolve it from a disposable consumer project",
    "depends": [
      "publish:bundle",
      "verify:publication:consumer"
    ]
  },
  "verify:publication:consumer": {
    "description": "Resolve the built bundle from a disposable consumer project",
    "run": {
      "shell": "node --input-type=module-typescript -e",
      "run": "{\n  const forwardedSource = process.execArgv.at(-1) ?? ''\n  const forwardedMarker = '// mise appends forwarded arguments after this comment'\n  const forwardedMarkerStart = forwardedSource.indexOf('\\n' + forwardedMarker)\n  if (forwardedMarkerStart !== -1) {\n    const forwardedTail = forwardedSource.slice(forwardedMarkerStart + 1 + forwardedMarker.length)\n    if (forwardedTail !== '') {\n      const taskName = process.env.MISE_TASK_NAME ?? 'this task'\n      if (!forwardedTail.startsWith(' ')) {\n        throw new Error('cannot read the arguments mise pasted into this script: ' + taskName + ' takes no arguments, but its body continues past the forwarded-arguments marker comment. End the task body with the marker comment.')\n      }\n      const givenWords = forwardedTail.slice(1)\n      const hasLineBreak = /[\\n\\r\\u2028\\u2029]/u.test(givenWords)\n      throw new Error(taskName + ' takes no arguments, but was given ' + JSON.stringify(givenWords) + ' after --' + (hasLineBreak ? ', and a word contains a line break that ended the marker comment so the rest was read as script source' : '') + '; none of its body ran. Remove the arguments.')\n    }\n  }\n}\n\nconst { execFileSync } = await import('node:child_process')\nconst { mkdirSync, readFileSync, rmSync, writeFileSync } = await import('node:fs')\nconst { join } = await import('node:path')\nconst { pathToFileURL } = await import('node:url')\nconst packageRoot = process.env.MISE_CONFIG_ROOT ?? process.cwd()\nconst properties = readFileSync(join(packageRoot, 'gradle.properties'), 'utf8')\nconst versionLine = properties.split('\\n').find((line) => line.startsWith('version='))\nif (versionLine === undefined) { throw new Error('gradle.properties has no version entry') }\nconst version = versionLine.slice('version='.length).trim()\nconst consumerRoot = join(packageRoot, 'build', 'publication-consumer')\nconst repositoryRoot = join(packageRoot, 'build', 'central-staging')\nrmSync(consumerRoot, { force: true, recursive: true })\nmkdirSync(consumerRoot, { recursive: true })\nwriteFileSync(join(consumerRoot, 'settings.gradle'), \"rootProject.name = 'publication-consumer'\\n\")\nwriteFileSync(join(consumerRoot, 'build.gradle'), `\nplugins { id 'java' }\nrepositories {\n    exclusiveContent {\n        forRepository {\n            maven { url = uri(System.getenv('PUBLICATION_REPOSITORY')) }\n        }\n        filter {\n            includeGroup 'cat.aquati.monochromatic'\n        }\n    }\n    mavenCentral()\n}\ndependencies {\n    runtimeOnly 'cat.aquati.monochromatic:detekt-rules:${version}'\n}\ntasks.register('resolvePublication') {\n    doLast {\n        def artifact = configurations.runtimeClasspath.resolvedConfiguration.resolvedArtifacts.find {\n            it.moduleVersion.id.group == 'cat.aquati.monochromatic' && it.moduleVersion.id.name == 'detekt-rules'\n        }\n        if (artifact == null || !artifact.file.isFile()) {\n            throw new GradleException('Published detekt-rules artifact did not resolve')\n        }\n        println('resolved-publication=' + artifact.file.name)\n    }\n}\n`)\nexecFileSync(\n  join(packageRoot, 'gradlew'),\n  ['--project-dir', consumerRoot, 'resolvePublication', '--no-daemon', '--console=plain'],\n  {\n    cwd: packageRoot,\n    env: {\n      ...process.env,\n      GRADLE_USER_HOME: join(consumerRoot, 'gradle-user-home'),\n      PUBLICATION_REPOSITORY: pathToFileURL(repositoryRoot).href,\n    },\n    stdio: 'inherit',\n  },\n)\n// mise appends forwarded arguments after this comment"
    }
  },
  "verify:central": {
    "description": "Resolve the current version from Maven Central and trigger it through detekt",
    "run": {
      "shell": "node --input-type=module-typescript -e",
      "run": "{\n  const forwardedSource = process.execArgv.at(-1) ?? ''\n  const forwardedMarker = '// mise appends forwarded arguments after this comment'\n  const forwardedMarkerStart = forwardedSource.indexOf('\\n' + forwardedMarker)\n  if (forwardedMarkerStart !== -1) {\n    const forwardedTail = forwardedSource.slice(forwardedMarkerStart + 1 + forwardedMarker.length)\n    if (forwardedTail !== '') {\n      const taskName = process.env.MISE_TASK_NAME ?? 'this task'\n      if (!forwardedTail.startsWith(' ')) {\n        throw new Error('cannot read the arguments mise pasted into this script: ' + taskName + ' takes no arguments, but its body continues past the forwarded-arguments marker comment. End the task body with the marker comment.')\n      }\n      const givenWords = forwardedTail.slice(1)\n      const hasLineBreak = /[\\n\\r\\u2028\\u2029]/u.test(givenWords)\n      throw new Error(taskName + ' takes no arguments, but was given ' + JSON.stringify(givenWords) + ' after --' + (hasLineBreak ? ', and a word contains a line break that ended the marker comment so the rest was read as script source' : '') + '; none of its body ran. Remove the arguments.')\n    }\n  }\n}\n\nconst { execFileSync } = await import('node:child_process')\nconst { mkdirSync, readFileSync, rmSync, writeFileSync } = await import('node:fs')\nconst { join } = await import('node:path')\nconst packageRoot = process.env.MISE_CONFIG_ROOT ?? process.cwd()\nconst properties = readFileSync(join(packageRoot, 'gradle.properties'), 'utf8')\nconst versionLine = properties.split('\\n').find((line) => line.startsWith('version='))\nif (versionLine === undefined) { throw new Error('gradle.properties has no version entry') }\nconst version = versionLine.slice('version='.length).trim()\n// The CLI version is owned by gradle.properties beside the version the rules build against,\n// so verifying the published rules cannot run a detekt the rule set was never tested on.\nconst detektVersionLine = properties.split('\\n').find((line) => line.startsWith('detektVersion='))\nif (detektVersionLine === undefined) { throw new Error('gradle.properties has no detektVersion entry') }\nconst detektVersion = detektVersionLine.slice('detektVersion='.length).trim()\nconst consumerRoot = join(packageRoot, 'build', 'central-consumer')\nrmSync(consumerRoot, { force: true, recursive: true })\nmkdirSync(consumerRoot, { recursive: true })\nwriteFileSync(join(consumerRoot, 'settings.gradle'), \"rootProject.name = 'central-consumer'\\n\")\nwriteFileSync(join(consumerRoot, 'Fixture.kt'), 'fun undocumented(): Int = 1\\n')\nwriteFileSync(join(consumerRoot, 'build.gradle'), `\nplugins { id 'java' }\nrepositories { mavenCentral() }\nconfigurations {\n    detektCli\n    detektRules {\n        transitive = false\n    }\n}\ndependencies {\n    detektCli 'dev.detekt:detekt-cli:${detektVersion}'\n    detektRules 'cat.aquati.monochromatic:detekt-rules:${version}'\n}\ndef detektOutput = new ByteArrayOutputStream()\ntasks.register('verifyPublishedRules', JavaExec) {\n    classpath = configurations.detektCli\n    mainClass = 'dev.detekt.cli.Main'\n    args '--input', file('Fixture.kt').absolutePath,\n        '--config', file('${join(packageRoot, 'detekt.yml')}').absolutePath,\n        '--build-upon-default-config',\n        '--plugins', configurations.detektRules.singleFile.absolutePath\n    ignoreExitValue = true\n    standardOutput = detektOutput\n    errorOutput = detektOutput\n    doLast {\n        def output = detektOutput.toString('UTF-8')\n        print output\n        if (executionResult.get().exitValue == 0) {\n            throw new GradleException('Published rule did not reject the undocumented fixture')\n        }\n        if (!output.contains(\"Missing KDoc on function 'undocumented'.\") || !output.contains('[RequireKDoc]')) {\n            throw new GradleException('Published rule did not emit the expected RequireKDoc finding')\n        }\n    }\n}\n`)\nexecFileSync(\n  join(packageRoot, 'gradlew'),\n  ['--project-dir', consumerRoot, 'verifyPublishedRules', '--no-daemon', '--console=plain'],\n  {\n    cwd: packageRoot,\n    env: { ...process.env, GRADLE_USER_HOME: join(consumerRoot, 'gradle-user-home') },\n    stdio: 'inherit',\n  },\n)\n// mise appends forwarded arguments after this comment"
    }
  },
  "lint": {
    "description": "Compile Kotlin main and test sources and enforce KDoc on them",
    "depends": [
      "lint:detekt"
    ],
    "run": "./gradlew compileKotlin compileTestKotlin --no-daemon --console=plain"
  },
  "test": {
    "description": "Run the Kotlin linter test suite",
    "run": "./gradlew test --no-daemon --console=plain"
  },
  "lint:detekt": {
    "description": "Run detekt over the Kotlin sources",
    "run": "./gradlew detektCheck -PdetektInput=./src/main/kotlin --no-daemon --console=plain"
  }
} satisfies PackageTaskFile;
