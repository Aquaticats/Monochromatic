# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**", "!build/**", "!**/build/**"])

# task //package/linter/kotlin:build
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="build",
    runnable="//:sh",
    args=["-c", "./gradlew jar --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/linter/kotlin:publish:bundle
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="publish.bundle",
    runnable="//:sh",
    args=["-c", "./gradlew centralBundle --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "ORG_GRADLE_PROJECT_signingKey", "ORG_GRADLE_PROJECT_signingPassword", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/linter/kotlin:verify:publication
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_verify.publication_step_0",
    runnable="//:sh",
    args=["-c", "./gradlew centralBundle --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "ORG_GRADLE_PROJECT_signingKey", "ORG_GRADLE_PROJECT_signingPassword", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_verify.publication_step_1",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\nconst { mkdirSync, readFileSync, rmSync, writeFileSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { pathToFileURL } = await import('node:url')\nconst packageRoot = resolve(process.cwd() ?? process.cwd())\nconst properties = readFileSync(join(packageRoot, 'gradle.properties'), 'utf8')\nconst versionLine = properties.split('\\n').find((line) => line.startsWith('version='))\nif (versionLine === undefined) { throw new Error('gradle.properties has no version entry') }\nconst version = versionLine.slice('version='.length).trim()\nconst consumerRoot = join(packageRoot, 'build', 'publication-consumer')\nconst repositoryRoot = join(packageRoot, 'build', 'central-staging')\nrmSync(consumerRoot, { force: true, recursive: true })\nmkdirSync(consumerRoot, { recursive: true })\nwriteFileSync(join(consumerRoot, 'settings.gradle'), \"rootProject.name = 'publication-consumer'\\n\")\nwriteFileSync(join(consumerRoot, 'build.gradle'), `\nplugins { id 'java' }\nrepositories {\n    exclusiveContent {\n        forRepository {\n            maven { url = uri(System.getenv('PUBLICATION_REPOSITORY')) }\n        }\n        filter {\n            includeGroup 'cat.aquati.monochromatic'\n        }\n    }\n    mavenCentral()\n}\ndependencies {\n    runtimeOnly 'cat.aquati.monochromatic:detekt-rules:${version}'\n}\ntasks.register('resolvePublication') {\n    doLast {\n        def artifact = configurations.runtimeClasspath.resolvedConfiguration.resolvedArtifacts.find {\n            it.moduleVersion.id.group == 'cat.aquati.monochromatic' && it.moduleVersion.id.name == 'detekt-rules'\n        }\n        if (artifact == null || !artifact.file.isFile()) {\n            throw new GradleException('Published detekt-rules artifact did not resolve')\n        }\n        println('resolved-publication=' + artifact.file.name)\n    }\n}\n`)\nexecFileSync(\n  join(packageRoot, 'gradlew'),\n  ['--project-dir', consumerRoot, 'resolvePublication', '--no-daemon', '--console=plain'],\n  {\n    cwd: packageRoot,\n    env: {\n      ...process.env,\n      GRADLE_USER_HOME: join(consumerRoot, 'gradle-user-home'),\n      PUBLICATION_REPOSITORY: pathToFileURL(repositoryRoot).href,\n    },\n    stdio: 'inherit',\n  },\n)"],
    execution_dependencies=[":sources", "//:gitignore", ":_verify.publication_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="verify.publication",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_verify.publication_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "FORBIDDEN_STRINGS_RULES", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/linter/kotlin:verify:publication:consumer
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="verify.publication.consumer",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\nconst { mkdirSync, readFileSync, rmSync, writeFileSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { pathToFileURL } = await import('node:url')\nconst packageRoot = resolve(process.cwd() ?? process.cwd())\nconst properties = readFileSync(join(packageRoot, 'gradle.properties'), 'utf8')\nconst versionLine = properties.split('\\n').find((line) => line.startsWith('version='))\nif (versionLine === undefined) { throw new Error('gradle.properties has no version entry') }\nconst version = versionLine.slice('version='.length).trim()\nconst consumerRoot = join(packageRoot, 'build', 'publication-consumer')\nconst repositoryRoot = join(packageRoot, 'build', 'central-staging')\nrmSync(consumerRoot, { force: true, recursive: true })\nmkdirSync(consumerRoot, { recursive: true })\nwriteFileSync(join(consumerRoot, 'settings.gradle'), \"rootProject.name = 'publication-consumer'\\n\")\nwriteFileSync(join(consumerRoot, 'build.gradle'), `\nplugins { id 'java' }\nrepositories {\n    exclusiveContent {\n        forRepository {\n            maven { url = uri(System.getenv('PUBLICATION_REPOSITORY')) }\n        }\n        filter {\n            includeGroup 'cat.aquati.monochromatic'\n        }\n    }\n    mavenCentral()\n}\ndependencies {\n    runtimeOnly 'cat.aquati.monochromatic:detekt-rules:${version}'\n}\ntasks.register('resolvePublication') {\n    doLast {\n        def artifact = configurations.runtimeClasspath.resolvedConfiguration.resolvedArtifacts.find {\n            it.moduleVersion.id.group == 'cat.aquati.monochromatic' && it.moduleVersion.id.name == 'detekt-rules'\n        }\n        if (artifact == null || !artifact.file.isFile()) {\n            throw new GradleException('Published detekt-rules artifact did not resolve')\n        }\n        println('resolved-publication=' + artifact.file.name)\n    }\n}\n`)\nexecFileSync(\n  join(packageRoot, 'gradlew'),\n  ['--project-dir', consumerRoot, 'resolvePublication', '--no-daemon', '--console=plain'],\n  {\n    cwd: packageRoot,\n    env: {\n      ...process.env,\n      GRADLE_USER_HOME: join(consumerRoot, 'gradle-user-home'),\n      PUBLICATION_REPOSITORY: pathToFileURL(repositoryRoot).href,\n    },\n    stdio: 'inherit',\n  },\n)"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/linter/kotlin:verify:central
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="verify.central",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\nconst { mkdirSync, readFileSync, rmSync, writeFileSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst packageRoot = resolve(process.cwd() ?? process.cwd())\nconst properties = readFileSync(join(packageRoot, 'gradle.properties'), 'utf8')\nconst versionLine = properties.split('\\n').find((line) => line.startsWith('version='))\nif (versionLine === undefined) { throw new Error('gradle.properties has no version entry') }\nconst version = versionLine.slice('version='.length).trim()\n// The CLI version is owned by gradle.properties beside the version the rules build against,\n// so verifying the published rules cannot run a detekt the rule set was never tested on.\nconst detektVersionLine = properties.split('\\n').find((line) => line.startsWith('detektVersion='))\nif (detektVersionLine === undefined) { throw new Error('gradle.properties has no detektVersion entry') }\nconst detektVersion = detektVersionLine.slice('detektVersion='.length).trim()\nconst consumerRoot = join(packageRoot, 'build', 'central-consumer')\nrmSync(consumerRoot, { force: true, recursive: true })\nmkdirSync(consumerRoot, { recursive: true })\nwriteFileSync(join(consumerRoot, 'settings.gradle'), \"rootProject.name = 'central-consumer'\\n\")\nwriteFileSync(join(consumerRoot, 'Fixture.kt'), 'fun undocumented(): Int = 1\\n')\nwriteFileSync(join(consumerRoot, 'build.gradle'), `\nplugins { id 'java' }\nrepositories { mavenCentral() }\nconfigurations {\n    detektCli\n    detektRules {\n        transitive = false\n    }\n}\ndependencies {\n    detektCli 'dev.detekt:detekt-cli:${detektVersion}'\n    detektRules 'cat.aquati.monochromatic:detekt-rules:${version}'\n}\ndef detektOutput = new ByteArrayOutputStream()\ntasks.register('verifyPublishedRules', JavaExec) {\n    classpath = configurations.detektCli\n    mainClass = 'dev.detekt.cli.Main'\n    args '--input', file('Fixture.kt').absolutePath,\n        '--config', file('${join(packageRoot, 'detekt.yml')}').absolutePath,\n        '--build-upon-default-config',\n        '--plugins', configurations.detektRules.singleFile.absolutePath\n    ignoreExitValue = true\n    standardOutput = detektOutput\n    errorOutput = detektOutput\n    doLast {\n        def output = detektOutput.toString('UTF-8')\n        print output\n        if (executionResult.get().exitValue == 0) {\n            throw new GradleException('Published rule did not reject the undocumented fixture')\n        }\n        if (!output.contains(\"Missing KDoc on function 'undocumented'.\") || !output.contains('[RequireKDoc]')) {\n            throw new GradleException('Published rule did not emit the expected RequireKDoc finding')\n        }\n    }\n}\n`)\nexecFileSync(\n  join(packageRoot, 'gradlew'),\n  ['--project-dir', consumerRoot, 'verifyPublishedRules', '--no-daemon', '--console=plain'],\n  {\n    cwd: packageRoot,\n    env: { ...process.env, GRADLE_USER_HOME: join(consumerRoot, 'gradle-user-home') },\n    stdio: 'inherit',\n  },\n)"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/linter/kotlin:lint
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint",
    runnable="//:sh",
    args=["-c", "./gradlew compileKotlin compileTestKotlin --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore", ":lint.detekt"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/linter/kotlin:test
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test",
    runnable="//:sh",
    args=["-c", "./gradlew test --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/linter/kotlin:lint:detekt
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.detekt",
    runnable="//:sh",
    args=["-c", "./gradlew detektCheck -PdetektInput=./src/main/kotlin --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["HANDOVER.maven-central-credentials.md", "README.md", "build.gradle.kts", "detekt.yml", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "pants-compare.json", "pants-tasks.json", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)
