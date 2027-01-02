# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/ide/app:image
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="image",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\nconst { execFileSync } = await import('node:child_process')\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image: 'localhost/monochromatic/ide', containerfile: 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release: false }), boundingFlags: containerLimits.imageBuildArguments, force: true })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:image:release
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="image.release",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\nconst { execFileSync } = await import('node:child_process')\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image: 'localhost/monochromatic/ide-release', containerfile: 'Containerfile.release', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release: true }), boundingFlags: containerLimits.imageBuildArguments, force: true })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "GITHUB_TOKEN",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/ide/app:fetch
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="fetch",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { execFileSync } = await import('node:child_process')\n// A CI job that runs this package's tasks on the machine itself skips the container image (bin/ci-job-runs-without-a-container.ts).\nconst { ciJobRunsWithoutAContainer } = await import((await import('node:path')).resolve('bin/ci-job-runs-without-a-container.ts'))\nconst host = ciJobRunsWithoutAContainer({ environment: process.env })\nif (host) {\n  execFileSync('cargo', ['fetch'], { stdio: 'inherit' })\n} else {\n  // Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\n  const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\n  const containerLimits = containerBounds()\n  console.error(containerLimits.summary)\n  // IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\n  const release = process.env.IDE_RELEASE === '1'\n  const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n  // containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\n  const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n  // The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n  // It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n  // empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\n  const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n  // The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n  // /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n  // leave an empty file in the package directory on the host.\n  const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n  // The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n  // bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\n  const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\n  const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\n  await runCargo({ args: ['fetch'], ...{ network: true } })\n}\n",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "GITHUB_JOB",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:runtime
# Workspace: Cargo reads and writes its target folder and records it in the checkout
# After :fetch: both build the container image when it is missing or old, and side by side they built it twice at once.
adhoc_tool(
    name="runtime",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { execFileSync } = await import('node:child_process')\n// A CI job that runs this package's tasks on the machine itself shares the build cache with the other tasks there and skips the container image.\nconst { ciJobRunsWithoutAContainer } = await import((await import('node:path')).resolve('bin/ci-job-runs-without-a-container.ts'))\nconst host = ciJobRunsWithoutAContainer({ environment: process.env })\nlet runBounded = undefined\nlet runCargo = undefined\nif (!host) {\n  // Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\n  const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\n  const containerLimits = containerBounds()\n  console.error(containerLimits.summary)\n  // IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\n  const release = process.env.IDE_RELEASE === '1'\n  const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n  // containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\n  const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n  // The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n  // It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n  // empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\n  const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n  // The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n  // /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n  // leave an empty file in the package directory on the host.\n  const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n  // The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n  // bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\n  const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\n  ;({ runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig }))\n}\n\nconst { existsSync, mkdirSync, readFileSync, readdirSync } = await import('node:fs')\nconst { dirname, join, resolve } = await import('node:path')\n// Callers that depend on this task can start together (build and test, or two sessions in one tree). The helper module\n// holds the lock that serializes them and the publishing functions that stage each file under a name of its own, skip\n// a file that is already current, and rename into place (bin/runtime-publish.ts, tested in runtime-publish.test.ts).\nconst { publishBytes, publishFile, publishTree, removeStaging, withExclusiveLock } = await import(resolve('bin/runtime-publish.ts'))\nconst revision = 'ba40e547426b0f9896c8bdc699a4ab11f2b37dbc'\n// REUSE-layout sources keep license texts in LICENSES/ and the copyright line only in source headers.\n// Accept them only when every header names one license whose text is present; otherwise the notice is missing.\nconst reuseHeaders = (sourceRoot, name) => {\n  const texts = existsSync(join(sourceRoot, 'LICENSES')) ? readdirSync(join(sourceRoot, 'LICENSES')) : []\n  const lines = ['grammar.js', 'src/scanner.c', 'src/scanner.cc', 'src/parser.c'].filter(file => existsSync(join(sourceRoot, file)))\n    .flatMap(file => readFileSync(join(sourceRoot, file), 'utf8').split(String.fromCharCode(10), 8).filter(line => /Copyright|SPDX-License-Identifier/.test(line)).map(line => file + ': ' + line))\n  const declared = lines.filter(line => line.includes('SPDX-License-Identifier'))\n  const covered = declared.every(line => texts.includes((line.match(/SPDX-License-Identifier: *([A-Za-z0-9.+-]+) *$/)?.[1] ?? '') + '.txt'))\n  if (!lines.some(line => line.includes('Copyright')) || !declared.length || !covered) throw new Error('Missing grammar license notices for ' + name)\n  return lines.join(String.fromCharCode(10)) + String.fromCharCode(10)\n}\nconst metadata = JSON.parse(host\n  ? execFileSync('cargo', ['metadata', '--format-version', '1'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], maxBuffer: 16 * 1024 * 1024 })\n  : await runCargo({ args: ['metadata', '--format-version', '1'], ...{ network: true, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], maxBuffer: 16 * 1024 * 1024 } }))\nconst loader = metadata.packages.find(item => item.name === 'helix-loader')\nif (!loader?.source?.endsWith('#' + revision)) throw new Error('Cargo did not resolve the pinned helix-loader revision')\nconst source = join(dirname(dirname(loader.manifest_path)), 'runtime')\nmkdirSync('target', { recursive: true })\n// Everything below writes shared state: the ide-runtime binary, the private fetch and build directory\n// target/runtime-config (git checkouts and compiled grammars), and target/<profile>/runtime. One caller at a time does\n// it; the next one finds the grammars built and publishes nothing that is already current. The kernel releases the lock\n// when its holder ends in any way, so a killed run leaves none behind.\nawait withExclusiveLock({ lockFile: 'target/runtime.lock', work: async () => {\n  if (host) {\n    // The release profile is the one the test and window tasks share, so building the helper warms their cache. That job's cargo settings name another folder for what a build leaves half done, so this names theirs.\n    execFileSync('cargo', ['build', '--release', '--no-default-features', '--bin', 'ide-runtime'], { stdio: 'inherit', env: { ...process.env, CARGO_BUILD_BUILD_DIR: resolve('target') } })\n    const privateEnvironment = { ...process.env, XDG_CONFIG_HOME: resolve('target/runtime-config'), XDG_CACHE_HOME: resolve('target/runtime-cache'), XDG_DATA_HOME: resolve('target/runtime-data') }\n    delete privateEnvironment.CARGO_MANIFEST_DIR\n    const ideRuntime = resolve('target/release/ide-runtime')\n    execFileSync(ideRuntime, ['fetch', source], { stdio: 'inherit', env: privateEnvironment })\n    execFileSync(ideRuntime, ['build', source], { stdio: 'inherit', env: privateEnvironment })\n  } else {\n    await runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-runtime'] })\n    const privateEnvironment = ['env', '--unset=CARGO_MANIFEST_DIR', 'XDG_CONFIG_HOME=/work/target/runtime-config', 'XDG_CACHE_HOME=/work/target/runtime-cache', 'XDG_DATA_HOME=/work/target/runtime-data']\n    await runBounded({ args: [...privateEnvironment, '/work/target/debug/ide-runtime', 'fetch', source], ...{ network: true } })\n    await runBounded({ args: [...privateEnvironment, '/work/target/debug/ide-runtime', 'build', source] })\n  }\n  const built = 'target/runtime-config/helix/runtime'\n  const grammars = readdirSync(join(built, 'grammars'), { withFileTypes: true }).filter(entry => entry.isFile() && entry.name.endsWith('.so'))\n  const selected = JSON.parse(readFileSync(join(built, 'selected-grammars.json'), 'utf8'))\n  if (grammars.length !== selected.length || !selected.every(name => grammars.some(entry => entry.name === name + '.so'))) {\n    throw new Error('Built grammar files do not match the selected runtime inventory')\n  }\n  for (const profile of ['debug', 'release']) {\n    const destination = join('target', profile, 'runtime')\n    mkdirSync(join(destination, 'grammars'), { recursive: true })\n    // The build script reads manifest.json and then every file it lists, and embeds every file below queries and\n    // licenses. A reader must see the previous or the new version of each file and never a half-written one, so each\n    // file goes through a staging name of its own, and the manifest, which makes the directory valid, is written last.\n    await removeStaging({ root: destination })\n    await publishTree({ source: join(built, 'queries'), destination: join(destination, 'queries') })\n    await publishFile({ source: join(built, 'Helix-LICENSE'), output: join(destination, 'Helix-LICENSE') })\n    for (const grammar of grammars) {\n      await publishFile({ source: join(built, 'grammars', grammar.name), output: join(destination, 'grammars', grammar.name) })\n      const name = grammar.name.slice(0, -3)\n      const sourceRoot = join(built, 'grammars', 'sources', name)\n      const notices = readdirSync(sourceRoot).filter(file => /^(?:licen[cs]e|copying|notice|authors)(?:[._-]|$)/i.test(file))\n      const headers = notices.length ? '' : reuseHeaders(sourceRoot, name)\n      const licenseDirectory = join(destination, 'licenses', name)\n      mkdirSync(licenseDirectory, { recursive: true })\n      if (headers) {\n        await publishBytes({ output: join(licenseDirectory, 'REUSE-headers.txt'), bytes: Buffer.from(headers) })\n        notices.push('LICENSES')\n      }\n      for (const notice of notices) await publishTree({ source: join(sourceRoot, notice), destination: join(licenseDirectory, notice) })\n    }\n    const manifest = JSON.stringify({ helixRevision: revision, grammars: grammars.map(entry => entry.name) }, null, 2)\n    await publishBytes({ output: join(destination, 'manifest.json'), bytes: Buffer.from(manifest) })\n  }\n} })\n",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":fetch"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "GITHUB_JOB",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:notices
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="notices",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { execFileSync } = await import('node:child_process')\n// A CI job that runs this package's tasks on the machine itself runs cargo-about there and skips the container image.\nconst { ciJobRunsWithoutAContainer } = await import((await import('node:path')).resolve('bin/ci-job-runs-without-a-container.ts'))\nconst host = ciJobRunsWithoutAContainer({ environment: process.env })\nlet runBounded = undefined\nif (!host) {\n  // Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\n  const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\n  const containerLimits = containerBounds()\n  console.error(containerLimits.summary)\n  // IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\n  const release = process.env.IDE_RELEASE === '1'\n  const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n  // containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\n  const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n  // The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n  // It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n  // empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\n  const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n  // The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n  // /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n  // leave an empty file in the package directory on the host.\n  const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n  // The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n  // bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\n  const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\n  ;({ runBounded } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig }))\n}\n\nconst { createHash } = await import('node:crypto')\nconst { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } = await import('node:fs')\nconst output = 'target/crate-licenses.json'\nconst stamp = 'target/crate-licenses.inputs'\n// cargo-about is installed in the build image (Containerfile) and on a CI runner by its tools step; an image built before 2026-10-06 lacks it.\nlet version = ''\ntry {\n  version = (host\n    ? execFileSync('cargo-about', ['--version'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] })\n    : await runBounded({ args: ['cargo-about', '--version'], ...{ encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] } })).trim()\n} catch (error) {\n  version = 'none (' + String(error.message).split(String.fromCharCode(10))[0] + ')'\n}\n// The image installs the cargo-about version the repository lock records (Containerfile, build argument\n// CARGO_ABOUT_VERSION; `chromapm.lock.json`), so a lock update leaves an older image stale and this check names the\n// rebuild.\nconst lockedVersion = execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim().replace('CARGO_ABOUT_VERSION=', 'cargo-about ')\nif (version !== lockedVersion) {\n  throw new Error('The build image has ' + version + ', but the repository lock records ' + lockedVersion + '. Rebuild the image with pants --no-pantsd export-codegen //package/ide/app:image, which installs it, then run this task again.')\n}\n// The list depends only on these inputs, and one run takes about a minute, so an unchanged list is kept.\nconst inputs = createHash('sha256')\nfor (const file of ['Cargo.lock', 'Cargo.toml', 'about.toml', 'about.json.hbs']) inputs.update(file + String.fromCharCode(0)).update(readFileSync(file)).update(String.fromCharCode(0))\ninputs.update(version)\nconst digest = inputs.digest('hex')\nif (existsSync(output) && existsSync(stamp) && readFileSync(stamp, 'utf8').trim() === digest) {\n  console.log(output + ' is current for these inputs')\n} else {\n  mkdirSync('target', { recursive: true })\n  rmSync(output + '.new', { force: true })\n  // --frozen: the locked graph, crate sources from the ide-cargo volume (the fetch task fills it), and no network.\n  // --fail: a crate whose license cannot be determined or is not accepted by about.toml stops the task.\n  if (host) {\n    execFileSync('cargo-about', ['--color', 'never', 'generate', '--frozen', '--fail', '--config', 'about.toml', '--output-file', output + '.new', 'about.json.hbs'], { stdio: 'inherit' })\n  } else {\n    await runBounded({ args: ['cargo-about', '--color', 'never', 'generate', '--frozen', '--fail', '--config', 'about.toml', '--output-file', output + '.new', 'about.json.hbs'] })\n  }\n  const list = JSON.parse(readFileSync(output + '.new', 'utf8'))\n  if (!Array.isArray(list.licenses) || list.licenses.length === 0) throw new Error('cargo-about wrote no license text to ' + output + '.new')\n  renameSync(output + '.new', output)\n  writeFileSync(stamp, digest + String.fromCharCode(10))\n  console.log('Wrote ' + output + ': ' + list.licenses.length + ' license texts for ' + new Set(list.licenses.flatMap(item => item.crates.map(used => used.name + ' ' + used.version))).size + ' crates')\n}\n",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":fetch"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "GITHUB_JOB",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:linked-crates
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="linked-crates",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nconst { writeFileSync } = await import('node:fs')\n// cargo tree --edges normal,no-proc-macro follows what is compiled into the binary for its one target: the target the\n// build container compiles for natively (the container runs the host's architecture, so an arm64 runner builds\n// aarch64-unknown-linux-gnu and every other host builds x86_64-unknown-linux-gnu).\nconst hostTarget = process.arch === 'arm64' ? 'aarch64-unknown-linux-gnu' : 'x86_64-unknown-linux-gnu'\nconsole.error('Linked crates for ' + hostTarget)\nconst tree = await runCargo({ args: ['tree', '--frozen', '--edges', 'normal,no-proc-macro', '--target', hostTarget, '--prefix', 'none', '--format', '{p}'], ...{ encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], maxBuffer: 16 * 1024 * 1024 } })\nconst crates = [...new Set(tree.split(String.fromCharCode(10)).filter(Boolean).map(line => line.replace(/ [(][*][)]$/, '').replace(/ [(].*[)]$/, '').replace(' v', ' ')))].sort()\nwriteFileSync('target/linked-crates.txt', crates.join(String.fromCharCode(10)) + String.fromCharCode(10))\nconsole.log('Wrote target/linked-crates.txt: ' + crates.length + ' crates, the package itself included')",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:no-software-renderer
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.no-software-renderer",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\n// The inverted tree of the CPU renderer over every edge kind that reaches a compiled binary, for one release target.\n// A package that is not in the build graph at all makes cargo print \"nothing to print\" to stderr and nothing to stdout.\n// The checks run offline (--frozen); `online` is the index pass below, which uses --locked and the network instead.\n// Both Linux release targets are checked on every host: `cargo tree --target` reads the lock file and the manifests of\n// the crates, so the aarch64 graph can be checked on an x86_64 host and the other way round (platform-specific\n// dependencies differ per target, so a renderer that only one target pulls in is still seen).\nconst releaseTargets = ['x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu']\nconst invertedTree = async (features, { online = false, target = releaseTargets[0] } = {}) => await runCargo({ args: ['tree', online ? '--locked' : '--frozen', '--edges', 'normal,dev,no-proc-macro', '--target', target, '--invert', 'i-slint-renderer-software', ...features], ...{ network: online, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] } })\n// A cargo volume that is new (a CI runner, a fresh clone) holds registry index entries only for what the `fetch` task\n// resolved. The slint/mcp positive control below resolves crates that no build of this package uses (async-net, for\n// one), and --frozen cannot download their index entries: on a fresh volume it stopped with \"no matching package named\n// `async-net` found\" (release workflow run 39832705367). One pass per request with the network on and --locked, which\n// reads the same lock file and writes nothing, fills those entries; the checks below still run offline. Without a\n// network the pass reports why it was skipped, and the checks use whatever the volume already holds.\nfor (const features of [['--all-features'], ['--features', 'slint/renderer-software'], ['--features', 'slint/mcp']]) {\n  try { await invertedTree(features, { online: true }) } catch (error) { console.error('Index pass for ' + features.join(' ') + ' skipped: ' + String(error.message).split(String.fromCharCode(10))[0]) }\n}\nfor (const target of releaseTargets) {\n  // --all-features turns on every feature the package defines, so a feature added later that reaches the renderer is seen.\n  const tree = await invertedTree(['--all-features'], { target })\n  if (tree.trim() !== '') { throw new Error('Slint software renderer is linked for ' + target + ':' + String.fromCharCode(10) + tree) }\n  // Positive controls: each request below must reach the renderer for this target, or the empty tree above proves\n  // nothing. The second is Slint's MCP server, whose screenshots use the software renderer and which this package no\n  // longer builds.\n  for (const feature of ['slint/renderer-software', 'slint/mcp']) {\n    if ((await invertedTree(['--features', feature], { target })).trim() === '') { throw new Error('The positive control --features ' + feature + ' did not reach the software renderer for ' + target + ', so this check cannot see it') }\n  }\n}\nconsole.log('Slint software renderer is not linked into any build of this package for ' + releaseTargets.join(' and ') + '; --features slint/renderer-software and slint/mcp do reach it for each')",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:build:debug
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build.debug",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['build'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\n// Only the application binary: the runtime, inspection, and scripted-server helpers are build and test tools.\n// SLINT_EMIT_DEBUG_INFO keeps element ids, which the native tests need to find elements by name; sibling release builds do not set it.\n// The earlier fixed 2 GiB and 2 CPU bound was enough: measured on 2026-10-05, a build from an empty release directory\n// peaked at 1,116 MiB of anonymous memory with no out-of-memory kill and took 15 to 19 minutes on a loaded host.\nawait runBounded({ args: ['env', '--unset=SLINT_EMIT_DEBUG_INFO', 'cargo', 'build', '--release', '--bin', 'monochromatic-ide'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:bundle
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="bundle",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { chmodSync, copyFileSync, existsSync, mkdirSync, renameSync, rmSync, statSync } = await import('node:fs')\nconst binary = 'target/release/monochromatic-ide'\nif (!existsSync(binary)) throw new Error('Missing ' + binary + '; run the build task')\n// The build script embedded target/release/runtime and the license texts into the binary; nothing goes beside it.\n// It is copied unstripped, so its symbol names stay in backtraces and profiles.\nmkdirSync('dist', { recursive: true })\nconst destination = 'dist/monochromatic-ide'\nconst staging = destination + '.new'\nrmSync(staging, { recursive: true, force: true })\ncopyFileSync(binary, staging)\nchmodSync(staging, 0o755)\n// Until 2026-10-06 the bundle was a directory of this name; the file replaces it.\nrmSync(destination, { recursive: true, force: true })\nrenameSync(staging, destination)\nconsole.log('Copied ' + destination + ' (' + statSync(destination).size + ' bytes)')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:install
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="install",
    runnable="//:node",
    args=["bin/install.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":bundle"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "GITHUB_TOKEN",
        "USER",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/ide/app:inspect:bundle
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.bundle",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsZSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlLCJkZWZhdWx0IjoiZGlzdC9tb25vY2hyb21hdGljLWlkZSJ9LHsibmFtZSI6InJ1bnRpbWUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZSwiZGVmYXVsdCI6InRhcmdldC9yZWxlYXNlL3J1bnRpbWUifSx7Im5hbWUiOiJvbmx5IiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XSwiZW52aXJvbm1lbnQiOnsidXNhZ2VfZmlsZSI6ImRpc3QvbW9ub2Nocm9tYXRpYy1pZGUiLCJ1c2FnZV9ydW50aW1lIjoidGFyZ2V0L3JlbGVhc2UvcnVudGltZSJ9fQ== WyJub2RlIiwgImJpbi9pbnNwZWN0LWJ1bmRsZS50cyJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":bundle", ":runtime", ":notices", ":linked-crates"],
    workdir=".",
)

# task //package/ide/app:inspect:bundle-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.bundle-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsZSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlLCJkZWZhdWx0IjoiZGlzdC9tb25vY2hyb21hdGljLWlkZSJ9LHsibmFtZSI6InJ1bnRpbWUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZSwiZGVmYXVsdCI6InRhcmdldC9yZWxlYXNlL3J1bnRpbWUifSx7Im5hbWUiOiJvbmx5IiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XSwiZW52aXJvbm1lbnQiOnsidXNhZ2VfZmlsZSI6ImRpc3QvbW9ub2Nocm9tYXRpYy1pZGUiLCJ1c2FnZV9ydW50aW1lIjoidGFyZ2V0L3JlbGVhc2UvcnVudGltZSJ9fQ== WyJub2RlIiwgImJpbi9pbnNwZWN0LWJ1bmRsZS1ndWFyZHMudHMiXQ== \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":bundle", ":runtime", ":notices", ":linked-crates"],
    workdir=".",
)

# task //package/ide/app:run:bundle
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="run.bundle",
    runnable="//:sh",
    args=["-c", "./dist/monochromatic-ide"],
    execution_dependencies=[":sources", "//:gitignore", ":bundle"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="test",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsdGVyIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJjb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gQSBDSSBqb2IgdGhhdCBydW5zIHRoaXMgcGFja2FnZSdzIHRhc2tzIG9uIHRoZSBtYWNoaW5lIGl0c2VsZiB1c2VzIHRoZSBtYWNoaW5lJ3MgcmVsZWFzZSBidWlsZCB0aGUgd2luZG93IHRlc3Qgc3RhcnRzLCB3aXRoIHRoZSBzYW1lIGZlYXR1cmVzIGFuZCBpbiB0aGUgc2FtZSBwbGFjZS5cbmNvbnN0IHsgY2lKb2JSdW5zV2l0aG91dEFDb250YWluZXIgfSA9IGF3YWl0IGltcG9ydCgoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZSgnYmluL2NpLWpvYi1ydW5zLXdpdGhvdXQtYS1jb250YWluZXIudHMnKSlcbmNvbnN0IGhvc3QgPSBjaUpvYlJ1bnNXaXRob3V0QUNvbnRhaW5lcih7IGVudmlyb25tZW50OiBwcm9jZXNzLmVudiB9KVxuaWYgKGhvc3QpIHtcbiAgY29uc3QgeyByZWFkZGlyU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmZzJylcbiAgY29uc3QgeyByZXNvbHZlIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpXG4gIC8vIFRoZSBHVUktZ2F0ZWQgY2xpX3Byb2Nlc3MgdGVzdHMgcnVuIGluIHRlc3QuY2xpOyBrZWVwaW5nIHRoYXQgZmlsZSBvdXQgbGVhdmVzIHRoZSBzYW1lIGxpYnJhcnkgYW5kIGludGVncmF0aW9uIHRlc3RzIGFzIHRoZSBkZXYgcnVuLlxuICBjb25zdCB0ZXN0TmFtZXMgPSByZWFkZGlyU3luYygndGVzdHMnLCB7IHdpdGhGaWxlVHlwZXM6IHRydWUgfSlcbiAgICAuZmlsdGVyKGVudHJ5ID0+IGVudHJ5LmlzRmlsZSgpICYmIGVudHJ5Lm5hbWUuZW5kc1dpdGgoJy5ycycpICYmIGVudHJ5Lm5hbWUgIT09ICdjbGlfcHJvY2Vzcy5ycycpXG4gICAgLm1hcChlbnRyeSA9PiBlbnRyeS5uYW1lLnNsaWNlKDAsIC0zKSlcbiAgLy8gQSBmaWx0ZXJlZCBydW4ga2VlcHMgZ29pbmcgYWZ0ZXIgYSBmYWlsdXJlIHNvIHRoYXQgZXZlcnkgc2VsZWN0ZWQgdGVzdCByZXBvcnRzLCBhcyB0aGUgbmF0aXZlIHRhc2sgZG9lcy5cbiAgY29uc3QgZmlsdGVyID0gcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyID8gWyctLW5vLWZhaWwtZmFzdCcsICctLWZpbHRlci1leHByJywgcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyLCAnLS1uby10ZXN0cz1wYXNzJ10gOiBbXVxuICBjb25zdCBlbnYgPSB7XG4gICAgLi4ucHJvY2Vzcy5lbnYsXG4gICAgQ0FSR09fQlVJTERfQlVJTERfRElSOiByZXNvbHZlKCd0YXJnZXQnKSxcbiAgICBIRUxJWF9SVU5USU1FOiByZXNvbHZlKCd0YXJnZXQvZGVidWcvcnVudGltZScpLFxuICB9XG4gIGV4ZWNGaWxlU3luYygnY2FyZ28nLCBbXG4gICAgJ25leHRlc3QnLCAncnVuJywgJy0tcmVsZWFzZScsICctLWZlYXR1cmVzJywgJ2NwdS12dWxrYW4tZm9yLXRlc3RzJywgJy0tbGliJyxcbiAgICAuLi50ZXN0TmFtZXMuZmxhdE1hcChuYW1lID0+IFsnLS10ZXN0JywgbmFtZV0pLFxuICAgIC4uLmZpbHRlcixcbiAgXSwgeyBzdGRpbzogJ2luaGVyaXQnLCBlbnYgfSlcbiAgLy8gVGhlIHByb2dyYW0ncyBvd24gdGVzdHMga2VlcCBkZWJ1Z19hc3NlcnRpb25zLW9ubHkgc3RhdGUgYW5kIFNsaW50IGVsZW1lbnQgbmFtZXMsIHNvIHRoZXkgcnVuIGluIHRoZSB0ZXN0IHByb2ZpbGUgb24gTWVzYSdzIHByb2Nlc3Nvci1kcmF3biBWdWxrYW4gYWRhcHRlcjsgbm9uZSBuZWVkcyBhIGdyYXBoaWNzIGNhcmQuXG4gIC8vIFRoZSByZWxlYXNlIGJ1aWxkIGFib3ZlIGlzIHRoZSBvbmUgdGVzdC53YXlsYW5kIHJldXNlczsgdGhlIHRlc3QgcHJvZmlsZSdzIGRlcGVuZGVuY2llcyBkbyBub3Qgc2hhcmUgaXQuXG4gIGNvbnN0IHByb2dyYW1UZXN0RW52ID0geyAuLi5lbnYsIFNMSU5UX0VNSVRfREVCVUdfSU5GTzogJzEnIH1cbiAgLy8gTGFuZ3VhZ2UgbmF2aWdhdGlvbiB0ZXN0cyBzdGFydCB0aGUgc2NyaXB0ZWQgbGFuZ3VhZ2Ugc2VydmVyIGZyb20gYmVzaWRlIHRoZSB0ZXN0IGJpbmFyeS5cbiAgZXhlY0ZpbGVTeW5jKCdjYXJnbycsIFsnYnVpbGQnLCAnLS1mZWF0dXJlcycsICdjcHUtdnVsa2FuLWZvci10ZXN0cycsICctLWJpbicsICdpZGUtc2NyaXB0ZWQtbHNwJ10sIHsgc3RkaW86ICdpbmhlcml0JywgZW52OiBwcm9ncmFtVGVzdEVudiB9KVxuICBleGVjRmlsZVN5bmMoJ2NhcmdvJywgW1xuICAgICduZXh0ZXN0JywgJ3J1bicsICctLWZlYXR1cmVzJywgJ2NwdS12dWxrYW4tZm9yLXRlc3RzJywgJy0tYmluJywgJ21vbm9jaHJvbWF0aWMtaWRlJyxcbiAgICAuLi5maWx0ZXIsXG4gIF0sIHsgc3RkaW86ICdpbmhlcml0JywgZW52OiBwcm9ncmFtVGVzdEVudiB9KVxufSBlbHNlIHtcbiAgLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG4gIGNvbnN0IHsgY29udGFpbmVyQm91bmRzIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9jb250YWluZXItYm91bmRzLnRzJykpXG4gIGNvbnN0IGNvbnRhaW5lckxpbWl0cyA9IGNvbnRhaW5lckJvdW5kcygpXG4gIGNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4gIC8vIElERV9SRUxFQVNFPTEgc2VsZWN0cyB0aGUgVWJ1bnR1IDI0LjA0IHJlbGVhc2UgaW1hZ2UgdGhhdCBzaGlwcGVkIGJpbmFyaWVzIGFyZSBjb21waWxlZCBpbiAoQ29udGFpbmVyZmlsZS5yZWxlYXNlKS5cbiAgY29uc3QgcmVsZWFzZSA9IHByb2Nlc3MuZW52LklERV9SRUxFQVNFID09PSAnMSdcbiAgY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4gIC8vIGNvbnRhaW5lckltYWdlQnVpbGQgYnVpbGRzIHRoZSBpbWFnZSB3aGVuIGl0IGlzIG1pc3Npbmcgb3Igd2FzIGJ1aWx0IGZyb20gb3RoZXIgYnVpbGQgYXJndW1lbnRzIHRoYW4gdGhlc2UgKHRoZSBkaWdlc3QgcmlkZXMgb24gdGhlIGltYWdlIGFzIGEgbGFiZWwgYW5kIGFsc28gY292ZXJzIHRoZSBsb2NhbCBpbWFnZXMgaW4gYmFzZUltYWdlcyksIHNvIGFuIGltYWdlIG5ldmVyIG91dGxpdmVzIHRoZSBsb2NrIHJvdyBpdCB3YXMgYnVpbHQgZnJvbTsgZm9yY2UgYnVpbGRzIHJlZ2FyZGxlc3MsIGJvdW5kaW5nRmxhZ3MgbGltaXQgdGhlIGJ1aWxkIHdpdGhvdXQgZW50ZXJpbmcgdGhlIGRpZ2VzdC5cbiAgY29uc3QgY29udGFpbmVySW1hZ2VCdWlsZCA9ICh7IGltYWdlLCBjb250YWluZXJmaWxlLCBidWlsZEFyZ3VtZW50cywgZm9yY2UgPSBmYWxzZSwgYmFzZUltYWdlcyA9IFtdLCBib3VuZGluZ0ZsYWdzID0gW10gfSkgPT4gZXhlY0ZpbGVTeW5jKCdub2RlJywgW3Byb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9iaW4vY29udGFpbmVyLWltYWdlLWJ1aWxkLWlmLWlucHV0cy1jaGFuZ2VkLnRzJyksICctLWltYWdlJywgaW1hZ2UsICctLWNvbnRhaW5lcmZpbGUnLCBjb250YWluZXJmaWxlLCAuLi4oZm9yY2UgPyBbJy0tZm9yY2UnXSA6IFtdKSwgLi4uYmFzZUltYWdlcy5mbGF0TWFwKChiYXNlSW1hZ2UpID0+IFsnLS1iYXNlLWltYWdlJywgYmFzZUltYWdlXSksIC4uLmJvdW5kaW5nRmxhZ3MubWFwKChmbGFnKSA9PiAnLS1ib3VuZGluZy1mbGFnPScgKyBmbGFnKSwgJy0tJywgLi4uYnVpbGRBcmd1bWVudHNdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4gIC8vIFRoZSByZXBvc2l0b3J5LXJvb3QgY2xpcHB5LnRvbWwgaG9sZHMgdGhlIGZsZWV0LXdpZGUgZGlzYWxsb3dlZC1tZXRob2RzIGJhbiB0aGF0IFtsaW50cy5jbGlwcHldIG9ubHkgYWN0aXZhdGVzLlxuICAvLyBJdCBpcyBtb3VudGVkIHJlYWQtb25seSBvdXRzaWRlIC93b3JrIGFuZCBuYW1lZCBieSBDTElQUFlfQ09ORl9ESVI6IGEgbW91bnQgb3ZlciAvd29yay9jbGlwcHkudG9tbCB3b3VsZCBsZWF2ZSBhblxuICAvLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbiAgY29uc3Qgcm9vdENsaXBweUNvbmZpZyA9IChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi8uLi9jbGlwcHkudG9tbCcpXG4gIC8vIFRoZSByZXBvc2l0b3J5LXJvb3QgcnVzdGZtdC50b21sIGRlY2lkZXMgdGhlIGxheW91dCBvZiBldmVyeSBjcmF0ZS4gcnVzdGZtdCBzZWFyY2hlcyB1cHdhcmQgZnJvbSBlYWNoIHNvdXJjZSBmaWxlIGluXG4gIC8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4gIC8vIGxlYXZlIGFuIGVtcHR5IGZpbGUgaW4gdGhlIHBhY2thZ2UgZGlyZWN0b3J5IG9uIHRoZSBob3N0LlxuICBjb25zdCByb290UnVzdGZtdENvbmZpZyA9IChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi8uLi9ydXN0Zm10LnRvbWwnKVxuICAvLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbiAgLy8gYmluL3J1bi1ib3VuZGVkLnRzLCBzbyBhIG1vdW50LCBlbnYsIG9yIGxpbWl0IGNoYW5nZSBpcyBtYWRlIG9uY2UgdGhlcmUgKGNoZWNrZWQgYnkgcnVuLWJvdW5kZWQudGVzdC50cykuXG4gIGNvbnN0IHsgY3JlYXRlUnVuQm91bmRlZCB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vcnVuLWJvdW5kZWQudHMnKSlcbiAgY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbiAgLy8gQSBmaWx0ZXJlZCBydW4ga2VlcHMgZ29pbmcgYWZ0ZXIgYSBmYWlsdXJlIHNvIHRoYXQgZXZlcnkgc2VsZWN0ZWQgdGVzdCByZXBvcnRzLCBhcyB0aGUgbmF0aXZlIHRhc2sgZG9lcy5cbiAgY29uc3QgZmlsdGVyID0gcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyID8gWyctLW5vLWZhaWwtZmFzdCcsICctLWZpbHRlci1leHByJywgcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyXSA6IFtdXG4gIGF3YWl0IHJ1bkNhcmdvKHsgYXJnczogWyduZXh0ZXN0JywgJ3J1bicsICctLW5vLWRlZmF1bHQtZmVhdHVyZXMnLCAnLS1saWInLCAnLS10ZXN0cycsIC4uLmZpbHRlcl0gfSlcbn1cbiJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
)

adhoc_tool(
    name="_dependency_test",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\n\n\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\n// A filtered run keeps going after a failure so that every selected test reports, as the native task does.\nconst filter = '' ? ['--no-fail-fast', '--filter-expr', ''] : []\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--tests', ...filter] })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime"],
    log_output=True,
    timeout=900,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    workdir=".",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
)

# task //package/ide/app:test:speed
# Workspace: Cargo reads and writes its target folder and records it in the checkout; the test starts the built
# program in the nested compositor (package/nested-wayland-session/cli)
adhoc_tool(
    name="test.speed",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst { resolve } = await import('node:path')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true; } catch { return false; } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'fontconfig', 'freetype2'], { stdio: 'ignore' }); return true; } catch { return false; } }\n// The window test runs on the host alone: the container image carries no slint-viewer, and a runner with no graphics card draws through Mesa's llvmpipe CPU Vulkan adapter.\nif (!onPath('cargo') || !pkgConfigOk()) { throw new Error('test.speed needs cargo and pkg-config with fontconfig and freetype2 on the host'); }\n// Cargo's build-dir setting moves build script output away from the package target, where the runtime and notices tasks write, so keep this run's build dir there.\nexecFileSync('cargo', ['nextest', 'run', '--release', '--features', 'cpu-vulkan-for-tests', '--test', 'how_fast_the_first_picture_shows', '--run-ignored', 'ignored-only', '--no-capture'], { stdio: 'inherit', env: { ...process.env, CARGO_BUILD_BUILD_DIR: resolve('target') } });\n",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":runtime",
        ":notices",
        "//package/nested-wayland-session/cli:build",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.lock",
        "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml",
        "../../nested-wayland-session/starting-a-program-in-a-test-rust/LICENSES/**",
        "../../nested-wayland-session/starting-a-program-in-a-test-rust/README.md",
        "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**",
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "XDG_RUNTIME_DIR",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:wrap
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.wrap",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'wrap::'] })\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'wrap', '--test', 'wrap_rows', '--test', 'row_map', '--test', 'wrap_keys', '--test', 'vertical_motion'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:minimap
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.minimap",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'minimap', '--test', 'minimap_scene'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:native
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="test.native",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsdGVyIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJcblxuXG5jb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG5jb25zdCB7IGNvbnRhaW5lckJvdW5kcyB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vY29udGFpbmVyLWJvdW5kcy50cycpKVxuY29uc3QgY29udGFpbmVyTGltaXRzID0gY29udGFpbmVyQm91bmRzKClcbmNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4vLyBJREVfUkVMRUFTRT0xIHNlbGVjdHMgdGhlIFVidW50dSAyNC4wNCByZWxlYXNlIGltYWdlIHRoYXQgc2hpcHBlZCBiaW5hcmllcyBhcmUgY29tcGlsZWQgaW4gKENvbnRhaW5lcmZpbGUucmVsZWFzZSkuXG5jb25zdCByZWxlYXNlID0gcHJvY2Vzcy5lbnYuSURFX1JFTEVBU0UgPT09ICcxJ1xuY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4vLyBjb250YWluZXJJbWFnZUJ1aWxkIGJ1aWxkcyB0aGUgaW1hZ2Ugd2hlbiBpdCBpcyBtaXNzaW5nIG9yIHdhcyBidWlsdCBmcm9tIG90aGVyIGJ1aWxkIGFyZ3VtZW50cyB0aGFuIHRoZXNlICh0aGUgZGlnZXN0IHJpZGVzIG9uIHRoZSBpbWFnZSBhcyBhIGxhYmVsIGFuZCBhbHNvIGNvdmVycyB0aGUgbG9jYWwgaW1hZ2VzIGluIGJhc2VJbWFnZXMpLCBzbyBhbiBpbWFnZSBuZXZlciBvdXRsaXZlcyB0aGUgbG9jayByb3cgaXQgd2FzIGJ1aWx0IGZyb207IGZvcmNlIGJ1aWxkcyByZWdhcmRsZXNzLCBib3VuZGluZ0ZsYWdzIGxpbWl0IHRoZSBidWlsZCB3aXRob3V0IGVudGVyaW5nIHRoZSBkaWdlc3QuXG5jb25zdCBjb250YWluZXJJbWFnZUJ1aWxkID0gKHsgaW1hZ2UsIGNvbnRhaW5lcmZpbGUsIGJ1aWxkQXJndW1lbnRzLCBmb3JjZSA9IGZhbHNlLCBiYXNlSW1hZ2VzID0gW10sIGJvdW5kaW5nRmxhZ3MgPSBbXSB9KSA9PiBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi90ZXN0LWhhcm5lc3MvY29yZS1tYXRyaXgvc3JjL2Jpbi9jb250YWluZXItaW1hZ2UtYnVpbGQtaWYtaW5wdXRzLWNoYW5nZWQudHMnKSwgJy0taW1hZ2UnLCBpbWFnZSwgJy0tY29udGFpbmVyZmlsZScsIGNvbnRhaW5lcmZpbGUsIC4uLihmb3JjZSA/IFsnLS1mb3JjZSddIDogW10pLCAuLi5iYXNlSW1hZ2VzLmZsYXRNYXAoKGJhc2VJbWFnZSkgPT4gWyctLWJhc2UtaW1hZ2UnLCBiYXNlSW1hZ2VdKSwgLi4uYm91bmRpbmdGbGFncy5tYXAoKGZsYWcpID0+ICctLWJvdW5kaW5nLWZsYWc9JyArIGZsYWcpLCAnLS0nLCAuLi5idWlsZEFyZ3VtZW50c10sIHsgc3RkaW86ICdpbmhlcml0JyB9KVxuY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4vLyBUaGUgcmVwb3NpdG9yeS1yb290IGNsaXBweS50b21sIGhvbGRzIHRoZSBmbGVldC13aWRlIGRpc2FsbG93ZWQtbWV0aG9kcyBiYW4gdGhhdCBbbGludHMuY2xpcHB5XSBvbmx5IGFjdGl2YXRlcy5cbi8vIEl0IGlzIG1vdW50ZWQgcmVhZC1vbmx5IG91dHNpZGUgL3dvcmsgYW5kIG5hbWVkIGJ5IENMSVBQWV9DT05GX0RJUjogYSBtb3VudCBvdmVyIC93b3JrL2NsaXBweS50b21sIHdvdWxkIGxlYXZlIGFuXG4vLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbmNvbnN0IHJvb3RDbGlwcHlDb25maWcgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vLi4vY2xpcHB5LnRvbWwnKVxuLy8gVGhlIHJlcG9zaXRvcnktcm9vdCBydXN0Zm10LnRvbWwgZGVjaWRlcyB0aGUgbGF5b3V0IG9mIGV2ZXJ5IGNyYXRlLiBydXN0Zm10IHNlYXJjaGVzIHVwd2FyZCBmcm9tIGVhY2ggc291cmNlIGZpbGUgaW5cbi8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4vLyBsZWF2ZSBhbiBlbXB0eSBmaWxlIGluIHRoZSBwYWNrYWdlIGRpcmVjdG9yeSBvbiB0aGUgaG9zdC5cbmNvbnN0IHJvb3RSdXN0Zm10Q29uZmlnID0gKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJy4uLy4uLy4uL3J1c3RmbXQudG9tbCcpXG4vLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbi8vIGJpbi9ydW4tYm91bmRlZC50cywgc28gYSBtb3VudCwgZW52LCBvciBsaW1pdCBjaGFuZ2UgaXMgbWFkZSBvbmNlIHRoZXJlIChjaGVja2VkIGJ5IHJ1bi1ib3VuZGVkLnRlc3QudHMpLlxuY29uc3QgeyBjcmVhdGVSdW5Cb3VuZGVkIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9ydW4tYm91bmRlZC50cycpKVxuY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbi8vIExhbmd1YWdlIG5hdmlnYXRpb24gdGVzdHMgc3RhcnQgdGhlIHNjcmlwdGVkIGxhbmd1YWdlIHNlcnZlciBmcm9tIGJlc2lkZSB0aGUgdGVzdCBiaW5hcnkuXG5hd2FpdCBydW5DYXJnbyh7IGFyZ3M6IFsnYnVpbGQnLCAnLS1iaW4nLCAnaWRlLXNjcmlwdGVkLWxzcCddIH0pXG4vLyBBIGZpbHRlcmVkIHJ1biBwcmludHMgd2hhdCBpdHMgdGVzdHMgcHJpbnQsIHN1Y2ggYXMgbWVhc3VyZWQgY29udHJhc3QgcmF0aW9zLCBhbmQgcnVucyBldmVyeSBzZWxlY3RlZCB0ZXN0LlxuY29uc3QgZmlsdGVyID0gcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyID8gWyctLW5vLWNhcHR1cmUnLCAnLS1uby1mYWlsLWZhc3QnLCAnLS1maWx0ZXItZXhwcicsIHByb2Nlc3MuZW52LnVzYWdlX2ZpbHRlcl0gOiBbXVxuYXdhaXQgcnVuQm91bmRlZCh7IGFyZ3M6IFsnY2FyZ28nLCAnbmV4dGVzdCcsICdydW4nLCAnLS1iaW4nLCAnbW9ub2Nocm9tYXRpYy1pZGUnLCAuLi5maWx0ZXJdLCAuLi57IGdwdTogdHJ1ZSB9IH0pIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    runnable_dependencies=["//:podman"],
)

# task //package/ide/app:test:native:stress
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="test.native.stress",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W3sibmFtZSI6ImZpbHRlciIsImtpbmQiOiJ2YWx1ZSJ9LHsibmFtZSI6ImNvdW50Iiwia2luZCI6InZhbHVlIiwiZGVmYXVsdCI6IjIwIn0seyJuYW1lIjoiY29waWVzIiwia2luZCI6InZhbHVlIiwiZGVmYXVsdCI6IjQifSx7Im5hbWUiOiJyZXRyaWVzIiwia2luZCI6InZhbHVlIiwiZGVmYXVsdCI6IjAifSx7Im5hbWUiOiJ0aHJlYWRzIiwia2luZCI6InZhbHVlIiwiZGVmYXVsdCI6IjIifSx7Im5hbWUiOiJkZWFkbGluZV9taW51dGVzIiwia2luZCI6InZhbHVlIiwiZGVmYXVsdCI6IjYwIn1dLCJwb3NpdGlvbmFscyI6W10sImVudmlyb25tZW50Ijp7InVzYWdlX2NvcGllcyI6IjQiLCJ1c2FnZV9jb3VudCI6IjIwIiwidXNhZ2VfZGVhZGxpbmVfbWludXRlcyI6IjYwIiwidXNhZ2VfcmV0cmllcyI6IjAiLCJ1c2FnZV90aHJlYWRzIjoiMiJ9fQ== WyJzaCIsICItYyIsICJub2RlIGJpbi9zdHJlc3MtbmF0aXZlLnRzIC0tZmlsdGVyIFwiJHt1c2FnZV9maWx0ZXJ9XCIgLS1jb3VudCBcIiR7dXNhZ2VfY291bnR9XCIgLS1jb3BpZXMgXCIke3VzYWdlX2NvcGllc31cIiAtLXJldHJpZXMgXCIke3VzYWdlX3JldHJpZXN9XCIgLS10aHJlYWRzIFwiJHt1c2FnZV90aHJlYWRzfVwiIC0tZGVhZGxpbmUtbWludXRlcyBcIiR7dXNhZ2VfZGVhZGxpbmVfbWludXRlc31cIiJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    runnable_dependencies=["//:podman"],
)

# task //package/ide/app:test:fonts
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.fonts",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'font_features', '--test', 'inter_features', '--test', 'variable_fonts', '--no-capture'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:search
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.search",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'search_protocol', '--test', 'search_worker', '--test', 'search_scope', '--test', 'search_input'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:reader-lifecycle
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.reader-lifecycle",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:open
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.open",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_open'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:cli
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.cli",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--test', 'cli_args', '--test', 'cli_process'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:nextest-config
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.nextest-config",
    runnable="//:node",
    args=["bin/check-nextest-config.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:bin
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.bin",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { readdirSync } = await import('node:fs')\nconst { spawnSync } = await import('node:child_process')\nconst tests = readdirSync('bin').filter(name => name.endsWith('.test.ts')).map(name => `bin/${name}`)\nif (tests.length === 0) { throw new Error('package/ide/app/bin holds no *.test.ts file, so this task would pass without testing') }\nconst { status } = spawnSync(process.execPath, ['--test', ...tests], { stdio: 'inherit' })\nprocess.exit(status ?? 1)",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:design
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.design",
    runnable="//:node",
    args=["--test", "design/capture-shared.test.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:ignored
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.ignored",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'git_ignore::'] })\n// The timing measurement behind the entry bound, ignored by default, prints its numbers.\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'git_ignore::tests::measure', '--run-ignored', 'only', '--no-capture'] })\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_tree', '--test', 'file_tree_validation', '--test', 'file_tree_requests', '--test', 'file_tree_ignored', '--test', 'directory_worker', '--test', 'directory_worker_ignored'] })\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'change_watch', 'an_ignore_rule_file'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:tree
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.tree",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_tree', '--test', 'file_tree_validation', '--test', 'file_tree_requests', '--test', 'directory_worker'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst { ciJobRunsWithoutAContainer } = await import((await import('node:path')).resolve('bin/ci-job-runs-without-a-container.ts'))\n// A CI job that runs this package's tasks on the machine itself runs Clippy there and skips the container image.\nconst host = ciJobRunsWithoutAContainer({ environment: process.env })\nlet runCargo = undefined\nif (!host) {\n  // Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\n  const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\n  const containerLimits = containerBounds()\n  console.error(containerLimits.summary)\n  // IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\n  const release = process.env.IDE_RELEASE === '1'\n  const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n  // containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\n  const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n  // The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n  // It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n  // empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\n  const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n  // The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n  // /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n  // leave an empty file in the package directory on the host.\n  const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n  // The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n  // bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\n  const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\n  ;({ runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig }))\n}\nif (host) {\n  // The job's cargo settings put the build folder below Cargo's home; the runtime and notices tasks wrote target files here.\n  execFileSync('cargo', ['clippy', '--all-targets', '--', '--deny', 'warnings'], { stdio: 'inherit', env: { ...process.env, CARGO_BUILD_BUILD_DIR: (await import('node:path')).resolve('target') } })\n} else {\n  await runCargo({ args: ['clippy', '--all-targets', '--', '--deny', 'warnings'] })\n}\n",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_JOB", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:release
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="lint.release",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\n// Code behind cfg(debug_assertions) is absent from release builds, so unused items there show only in this profile.\nawait runBounded({ args: ['env', '--unset=SLINT_EMIT_DEBUG_INFO', 'cargo', 'clippy', '--release', '--bin', 'monochromatic-ide', '--', '--deny', 'warnings'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/ide/app:inspect:search-runtime
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.search-runtime",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runBounded({ args: ['rg', '--version'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:rg"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:listview-algorithm
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="inspect.listview-algorithm",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoic291cmNlIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6dHJ1ZX1dfQ== WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuXG5jb25zdCB7IG1rZHRlbXBTeW5jLCByZWFkRmlsZVN5bmMsIHdyaXRlRmlsZVN5bmMsIGNvcHlGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmZzJylcbmNvbnN0IHsgaG9tZWRpciB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOm9zJylcbmNvbnN0IHsgam9pbiwgcmVzb2x2ZSB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKVxuY29uc3Qgc291cmNlID0gcmVhZEZpbGVTeW5jKHByb2Nlc3MuZW52LnVzYWdlX3NvdXJjZSwgJ3V0ZjgnKVxuY29uc3Qgc3RhcnQgPSBzb3VyY2UuaW5kZXhPZignZm4gdXBkYXRlX3Zpc2libGVfaW5zdGFuY2VzKCcpXG5jb25zdCBlbmQgPSBzb3VyY2UuaW5kZXhPZignLy8vIEFkYXB0ZXIgaW1wbGVtZW50aW5nIFtgUmVwZWF0ZXJJbnN0YW5jZU9wc2BdJywgc3RhcnQpXG5pZiAoc3RhcnQgPCAwIHx8IGVuZCA8IHN0YXJ0KSB0aHJvdyBuZXcgRXJyb3IoJ1NsaW50IHZpcnR1YWxpemF0aW9uIGZ1bmN0aW9uIGJvdW5kYXJpZXMgd2VyZSBub3QgZm91bmQnKVxuY29uc3QgZGlyZWN0b3J5ID0gbWtkdGVtcFN5bmMoam9pbihob21lZGlyKCksICd0ZW1wJywgJ2FnZW50JywgJ2lkZS1saXN0dmlldy1hbGdvcml0aG0tJykpXG53cml0ZUZpbGVTeW5jKGpvaW4oZGlyZWN0b3J5LCAnYWxnb3JpdGhtLnJzJyksIHNvdXJjZS5zbGljZShzdGFydCwgZW5kKSlcbmNvcHlGaWxlU3luYyhyZXNvbHZlKCcuLi8uLi8uLi9kb2MvdHJvdWJsZXNob290aW5nL3NsaW50LWxpc3R2aWV3LXJhbmRvbS1zZWVrLXByb2JlLnJzJyksIGpvaW4oZGlyZWN0b3J5LCAnaGFybmVzcy5ycycpKVxuY29uc3QgeyBjb250YWluZXJCb3VuZHMgfSA9IGF3YWl0IGltcG9ydChyZXNvbHZlKCdiaW4vY29udGFpbmVyLWJvdW5kcy50cycpKVxuY29uc3QgY29udGFpbmVyTGltaXRzID0gY29udGFpbmVyQm91bmRzKClcbmNvbnN0IHsgY3JlYXRlUnVuQm91bmRlZCB9ID0gYXdhaXQgaW1wb3J0KHJlc29sdmUoJ2Jpbi9ydW4tYm91bmRlZC50cycpKVxuY29uc3QgeyBydW5Cb3VuZGVkIH0gPSBjcmVhdGVSdW5Cb3VuZGVkKHsgaW1hZ2U6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWc6IHJlc29sdmUoJy4uLy4uLy4uL2NsaXBweS50b21sJyksIHJvb3RSdXN0Zm10Q29uZmlnOiByZXNvbHZlKCcuLi8uLi8uLi9ydXN0Zm10LnRvbWwnKSwgd29ya0RpcmVjdG9yeTogZGlyZWN0b3J5IH0pXG5jb25zb2xlLmxvZygnU3RhbmRhbG9uZSBhbGdvcml0aG0gY29udHJvbHM6ICcgKyBkaXJlY3RvcnkpXG5hd2FpdCBydW5Cb3VuZGVkKHsgYXJnczogWydydXN0YycsICctLWVkaXRpb249MjAyNCcsICctLXRlc3QnLCAnaGFybmVzcy5ycycsICctLW91dC1kaXInLCAnL3dvcmsnXSB9KVxuYXdhaXQgcnVuQm91bmRlZCh7IGFyZ3M6IFsnL3dvcmsvaGFybmVzcycsICctLW5vY2FwdHVyZSddIH0pIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:layout-constraints
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.layout-constraints",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { chmodSync, mkdirSync, mkdtempSync, writeFileSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { spawnSync } = await import('node:child_process')\nconst scratchRoot = join(homedir(), 'temp', 'agent')\nmkdirSync(scratchRoot, { recursive: true, mode: 0o700 })\nchmodSync(scratchRoot, 0o700)\nconst directory = mkdtempSync(join(homedir(), 'temp', 'agent', 'ide-layout-constraints-'))\nconst cases = [\n  { name: 'fixed-plus-min', body: 'HorizontalLayout { Rectangle { width: 256px; min-width: 256px; } }', diagnostic: \"Cannot specify both 'width' and 'min-width'\" },\n  { name: 'touch-fixed-plus-min', body: 'TouchArea { width: 48px; min-width: 48px; }', diagnostic: \"Cannot specify both 'width' and 'min-width'\" },\n  { name: 'equal-min-max', body: 'HorizontalLayout { Rectangle { min-width: 256px; max-width: 256px; } }' },\n  { name: 'bounded-row-touch', body: 'HorizontalLayout { Rectangle { min-width: 48px; min-height: 48px; TouchArea { width: parent.width; height: parent.height; } } }' },\n]\nconst results = []\nfor (const item of cases) {\n  const file = join(directory, item.name + '.slint')\n  writeFileSync(file, 'export component Case inherits Window { ' + item.body + ' }')\n  const result = spawnSync('slint-viewer', ['--check', file], { encoding: 'utf8' })\n  if (result.error) throw result.error\n  const stderr = result.stderr ?? ''\n  const matches = item.diagnostic ? result.status !== 0 && stderr.includes(item.diagnostic) : result.status === 0\n  if (!matches) throw new Error('Unexpected Slint result for ' + item.name + ': ' + stderr)\n  results.push({ name: item.name, exit: result.status, stderr })\n}\nwriteFileSync(join(directory, 'results.json'), JSON.stringify(results, null, 2))\nconsole.log(JSON.stringify({ directory, results }, null, 2))",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "GITHUB_TOKEN",
        "USER",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:find
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.find",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'find', '--test', 'find_navigation', '--test', 'find_worker', '--test', 'find_reference', '--test', 'find_paint', '--test', 'source_frame'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:annotations
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.annotations",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'row_map', '--test', 'virtual_row', '--test', 'annotation', '--test', 'annotation_frame', '--test', 'annotation_layout', '--test', 'annotation_placement', '--test', 'wrap_annotations', '--test', 'source_frame', '--no-capture'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:annotations-native
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.annotations-native",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runBounded({ args: ['cargo', 'nextest', 'run', '--bin', 'monochromatic-ide', '--no-capture', '--filter-expr', 'test(/annotation/)'], ...{ gpu: true } })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:find-regex
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.find-regex",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'find_reference', '--no-capture'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:find-reference
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.find-reference",
    runnable="//:node",
    args=["bin/inspect-find-reference.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:search-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.search-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXNlYXJjaC1ndWFyZHMudHMiXQ== \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:find-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.find-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWZpbmQtZ3VhcmRzLnRzIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:source-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.source-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXNvdXJjZS1ndWFyZHMudHMiXQ== \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:sidebar-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.sidebar-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXNpZGViYXItZ3VhcmRzLnRzIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:theme-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.theme-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXRoZW1lLWd1YXJkcy50cyJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:annotation-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.annotation-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWFubm90YXRpb24tZ3VhcmRzLnRzIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:ignored-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.ignored-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWlnbm9yZWQtZ3VhcmRzLnRzIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:watch-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.watch-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXdhdGNoLWd1YXJkcy50cyJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:refresh-latency
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.refresh-latency",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjp0cnVlfSx7Im5hbWUiOiJjYXJnbyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfSx7Im5hbWUiOiJydW5zIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2UsImRlZmF1bHQiOiIzIn0seyJuYW1lIjoicGFja2FnZSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfSx7Im5hbWUiOiJmaWx0ZXIiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZSwiZGVmYXVsdCI6InJlZnJlc2hfbGF0ZW5jeSJ9XSwiZW52aXJvbm1lbnQiOnsidXNhZ2VfZmlsdGVyIjoicmVmcmVzaF9sYXRlbmN5IiwidXNhZ2VfcnVucyI6IjMifX0= WyJub2RlIiwgImJpbi9pbnNwZWN0LXJlZnJlc2gtbGF0ZW5jeS50cyJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:idle-cost
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.idle-cost",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjp0cnVlfSx7Im5hbWUiOiJjYXJnbyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfSx7Im5hbWUiOiJwcm9maWxlIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2UsImRlZmF1bHQiOiJkZWJ1ZyJ9LHsibmFtZSI6ImNvbXBhcmUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZSwiZGVmYXVsdCI6IjEwIn0seyJuYW1lIjoiZm9sZGVycyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlLCJkZWZhdWx0IjoiMSwxMiwxMDAifSx7Im5hbWUiOiJzZWNvbmRzIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2UsImRlZmF1bHQiOiI2MCJ9LHsibmFtZSI6InJ1bnMiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZSwiZGVmYXVsdCI6IjMifV0sImVudmlyb25tZW50Ijp7InVzYWdlX2NvbXBhcmUiOiIxMCIsInVzYWdlX2ZvbGRlcnMiOiIxLDEyLDEwMCIsInVzYWdlX3Byb2ZpbGUiOiJkZWJ1ZyIsInVzYWdlX3J1bnMiOiIzIiwidXNhZ2Vfc2Vjb25kcyI6IjYwIn19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWlkbGUtY29zdC50cyJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
)

# task //package/ide/app:inspect:watch-limit
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="inspect.watch-limit",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjp0cnVlfSx7Im5hbWUiOiJjYXJnbyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfSx7Im5hbWUiOiJmb2xkZXJzIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2UsImRlZmF1bHQiOiIxMiJ9LHsibmFtZSI6ImxpbWl0IiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2UsImRlZmF1bHQiOiI0In0seyJuYW1lIjoic2Vjb25kcyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlLCJkZWZhdWx0IjoiNjAifV0sImVudmlyb25tZW50Ijp7InVzYWdlX2ZvbGRlcnMiOiIxMiIsInVzYWdlX2xpbWl0IjoiNCIsInVzYWdlX3NlY29uZHMiOiI2MCJ9fQ== WyJub2RlIiwgImJpbi9pbnNwZWN0LXdhdGNoLWxpbWl0LnRzIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
)

# task //package/ide/app:inspect:watch-scope
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.watch-scope",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjp0cnVlfSx7Im5hbWUiOiJ2aWV3cG9ydF9jYWNoZSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOnRydWV9LHsibmFtZSI6ImNhcmdvIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9LHsibmFtZSI6InJ1bnMiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZSwiZGVmYXVsdCI6IjMifV0sImVudmlyb25tZW50Ijp7InVzYWdlX3J1bnMiOiIzIn19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXdhdGNoLXNjb3BlLnRzIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:server-watches
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.server-watches",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })\nexecFileSync('node', ['bin/inspect-server-watches.ts'], { stdio: 'inherit' })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:search-accessibility
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.search-accessibility",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { chmodSync, mkdirSync, mkdtempSync, writeFileSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { spawnSync } = await import('node:child_process')\nconst scratchRoot = join(homedir(), 'temp', 'agent')\nmkdirSync(scratchRoot, { recursive: true, mode: 0o700 })\nchmodSync(scratchRoot, 0o700)\nconst directory = mkdtempSync(join(homedir(), 'temp', 'agent', 'ide-search-accessibility-'))\nconst version = spawnSync('slint-viewer', ['--version'], { encoding: 'utf8' })\nif (version.error || version.status !== 0) throw version.error ?? new Error(version.stderr)\nconst results = []\nfor (const role of ['search', 'region', 'dialog']) {\n  const path = join(directory, role + '.slint')\n  writeFileSync(path, 'export component Case inherits Window { Rectangle { accessible-role: ' + role + '; } }')\n  const result = spawnSync('slint-viewer', ['--check', path], { encoding: 'utf8' })\n  if (result.error) throw result.error\n  const expected = role === 'dialog' ? result.status !== 0 && result.stderr.includes(\"Unknown unqualified identifier 'dialog'\") : result.status === 0\n  if (!expected) throw new Error('Unexpected accessible role result: ' + role + ': ' + result.stderr)\n  results.push({ role, status: result.status, stderr: result.stderr })\n}\nconst record = { directory, version: version.stdout.trim(), results }\nwriteFileSync(join(directory, 'results.json'), JSON.stringify(record, null, 2))\nconsole.log(JSON.stringify(record, null, 2))",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "GITHUB_TOKEN",
        "USER",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:slint
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_lint.slint_step_0",
    runnable="//:slint-viewer",
    args=["--check", "ui/app.slint"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.slint_step_1",
    runnable="//:slint-viewer",
    args=["--check", "ui/tree.slint"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.slint_step_0"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.slint_step_2",
    runnable="//:slint-viewer",
    args=["--check", "ui/search.slint"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.slint_step_1"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.slint_step_3",
    runnable="//:slint-viewer",
    args=["--check", "ui/find.slint"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.slint_step_2"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.slint_step_4",
    runnable="//:slint-viewer",
    args=["--check", "ui/query-input.slint"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.slint_step_3"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.slint_step_5",
    runnable="//:slint-viewer",
    args=["--check", "ui/divider.slint"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.slint_step_4"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.slint_step_6",
    runnable="//:slint-viewer",
    args=["--check", "ui/hover.slint"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.slint_step_5"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.slint_step_7",
    runnable="//:slint-viewer",
    args=["--check", "ui/references.slint"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.slint_step_6"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint.slint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.slint_step_7"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "GITHUB_TOKEN",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:rustfmt
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.rustfmt",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['fmt', '--check'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:oxlint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:oxlint",
    args=[],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:tsrs",
    args=["--build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:buildAndLint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\n// Only the application binary: the runtime, inspection, and scripted-server helpers are build and test tools.\n// SLINT_EMIT_DEBUG_INFO keeps element ids, which the native tests need to find elements by name; sibling release builds do not set it.\n// The earlier fixed 2 GiB and 2 CPU bound was enough: measured on 2026-10-05, a build from an empty release directory\n// peaked at 1,116 MiB of anonymous memory with no out-of-memory kill and took 15 to 19 minutes on a loaded host.\nawait runBounded({ args: ['env', '--unset=SLINT_EMIT_DEBUG_INFO', 'cargo', 'build', '--release', '--bin', 'monochromatic-ide'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CONTAINER_LIMIT_DISK_WEIGHT",
        "IDE_CONTAINER_CPUS",
        "IDE_CONTAINER_MEMORY",
        "IDE_RELEASE",
        "GITHUB_ACTIONS",
        "CI",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:tsrs",
    args=["--build"],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="buildAndLint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:format:oxlint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.oxlint",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-fix-until-stable', [])",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint
# Workspace: runs //:lint:monochromatic-lint with fixed forwarded arguments, so it reads that task from the checkout
adhoc_tool(
    name="_lint_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//package/ide/app:lint.clippy",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_lint_step_0",
        "//package/ide/app:lint.rustfmt",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_2",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'lint-monochromatic-lint', ['package/ide/app'])",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_1"],
    log_output=True,
    timeout=900,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    workdir="/",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
)

adhoc_tool(
    name="_lint_step_3",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_lint_step_2",
        "//package/ide/app:lint.slint",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_4",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_lint_step_3",
        "//package/ide/app:lint.oxlint",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_5",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_lint_step_4",
        "//package/ide/app:lint.types",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_5"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:format:rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['fmt'] })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:syntax
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="test.syntax",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsdGVyIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJcblxuXG5jb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG5jb25zdCB7IGNvbnRhaW5lckJvdW5kcyB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vY29udGFpbmVyLWJvdW5kcy50cycpKVxuY29uc3QgY29udGFpbmVyTGltaXRzID0gY29udGFpbmVyQm91bmRzKClcbmNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4vLyBJREVfUkVMRUFTRT0xIHNlbGVjdHMgdGhlIFVidW50dSAyNC4wNCByZWxlYXNlIGltYWdlIHRoYXQgc2hpcHBlZCBiaW5hcmllcyBhcmUgY29tcGlsZWQgaW4gKENvbnRhaW5lcmZpbGUucmVsZWFzZSkuXG5jb25zdCByZWxlYXNlID0gcHJvY2Vzcy5lbnYuSURFX1JFTEVBU0UgPT09ICcxJ1xuY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4vLyBjb250YWluZXJJbWFnZUJ1aWxkIGJ1aWxkcyB0aGUgaW1hZ2Ugd2hlbiBpdCBpcyBtaXNzaW5nIG9yIHdhcyBidWlsdCBmcm9tIG90aGVyIGJ1aWxkIGFyZ3VtZW50cyB0aGFuIHRoZXNlICh0aGUgZGlnZXN0IHJpZGVzIG9uIHRoZSBpbWFnZSBhcyBhIGxhYmVsIGFuZCBhbHNvIGNvdmVycyB0aGUgbG9jYWwgaW1hZ2VzIGluIGJhc2VJbWFnZXMpLCBzbyBhbiBpbWFnZSBuZXZlciBvdXRsaXZlcyB0aGUgbG9jayByb3cgaXQgd2FzIGJ1aWx0IGZyb207IGZvcmNlIGJ1aWxkcyByZWdhcmRsZXNzLCBib3VuZGluZ0ZsYWdzIGxpbWl0IHRoZSBidWlsZCB3aXRob3V0IGVudGVyaW5nIHRoZSBkaWdlc3QuXG5jb25zdCBjb250YWluZXJJbWFnZUJ1aWxkID0gKHsgaW1hZ2UsIGNvbnRhaW5lcmZpbGUsIGJ1aWxkQXJndW1lbnRzLCBmb3JjZSA9IGZhbHNlLCBiYXNlSW1hZ2VzID0gW10sIGJvdW5kaW5nRmxhZ3MgPSBbXSB9KSA9PiBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi90ZXN0LWhhcm5lc3MvY29yZS1tYXRyaXgvc3JjL2Jpbi9jb250YWluZXItaW1hZ2UtYnVpbGQtaWYtaW5wdXRzLWNoYW5nZWQudHMnKSwgJy0taW1hZ2UnLCBpbWFnZSwgJy0tY29udGFpbmVyZmlsZScsIGNvbnRhaW5lcmZpbGUsIC4uLihmb3JjZSA/IFsnLS1mb3JjZSddIDogW10pLCAuLi5iYXNlSW1hZ2VzLmZsYXRNYXAoKGJhc2VJbWFnZSkgPT4gWyctLWJhc2UtaW1hZ2UnLCBiYXNlSW1hZ2VdKSwgLi4uYm91bmRpbmdGbGFncy5tYXAoKGZsYWcpID0+ICctLWJvdW5kaW5nLWZsYWc9JyArIGZsYWcpLCAnLS0nLCAuLi5idWlsZEFyZ3VtZW50c10sIHsgc3RkaW86ICdpbmhlcml0JyB9KVxuY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4vLyBUaGUgcmVwb3NpdG9yeS1yb290IGNsaXBweS50b21sIGhvbGRzIHRoZSBmbGVldC13aWRlIGRpc2FsbG93ZWQtbWV0aG9kcyBiYW4gdGhhdCBbbGludHMuY2xpcHB5XSBvbmx5IGFjdGl2YXRlcy5cbi8vIEl0IGlzIG1vdW50ZWQgcmVhZC1vbmx5IG91dHNpZGUgL3dvcmsgYW5kIG5hbWVkIGJ5IENMSVBQWV9DT05GX0RJUjogYSBtb3VudCBvdmVyIC93b3JrL2NsaXBweS50b21sIHdvdWxkIGxlYXZlIGFuXG4vLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbmNvbnN0IHJvb3RDbGlwcHlDb25maWcgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vLi4vY2xpcHB5LnRvbWwnKVxuLy8gVGhlIHJlcG9zaXRvcnktcm9vdCBydXN0Zm10LnRvbWwgZGVjaWRlcyB0aGUgbGF5b3V0IG9mIGV2ZXJ5IGNyYXRlLiBydXN0Zm10IHNlYXJjaGVzIHVwd2FyZCBmcm9tIGVhY2ggc291cmNlIGZpbGUgaW5cbi8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4vLyBsZWF2ZSBhbiBlbXB0eSBmaWxlIGluIHRoZSBwYWNrYWdlIGRpcmVjdG9yeSBvbiB0aGUgaG9zdC5cbmNvbnN0IHJvb3RSdXN0Zm10Q29uZmlnID0gKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJy4uLy4uLy4uL3J1c3RmbXQudG9tbCcpXG4vLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbi8vIGJpbi9ydW4tYm91bmRlZC50cywgc28gYSBtb3VudCwgZW52LCBvciBsaW1pdCBjaGFuZ2UgaXMgbWFkZSBvbmNlIHRoZXJlIChjaGVja2VkIGJ5IHJ1bi1ib3VuZGVkLnRlc3QudHMpLlxuY29uc3QgeyBjcmVhdGVSdW5Cb3VuZGVkIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9ydW4tYm91bmRlZC50cycpKVxuY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbmNvbnN0IGZpbHRlciA9IHByb2Nlc3MuZW52LnVzYWdlX2ZpbHRlciA/IFtwcm9jZXNzLmVudi51c2FnZV9maWx0ZXJdIDogW11cbmF3YWl0IHJ1bkNhcmdvKHsgYXJnczogWyduZXh0ZXN0JywgJ3J1bicsICctLW5vLWRlZmF1bHQtZmVhdHVyZXMnLCAnLS10ZXN0JywgJ3N5bnRheCcsICctLXRlc3QnLCAnc3ludGF4X2luamVjdGlvbicsICctLXRlc3QnLCAnc3ludGF4X2ludmVudG9yeScsICctLXRlc3QnLCAnc3ludGF4X21hcmtkb3duJywgJy0tdGVzdCcsICdzeW50YXhfbWFya2Rvd25fZmFjZXMnLCAnLS10ZXN0JywgJ3N5bnRheF9wcm92aXNpb25pbmcnLCAnLS10ZXN0JywgJ3N5bnRheF9zaGFkb3dpbmcnLCAuLi5maWx0ZXIsIC4uLihmaWx0ZXIubGVuZ3RoID8gWyctLScsICctLW5vY2FwdHVyZSddIDogW10pXSB9KSJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime"],
    workdir=".",
    runnable_dependencies=["//:podman"],
)

# task //package/ide/app:test:language
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="test.language",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsdGVyIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJcblxuXG5jb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG5jb25zdCB7IGNvbnRhaW5lckJvdW5kcyB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vY29udGFpbmVyLWJvdW5kcy50cycpKVxuY29uc3QgY29udGFpbmVyTGltaXRzID0gY29udGFpbmVyQm91bmRzKClcbmNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4vLyBJREVfUkVMRUFTRT0xIHNlbGVjdHMgdGhlIFVidW50dSAyNC4wNCByZWxlYXNlIGltYWdlIHRoYXQgc2hpcHBlZCBiaW5hcmllcyBhcmUgY29tcGlsZWQgaW4gKENvbnRhaW5lcmZpbGUucmVsZWFzZSkuXG5jb25zdCByZWxlYXNlID0gcHJvY2Vzcy5lbnYuSURFX1JFTEVBU0UgPT09ICcxJ1xuY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4vLyBjb250YWluZXJJbWFnZUJ1aWxkIGJ1aWxkcyB0aGUgaW1hZ2Ugd2hlbiBpdCBpcyBtaXNzaW5nIG9yIHdhcyBidWlsdCBmcm9tIG90aGVyIGJ1aWxkIGFyZ3VtZW50cyB0aGFuIHRoZXNlICh0aGUgZGlnZXN0IHJpZGVzIG9uIHRoZSBpbWFnZSBhcyBhIGxhYmVsIGFuZCBhbHNvIGNvdmVycyB0aGUgbG9jYWwgaW1hZ2VzIGluIGJhc2VJbWFnZXMpLCBzbyBhbiBpbWFnZSBuZXZlciBvdXRsaXZlcyB0aGUgbG9jayByb3cgaXQgd2FzIGJ1aWx0IGZyb207IGZvcmNlIGJ1aWxkcyByZWdhcmRsZXNzLCBib3VuZGluZ0ZsYWdzIGxpbWl0IHRoZSBidWlsZCB3aXRob3V0IGVudGVyaW5nIHRoZSBkaWdlc3QuXG5jb25zdCBjb250YWluZXJJbWFnZUJ1aWxkID0gKHsgaW1hZ2UsIGNvbnRhaW5lcmZpbGUsIGJ1aWxkQXJndW1lbnRzLCBmb3JjZSA9IGZhbHNlLCBiYXNlSW1hZ2VzID0gW10sIGJvdW5kaW5nRmxhZ3MgPSBbXSB9KSA9PiBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi90ZXN0LWhhcm5lc3MvY29yZS1tYXRyaXgvc3JjL2Jpbi9jb250YWluZXItaW1hZ2UtYnVpbGQtaWYtaW5wdXRzLWNoYW5nZWQudHMnKSwgJy0taW1hZ2UnLCBpbWFnZSwgJy0tY29udGFpbmVyZmlsZScsIGNvbnRhaW5lcmZpbGUsIC4uLihmb3JjZSA/IFsnLS1mb3JjZSddIDogW10pLCAuLi5iYXNlSW1hZ2VzLmZsYXRNYXAoKGJhc2VJbWFnZSkgPT4gWyctLWJhc2UtaW1hZ2UnLCBiYXNlSW1hZ2VdKSwgLi4uYm91bmRpbmdGbGFncy5tYXAoKGZsYWcpID0+ICctLWJvdW5kaW5nLWZsYWc9JyArIGZsYWcpLCAnLS0nLCAuLi5idWlsZEFyZ3VtZW50c10sIHsgc3RkaW86ICdpbmhlcml0JyB9KVxuY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4vLyBUaGUgcmVwb3NpdG9yeS1yb290IGNsaXBweS50b21sIGhvbGRzIHRoZSBmbGVldC13aWRlIGRpc2FsbG93ZWQtbWV0aG9kcyBiYW4gdGhhdCBbbGludHMuY2xpcHB5XSBvbmx5IGFjdGl2YXRlcy5cbi8vIEl0IGlzIG1vdW50ZWQgcmVhZC1vbmx5IG91dHNpZGUgL3dvcmsgYW5kIG5hbWVkIGJ5IENMSVBQWV9DT05GX0RJUjogYSBtb3VudCBvdmVyIC93b3JrL2NsaXBweS50b21sIHdvdWxkIGxlYXZlIGFuXG4vLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbmNvbnN0IHJvb3RDbGlwcHlDb25maWcgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vLi4vY2xpcHB5LnRvbWwnKVxuLy8gVGhlIHJlcG9zaXRvcnktcm9vdCBydXN0Zm10LnRvbWwgZGVjaWRlcyB0aGUgbGF5b3V0IG9mIGV2ZXJ5IGNyYXRlLiBydXN0Zm10IHNlYXJjaGVzIHVwd2FyZCBmcm9tIGVhY2ggc291cmNlIGZpbGUgaW5cbi8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4vLyBsZWF2ZSBhbiBlbXB0eSBmaWxlIGluIHRoZSBwYWNrYWdlIGRpcmVjdG9yeSBvbiB0aGUgaG9zdC5cbmNvbnN0IHJvb3RSdXN0Zm10Q29uZmlnID0gKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJy4uLy4uLy4uL3J1c3RmbXQudG9tbCcpXG4vLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbi8vIGJpbi9ydW4tYm91bmRlZC50cywgc28gYSBtb3VudCwgZW52LCBvciBsaW1pdCBjaGFuZ2UgaXMgbWFkZSBvbmNlIHRoZXJlIChjaGVja2VkIGJ5IHJ1bi1ib3VuZGVkLnRlc3QudHMpLlxuY29uc3QgeyBjcmVhdGVSdW5Cb3VuZGVkIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9ydW4tYm91bmRlZC50cycpKVxuY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbmNvbnN0IGZpbHRlciA9IHByb2Nlc3MuZW52LnVzYWdlX2ZpbHRlciA/IFtwcm9jZXNzLmVudi51c2FnZV9maWx0ZXJdIDogW11cbmF3YWl0IHJ1bkNhcmdvKHsgYXJnczogWyduZXh0ZXN0JywgJ3J1bicsICctLW5vLWRlZmF1bHQtZmVhdHVyZXMnLCAnLS1saWInLCAnLS10ZXN0JywgJ2xhbmd1YWdlJywgLi4uZmlsdGVyXSB9KSJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
)

# task //package/ide/app:inspect:language
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })\nexecFileSync('node', ['bin/inspect-language.ts'], { stdio: 'inherit' })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-lifecycle
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-lifecycle",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })\nexecFileSync('node', ['bin/inspect-language-lifecycle.ts'], { stdio: 'inherit' })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-confinement
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-confinement",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect', '--bin', 'ide-scripted-lsp'] })\nexecFileSync('node', ['bin/inspect-language-confinement.ts'], { stdio: 'inherit' })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-toolchain
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-toolchain",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in\n// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would\n// leave an empty file in the package directory on the host.\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\n// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in\n// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })\nexecFileSync('node', ['bin/inspect-language-toolchain.ts'], { stdio: 'inherit' })",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "Containerfile.release",
        "LICENSES/**",
        "README.md",
        "about.json.hbs",
        "about.toml",
        "asset/**",
        "bin/**",
        "build.rs",
        "design/**",
        "monochromatic-lint.prerequisites.jsonc",
        "pants-tasks.json",
        "share/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
        "ui/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../../rustfmt.toml",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.language-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWxhbmd1YWdlLWd1YXJkcy50cyJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:language-lifecycle-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.language-lifecycle-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWxhbmd1YWdlLWxpZmVjeWNsZS1ndWFyZHMudHMiXQ== \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:log-stall
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.log-stall",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjp0cnVlfSx7Im5hbWUiOiJjYXJnbyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfSx7Im5hbWUiOiJzZWNvbmRzIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgImJpbi9pbnNwZWN0LWxvZy1zdGFsbC50cyJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
)

# task //package/ide/app:inspect:language-reap-rate
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.language-reap-rate",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjp0cnVlfSx7Im5hbWUiOiJjYXJnbyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfSx7Im5hbWUiOiJydW5zIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9LHsibmFtZSI6InBhcmFsbGVsIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9LHsibmFtZSI6InJvdW5kcyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWxhbmd1YWdlLXJlYXAtcmF0ZS50cyJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:language-navigation-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.language-navigation-guards",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWxhbmd1YWdlLW5hdmlnYXRpb24tZ3VhcmRzLnRzIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/ide/app:inspect:native
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="inspect.native",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoic2NoZW1lIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2UsImRlZmF1bHQiOiJkYXJrIn0seyJuYW1lIjoiZml4dHVyZSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlLCJkZWZhdWx0IjoiYmFzaWMifV0sImVudmlyb25tZW50Ijp7InVzYWdlX2ZpeHR1cmUiOiJiYXNpYyIsInVzYWdlX3NjaGVtZSI6ImRhcmsifX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJcblxuXG5jb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG5jb25zdCB7IGNvbnRhaW5lckJvdW5kcyB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vY29udGFpbmVyLWJvdW5kcy50cycpKVxuY29uc3QgY29udGFpbmVyTGltaXRzID0gY29udGFpbmVyQm91bmRzKClcbmNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4vLyBJREVfUkVMRUFTRT0xIHNlbGVjdHMgdGhlIFVidW50dSAyNC4wNCByZWxlYXNlIGltYWdlIHRoYXQgc2hpcHBlZCBiaW5hcmllcyBhcmUgY29tcGlsZWQgaW4gKENvbnRhaW5lcmZpbGUucmVsZWFzZSkuXG5jb25zdCByZWxlYXNlID0gcHJvY2Vzcy5lbnYuSURFX1JFTEVBU0UgPT09ICcxJ1xuY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4vLyBjb250YWluZXJJbWFnZUJ1aWxkIGJ1aWxkcyB0aGUgaW1hZ2Ugd2hlbiBpdCBpcyBtaXNzaW5nIG9yIHdhcyBidWlsdCBmcm9tIG90aGVyIGJ1aWxkIGFyZ3VtZW50cyB0aGFuIHRoZXNlICh0aGUgZGlnZXN0IHJpZGVzIG9uIHRoZSBpbWFnZSBhcyBhIGxhYmVsIGFuZCBhbHNvIGNvdmVycyB0aGUgbG9jYWwgaW1hZ2VzIGluIGJhc2VJbWFnZXMpLCBzbyBhbiBpbWFnZSBuZXZlciBvdXRsaXZlcyB0aGUgbG9jayByb3cgaXQgd2FzIGJ1aWx0IGZyb207IGZvcmNlIGJ1aWxkcyByZWdhcmRsZXNzLCBib3VuZGluZ0ZsYWdzIGxpbWl0IHRoZSBidWlsZCB3aXRob3V0IGVudGVyaW5nIHRoZSBkaWdlc3QuXG5jb25zdCBjb250YWluZXJJbWFnZUJ1aWxkID0gKHsgaW1hZ2UsIGNvbnRhaW5lcmZpbGUsIGJ1aWxkQXJndW1lbnRzLCBmb3JjZSA9IGZhbHNlLCBiYXNlSW1hZ2VzID0gW10sIGJvdW5kaW5nRmxhZ3MgPSBbXSB9KSA9PiBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi90ZXN0LWhhcm5lc3MvY29yZS1tYXRyaXgvc3JjL2Jpbi9jb250YWluZXItaW1hZ2UtYnVpbGQtaWYtaW5wdXRzLWNoYW5nZWQudHMnKSwgJy0taW1hZ2UnLCBpbWFnZSwgJy0tY29udGFpbmVyZmlsZScsIGNvbnRhaW5lcmZpbGUsIC4uLihmb3JjZSA/IFsnLS1mb3JjZSddIDogW10pLCAuLi5iYXNlSW1hZ2VzLmZsYXRNYXAoKGJhc2VJbWFnZSkgPT4gWyctLWJhc2UtaW1hZ2UnLCBiYXNlSW1hZ2VdKSwgLi4uYm91bmRpbmdGbGFncy5tYXAoKGZsYWcpID0+ICctLWJvdW5kaW5nLWZsYWc9JyArIGZsYWcpLCAnLS0nLCAuLi5idWlsZEFyZ3VtZW50c10sIHsgc3RkaW86ICdpbmhlcml0JyB9KVxuY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4vLyBUaGUgcmVwb3NpdG9yeS1yb290IGNsaXBweS50b21sIGhvbGRzIHRoZSBmbGVldC13aWRlIGRpc2FsbG93ZWQtbWV0aG9kcyBiYW4gdGhhdCBbbGludHMuY2xpcHB5XSBvbmx5IGFjdGl2YXRlcy5cbi8vIEl0IGlzIG1vdW50ZWQgcmVhZC1vbmx5IG91dHNpZGUgL3dvcmsgYW5kIG5hbWVkIGJ5IENMSVBQWV9DT05GX0RJUjogYSBtb3VudCBvdmVyIC93b3JrL2NsaXBweS50b21sIHdvdWxkIGxlYXZlIGFuXG4vLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbmNvbnN0IHJvb3RDbGlwcHlDb25maWcgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vLi4vY2xpcHB5LnRvbWwnKVxuLy8gVGhlIHJlcG9zaXRvcnktcm9vdCBydXN0Zm10LnRvbWwgZGVjaWRlcyB0aGUgbGF5b3V0IG9mIGV2ZXJ5IGNyYXRlLiBydXN0Zm10IHNlYXJjaGVzIHVwd2FyZCBmcm9tIGVhY2ggc291cmNlIGZpbGUgaW5cbi8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4vLyBsZWF2ZSBhbiBlbXB0eSBmaWxlIGluIHRoZSBwYWNrYWdlIGRpcmVjdG9yeSBvbiB0aGUgaG9zdC5cbmNvbnN0IHJvb3RSdXN0Zm10Q29uZmlnID0gKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJy4uLy4uLy4uL3J1c3RmbXQudG9tbCcpXG4vLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbi8vIGJpbi9ydW4tYm91bmRlZC50cywgc28gYSBtb3VudCwgZW52LCBvciBsaW1pdCBjaGFuZ2UgaXMgbWFkZSBvbmNlIHRoZXJlIChjaGVja2VkIGJ5IHJ1bi1ib3VuZGVkLnRlc3QudHMpLlxuY29uc3QgeyBjcmVhdGVSdW5Cb3VuZGVkIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9ydW4tYm91bmRlZC50cycpKVxuY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbmNvbnN0IHsgbWtkdGVtcFN5bmMsIG1rZGlyU3luYywgd3JpdGVGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmZzJylcbmNvbnN0IHsgaG9tZWRpciB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOm9zJylcbmNvbnN0IHsgam9pbiwgcmVzb2x2ZSB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKVxuY29uc3Qgc2NoZW1lID0gcHJvY2Vzcy5lbnYudXNhZ2Vfc2NoZW1lID8/ICdkYXJrJ1xuY29uc3QgZml4dHVyZSA9IHByb2Nlc3MuZW52LnVzYWdlX2ZpeHR1cmUgPz8gJ2Jhc2ljJ1xuaWYgKHNjaGVtZSAhPT0gJ2RhcmsnICYmIHNjaGVtZSAhPT0gJ2xpZ2h0JykgeyB0aHJvdyBuZXcgRXJyb3IoJ3NjaGVtZSBtdXN0IGJlIGRhcmsgb3IgbGlnaHQnKSB9XG5pZiAoIVsnYmFzaWMnLCAnc2Nyb2xsJywgJ3N5bnRheCcsICdhbm5vdGF0aW9ucyddLmluY2x1ZGVzKGZpeHR1cmUpKSB7IHRocm93IG5ldyBFcnJvcignZml4dHVyZSBtdXN0IGJlIGJhc2ljLCBzY3JvbGwsIHN5bnRheCwgb3IgYW5ub3RhdGlvbnMnKSB9XG5hd2FpdCBydW5DYXJnbyh7IGFyZ3M6IFsnYnVpbGQnLCAnLS1iaW4nLCAnbW9ub2Nocm9tYXRpYy1pZGUnXSB9KVxuY29uc3Qgc2NyYXRjaCA9IG1rZHRlbXBTeW5jKGpvaW4oaG9tZWRpcigpLCAndGVtcCcsICdhZ2VudCcsICdtb25vY2hyb21hdGljLWlkZS1uYXRpdmUtJykpXG5mb3IgKGNvbnN0IG5hbWUgb2YgWydjb25maWcnLCAnY2FjaGUnLCAnZGF0YSddKSB7IG1rZGlyU3luYyhqb2luKHNjcmF0Y2gsIG5hbWUpKSB9XG5jb25zdCBmb250Q29uZmlnID0gam9pbihzY3JhdGNoLCAnZm9udHMuY29uZicpXG53cml0ZUZpbGVTeW5jKGZvbnRDb25maWcsICc8Zm9udGNvbmZpZz48ZGlyPi91c3Ivc2hhcmUvZm9udHM8L2Rpcj48Y2FjaGVkaXIgcHJlZml4PVwieGRnXCI+Zm9udGNvbmZpZzwvY2FjaGVkaXI+PC9mb250Y29uZmlnPicpXG5jb25zdCBlbnYgPSB7XG4gIC4uLnByb2Nlc3MuZW52LFxuICBIRUxJWF9SVU5USU1FOiByZXNvbHZlKCd0YXJnZXQvZGVidWcvcnVudGltZScpLFxuICBTTElOVF9CQUNLRU5EOiAnd2luaXQnLFxuICBGT05UQ09ORklHX0ZJTEU6IGZvbnRDb25maWcsXG4gIFhER19DT05GSUdfSE9NRTogam9pbihzY3JhdGNoLCAnY29uZmlnJyksXG4gIFhER19DQUNIRV9IT01FOiBqb2luKHNjcmF0Y2gsICdjYWNoZScpLFxuICBYREdfREFUQV9IT01FOiBqb2luKHNjcmF0Y2gsICdkYXRhJyksXG59XG5mb3IgKGNvbnN0IGZhbWlseSBvZiBbJ0ludGVyIFZhcmlhYmxlJywgJ0pldEJyYWlucyBNb25vJ10pIHtcbiAgY29uc3QgZmFsbGJhY2sgPSBleGVjRmlsZVN5bmMoJ2ZjLW1hdGNoJywgWyctLWZvcm1hdCcsICcle2ZhbWlseX0nLCBmYW1pbHldLCB7IGVudiwgZW5jb2Rpbmc6ICd1dGY4JyB9KS50cmltKClcbiAgaWYgKGZhbGxiYWNrLnNwbGl0KCcsJykuaW5jbHVkZXMoZmFtaWx5KSkgeyB0aHJvdyBuZXcgRXJyb3IoJ2ZvbnQgaXNvbGF0aW9uIHN0aWxsIGV4cG9zZXMgJyArIGZhbWlseSkgfVxuICBjb25zb2xlLmVycm9yKCdTeXN0ZW0tZm9udCBpc29sYXRpb246ICcgKyBmYW1pbHkgKyAnIHJlc29sdmVzIHRvICcgKyBmYWxsYmFjaylcbn1cbmNvbnN0IHNvY2tldCA9IGpvaW4oc2NyYXRjaCwgJ2NvbnRyb2wuc29jaycpXG4vLyBJREVfTkFUSVZFX1BST0pFQ1QgYW5kIElERV9OQVRJVkVfRklMRSBvcGVuIGFuIGV4aXN0aW5nIGRpc3Bvc2FibGUgcHJvamVjdCBpbnN0ZWFkIG9mIHRoZSBnZW5lcmF0ZWQgZml4dHVyZS5cbi8vIExhbmd1YWdlIHNlcnZlcnMgcnVuIGNvbmZpbmVkIGFuZCBjYW5ub3Qgd3JpdGUgaW50byB0aGUgcHJvamVjdCB0aGV5IGFuYWx5emU7IGEgZGlyZWN0b3J5IGJlbG93IHRoZVxuLy8gcHJpdmF0ZSBhZ2VudCBzY3JhdGNoIHJvb3QgaXMgc3RpbGwgcmVxdWlyZWQsIHNvIGEgc2Vzc2lvbiBuZXZlciBwb2ludHMgcmVhbCBzZXJ2ZXJzIGF0IGEgcmVhbCBwcm9qZWN0LlxuY29uc3QgeyByZWFscGF0aFN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IHNlcCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKVxubGV0IHByb2plY3QgPSBqb2luKHNjcmF0Y2gsICdwcm9qZWN0JylcbmxldCBzb3VyY2VGaWxlID0gam9pbihwcm9qZWN0LCAnZml4dHVyZS50cycpXG5pZiAocHJvY2Vzcy5lbnYuSURFX05BVElWRV9QUk9KRUNUKSB7XG4gIHByb2plY3QgPSByZWFscGF0aFN5bmMocHJvY2Vzcy5lbnYuSURFX05BVElWRV9QUk9KRUNUKVxuICBpZiAoIXByb2plY3Quc3RhcnRzV2l0aChyZWFscGF0aFN5bmMoam9pbihob21lZGlyKCksICd0ZW1wJywgJ2FnZW50JykpICsgc2VwKSkgeyB0aHJvdyBuZXcgRXJyb3IoJ0lERV9OQVRJVkVfUFJPSkVDVCBtdXN0IGJlIGEgZGlzcG9zYWJsZSBkaXJlY3RvcnkgYmVsb3cgJyArIGpvaW4oaG9tZWRpcigpLCAndGVtcCcsICdhZ2VudCcpKSB9XG4gIHNvdXJjZUZpbGUgPSByZWFscGF0aFN5bmMocmVzb2x2ZShwcm9qZWN0LCBwcm9jZXNzLmVudi5JREVfTkFUSVZFX0ZJTEUgPz8gJycpKVxuICBpZiAoIXNvdXJjZUZpbGUuc3RhcnRzV2l0aChwcm9qZWN0ICsgc2VwKSkgeyB0aHJvdyBuZXcgRXJyb3IoJ0lERV9OQVRJVkVfRklMRSBtdXN0IG5hbWUgYSBmaWxlIGluc2lkZSBJREVfTkFUSVZFX1BST0pFQ1QnKSB9XG59IGVsc2Uge1xubWtkaXJTeW5jKHByb2plY3QpXG5jb25zdCBsaW5lcyA9IGZpeHR1cmUgPT09ICdzeW50YXgnID8gW1xuICAnY29uc3Qg54yrOiBzdHJpbmcgPSBcImNhdFwiOycsXG4gICcvLyBNaXhlZCBzb3VyY2Ugc2NyaXB0cyBrZWVwIHRoZWlyIHNoYXJlZCBiYXNlbGluZS4nLFxuICAnZnVuY3Rpb24gZGVzY3JpYmUobmFtZTogc3RyaW5nKTogc3RyaW5nIHsnLFxuICAnICByZXR1cm4gbmFtZSArIFwiIOeMq1wiOycsXG4gICd9JyxcbiAgJ2NvbnN0IGFuc3dlcjogbnVtYmVyID0gNDI7JyxcbiAgJ2NvbnN0IGFjY2VudCA9IFwiZcyBXCI7JyxcbiAgJ2Rlc2NyaWJlKOeMqyk7Jyxcbl0gOiBbJ0kgYW0gYSBiaWcgY2F0LicsICdTZWxlY3QgdGV4dCBhbmQgdXNlIHRoZSBuYXRpdmUgQ29weSBhY3Rpb24uJywgJ+eMqyBhbmQgZcyBIGFyZSBncmFwaGVtZSB0ZXN0IGNhc2VzLiddXG5pZiAoZml4dHVyZSA9PT0gJ3Njcm9sbCcpIHsgZm9yIChsZXQgaW5kZXggPSAwOyBpbmRleCA8IDIwMDsgaW5kZXgrKykgeyBsaW5lcy5wdXNoKCdMaW5lICcgKyBTdHJpbmcoaW5kZXggKyA0KSArICc6IHNtb290aCBwaXhlbCBzY3JvbGxpbmcsIOeMqyBhbmQgTGF0aW4uJykgfSB9XG4vLyBUaGUgYW5ub3RhdGlvbnMgZml4dHVyZTogaGludHMgYW5kIGRpYWdub3N0aWNzIGFyZSBpbmplY3RlZCBmcm9tIGEgZmlsZSB0aHJvdWdoIHRoZSBkZWJ1Zy1vbmx5IGluc3BlY3Rpb24gcGF0aC5cbi8vIEl0cyBmaXJzdCBsaW5lcyBob2xkIG9uZSBzY2VuZSBlYWNoOiBzZXZlcmFsIGhpbnRzIG9uIG9uZSByb3csIGhpbnRzIHRoYXQgd291bGQgdG91Y2ggb24gZnVydGhlciByb3dzLFxuLy8gYSB0YWIgYW5kIENKSyBsaW5lIHdpdGggYSBoaW50IGFuZCBhIG1lc3NhZ2UsIG9uZSBtZXNzYWdlLCBhIG1lc3NhZ2Ugb2YgZXZlcnkgc2V2ZXJpdHkgb24gb25lIGxpbmUsXG4vLyBhIGxvbmcgbWVzc2FnZSwgYSBtZXNzYWdlIHdpdGggbGluZSBicmVha3MsIGEgcmFuZ2Ugb3ZlciBzZXZlcmFsIGxpbmVzLCBhbmQgaGludHMgdG9nZXRoZXIgd2l0aCBtZXNzYWdlcy5cbi8vIEZ1cnRoZXIgbGluZXMgbWFrZSB0aGUgZmlsZSBsb25nLCB3aXRoIGhpbnRzIGFuZCBtZXNzYWdlcyBzcHJlYWQgb3ZlciBpdCBhbmQgb24gaXRzIGxhc3QgbGluZS5cbi8vIElERV9OQVRJVkVfQU5OT1RBVElPTl9ERUxBWVM9SElOVFMsRElBR05PU1RJQ1MgbWFrZXMgdGhlbSBhcnJpdmUgdGhhdCBtYW55IG1pbGxpc2Vjb25kcyBhZnRlciBzdGFydHVwLCBhbmRcbi8vIElERV9OQVRJVkVfQU5OT1RBVElPTl9SRUxPQURfREVMQVlTPUhJTlRTLERJQUdOT1NUSUNTIG1ha2VzIHRoZW0gYXJyaXZlIGFnYWluIHRoYXQgbG9uZyBhZnRlciBlYWNoIGV4dGVybmFsIHJlbG9hZC5cbmlmIChmaXh0dXJlID09PSAnYW5ub3RhdGlvbnMnKSB7XG4gIGNvbnN0IHRhYiA9IFN0cmluZy5mcm9tQ2hhckNvZGUoOSlcbiAgY29uc3QgbmV3bGluZSA9IFN0cmluZy5mcm9tQ2hhckNvZGUoMTApXG4gIGNvbnN0IGFjY2VudCA9ICdlJyArIFN0cmluZy5mcm9tQ2hhckNvZGUoMHgzMDEpXG4gIGxpbmVzLnNwbGljZSgwLCBsaW5lcy5sZW5ndGgsXG4gICAgJy8vIEhpbnRzIHN0YW5kIG9uIHJvd3MgYWJvdmUgdGhlaXIgbGluZSwgZWFjaCBhdCB0aGUgeCBvZiBpdHMgYW5jaG9yLicsXG4gICAgJ2NvbnN0IGxhYmVsID0gXCJow6lsbG8g8J+YgFwiLCBjb3VudCA9IDMsIHJhdGlvID0gMC41OycsXG4gICAgJ2NvbnN0IHRvdGFsID0gYXJlYSgyLCAzKSArIGFyZWEoY291bnQsIHJhdGlvKTsnLFxuICAgICdjb25zdCBzaXplZCA9IHJlc2l6ZShib3goMSwgMiksIDMsIDQsIDUpOycsXG4gICAgdGFiICsgJ2NvbnN0IOeMqyA9ICcgKyBhY2NlbnQgKyAnICE9PSB4OycsXG4gICAgJy8vIERpYWdub3N0aWMgbWVzc2FnZXMgc3RhbmQgb24gcm93cyBvZiB0aGVpciBvd24sIGJlbmVhdGggdGhlIGhpbnQgcm93cy4nLFxuICAgICdjb25zdCB3cm9uZzogbnVtYmVyID0gXCJub3QgYSBudW1iZXJcIjsnLFxuICAgICdjb25zdCBldmVyeSA9IFtmaXJzdCwgc2Vjb25kLCB0aGlyZCwgZm91cnRoLCBmaWZ0aF07JyxcbiAgICAnY29uc3QgbG9uZyA9IGNvbmZpZ3VyZSh7IHN0cmljdDogdHJ1ZSB9KTsnLFxuICAgICdjb25zdCBzaGFwZTogU2hhcGUgPSB7IGtpbmQ6IFwiY2lyY2xlXCIsIHJhZGl1czogXCIxXCIgfTsnLFxuICAgICdjb25zdCByYW5nZSA9IGNvbXB1dGUoJyxcbiAgICAnICBmaXJzdCwnLFxuICAgICcpOycsXG4gICAgJ2NvbnN0IG1peGVkID0gYXJlYShjb3VudCwgbGFiZWwpOycsXG4gICAgJ2Z1bmN0aW9uIGFyZWEod2lkdGg6IG51bWJlciwgaGVpZ2h0OiBudW1iZXIpOiBudW1iZXIgeycsXG4gICAgJyAgcmV0dXJuIHdpZHRoICogaGVpZ2h0OycsXG4gICAgJ30nKVxuICBjb25zdCBzY2VuZXMgPSBsaW5lcy5sZW5ndGhcbiAgY29uc3QgZmlsbGVyID0gMjIwXG4gIGZvciAobGV0IGluZGV4ID0gMDsgaW5kZXggPCBmaWxsZXI7IGluZGV4KyspIHsgbGluZXMucHVzaCgnY29uc3QgdmFsdWUnICsgU3RyaW5nKGluZGV4KSArICcgPSBhcmVhKCcgKyBTdHJpbmcoaW5kZXgpICsgJywgJyArIFN0cmluZyhpbmRleCArIDEpICsgJyk7JykgfVxuICBsaW5lcy5wdXNoKCdjb25zdCBsYXN0ID0gYXJlYSg3LCA4KTsnLCAnZXhwb3J0IGNvbnN0IGRvbmUgPSBsYXN0ICsgbWlzc2luZzsnKVxuICBjb25zdCBwb2ludHMgPSAodmFsdWUpID0+IFsuLi52YWx1ZV0ubGVuZ3RoXG4gIGNvbnN0IHN0YXJ0cyA9IFtdXG4gIGxldCB0b3RhbCA9IDBcbiAgZm9yIChjb25zdCBsaW5lIG9mIGxpbmVzKSB7IHN0YXJ0cy5wdXNoKHRvdGFsKTsgdG90YWwgKz0gcG9pbnRzKGxpbmUpICsgMSB9XG4gIGNvbnN0IG9uID0gKGxpbmUsIG5lZWRsZSwgd2l0aGluID0gMCkgPT4geyBjb25zdCBpbmRleCA9IGxpbmVzW2xpbmVdLmluZGV4T2YobmVlZGxlKTsgaWYgKGluZGV4IDwgMCkgeyB0aHJvdyBuZXcgRXJyb3IoJ2ZpeHR1cmUgbGluZSAnICsgU3RyaW5nKGxpbmUpICsgJyBsYWNrcyAnICsgbmVlZGxlKSB9IHJldHVybiBzdGFydHNbbGluZV0gKyBwb2ludHMobGluZXNbbGluZV0uc2xpY2UoMCwgaW5kZXgpKSArIHdpdGhpbiB9XG4gIGNvbnN0IGhpbnQgPSAobGluZSwgbmVlZGxlLCB3aXRoaW4sIGxhYmVsLCBraW5kKSA9PiAoeyBwb3NpdGlvbjogb24obGluZSwgbmVlZGxlLCB3aXRoaW4pLCBsYWJlbCwga2luZCB9KVxuICBjb25zdCBwcm9ibGVtID0gKGxpbmUsIG5lZWRsZSwgbGVuZ3RoLCBzZXZlcml0eSwgc291cmNlLCBjb2RlLCBtZXNzYWdlKSA9PiAoeyBzb3VyY2UsIHN0YXJ0OiBvbihsaW5lLCBuZWVkbGUpLCBlbmQ6IG9uKGxpbmUsIG5lZWRsZSwgbGVuZ3RoKSwgc2V2ZXJpdHksIGNvZGUsIG1lc3NhZ2UgfSlcbiAgY29uc3QgaGludHMgPSBbXG4gICAgaGludCgxLCAnbGFiZWwnLCA1LCAnOiBzdHJpbmcnLCAndHlwZScpLCBoaW50KDEsICdjb3VudCcsIDUsICc6IG51bWJlcicsICd0eXBlJyksIGhpbnQoMSwgJ3JhdGlvJywgNSwgJzogbnVtYmVyJywgJ3R5cGUnKSxcbiAgICBoaW50KDIsICd0b3RhbCcsIDUsICc6IG51bWJlcicsICd0eXBlJyksIGhpbnQoMiwgJzIsJywgMCwgJ3dpZHRoOicsICdwYXJhbWV0ZXInKSwgaGludCgyLCAnMyknLCAwLCAnaGVpZ2h0OicsICdwYXJhbWV0ZXInKSxcbiAgICBoaW50KDIsICdjb3VudCcsIDAsICd3aWR0aDonLCAncGFyYW1ldGVyJyksIGhpbnQoMiwgJ3JhdGlvJywgMCwgJ2hlaWdodDonLCAncGFyYW1ldGVyJyksXG4gICAgaGludCgzLCAnc2l6ZWQnLCA1LCAnOiBCb3gnLCAndHlwZScpLCBoaW50KDMsICdib3goJywgMCwgJ3NoYXBlOicsICdwYXJhbWV0ZXInKSwgaGludCgzLCAnMSwnLCAwLCAnd2lkdGg6JywgJ3BhcmFtZXRlcicpLFxuICAgIGhpbnQoMywgJzIpJywgMCwgJ2hlaWdodDonLCAncGFyYW1ldGVyJyksIGhpbnQoMywgJzMsJywgMCwgJ3NjYWxlOicsICdwYXJhbWV0ZXInKSwgaGludCgzLCAnNCwnLCAwLCAnZHg6JywgJ3BhcmFtZXRlcicpLCBoaW50KDMsICc1KScsIDAsICdkeTonLCAncGFyYW1ldGVyJyksXG4gICAgaGludCg0LCAn54yrJywgMSwgJzogYm9vbGVhbicsICd0eXBlJyksXG4gICAgaGludCgxMywgJ21peGVkJywgNSwgJzogbnVtYmVyJywgJ3R5cGUnKSwgaGludCgxMywgJ2NvdW50JywgMCwgJ3dpZHRoOicsICdwYXJhbWV0ZXInKSwgaGludCgxMywgJ2xhYmVsJywgMCwgJ2hlaWdodDonLCAncGFyYW1ldGVyJyksXG4gIF1cbiAgY29uc3QgZGlhZ25vc3RpY3MgPSBbXG4gICAgcHJvYmxlbSg0LCAn54yrJywgMSwgJ3dhcm5pbmcnLCAndHMnLCAnNjEzMycsIFwiJ+eMqycgaXMgZGVjbGFyZWQgYnV0IGl0cyB2YWx1ZSBpcyBuZXZlciByZWFkLlwiKSxcbiAgICBwcm9ibGVtKDYsICdcIm5vdCBhIG51bWJlclwiJywgMTQsICdlcnJvcicsICd0cycsICcyMzIyJywgXCJUeXBlICdzdHJpbmcnIGlzIG5vdCBhc3NpZ25hYmxlIHRvIHR5cGUgJ251bWJlcicuXCIpLFxuICAgIHByb2JsZW0oNywgJ2ZpcnN0JywgNSwgJ2Vycm9yJywgJ3RzJywgJzIzMDQnLCBcIkNhbm5vdCBmaW5kIG5hbWUgJ2ZpcnN0Jy5cIiksXG4gICAgcHJvYmxlbSg3LCAnc2Vjb25kJywgNiwgJ3dhcm5pbmcnLCAnZXNsaW50JywgJ25vLXVuZGVmJywgXCInc2Vjb25kJyBpcyBub3QgZGVmaW5lZC5cIiksXG4gICAgcHJvYmxlbSg3LCAndGhpcmQnLCA1LCAnaW5mb3JtYXRpb24nLCAndHMnLCAnODAwMDEnLCAnRmlsZSBpcyBhIENvbW1vbkpTIG1vZHVsZTsgaXQgbWF5IGJlIGNvbnZlcnRlZCB0byBhbiBFUyBtb2R1bGUuJyksXG4gICAgcHJvYmxlbSg3LCAnZm91cnRoJywgNiwgJ2hpbnQnLCAndHMnLCAnNjM4NScsIFwiJ2ZvdXJ0aCcgaXMgZGVwcmVjYXRlZC5cIiksXG4gICAgcHJvYmxlbSg3LCAnZmlmdGgnLCA1LCB1bmRlZmluZWQsICdsaW50JywgdW5kZWZpbmVkLCAnQSBzZXJ2ZXIgbWF5IGxlYXZlIHRoZSBzZXZlcml0eSBvdXQ7IHN1Y2ggYSBwcm9ibGVtIGlzIHNob3duIGFzIGEgd2FybmluZy4nKSxcbiAgICBwcm9ibGVtKDgsICd7IHN0cmljdDogdHJ1ZSB9JywgMTYsICd3YXJuaW5nJywgJ3RzJywgJzIzNDUnLCBcIkFyZ3VtZW50IG9mIHR5cGUgJ3sgc3RyaWN0OiBib29sZWFuOyB9JyBpcyBub3QgYXNzaWduYWJsZSB0byBwYXJhbWV0ZXIgb2YgdHlwZSAnT3B0aW9ucycsIGJlY2F1c2UgdGhlIHByb3BlcnR5ICd0YXJnZXQnIGlzIG1pc3NpbmcgaW4gdHlwZSAneyBzdHJpY3Q6IGJvb2xlYW47IH0nIGJ1dCByZXF1aXJlZCBpbiB0eXBlICdPcHRpb25zJywgd2hpY2ggaXMgZGVjbGFyZWQgaW4gJ2NvbmZpZ3VyZS5kLnRzJyBhbmQgZXhwb3J0ZWQgYWdhaW4gZnJvbSB0aGUgZW50cnkgcG9pbnQgb2YgdGhlIHBhY2thZ2UuXCIpLFxuICAgIHByb2JsZW0oOSwgJ3NoYXBlJywgNSwgJ2Vycm9yJywgJ3RzJywgJzIzMjInLCBbXCJUeXBlICd7IGtpbmQ6IHN0cmluZzsgcmFkaXVzOiBzdHJpbmc7IH0nIGlzIG5vdCBhc3NpZ25hYmxlIHRvIHR5cGUgJ1NoYXBlJy5cIiwgXCIgIFR5cGVzIG9mIHByb3BlcnR5ICdyYWRpdXMnIGFyZSBpbmNvbXBhdGlibGUuXCIsIFwiICAgIFR5cGUgJ3N0cmluZycgaXMgbm90IGFzc2lnbmFibGUgdG8gdHlwZSAnbnVtYmVyJy5cIl0uam9pbihuZXdsaW5lKSksXG4gICAgeyBzb3VyY2U6ICd0cycsIHN0YXJ0OiBvbigxMCwgJ2NvbXB1dGUnKSwgZW5kOiBvbigxMiwgJyknLCAxKSwgc2V2ZXJpdHk6ICdlcnJvcicsIGNvZGU6ICcyNTU0JywgbWVzc2FnZTogJ0V4cGVjdGVkIDIgYXJndW1lbnRzLCBidXQgZ290IDEuJyB9LFxuICAgIHByb2JsZW0oMTMsICdsYWJlbCcsIDUsICdlcnJvcicsICd0cycsICcyMzQ1JywgXCJBcmd1bWVudCBvZiB0eXBlICdzdHJpbmcnIGlzIG5vdCBhc3NpZ25hYmxlIHRvIHBhcmFtZXRlciBvZiB0eXBlICdudW1iZXInLlwiKSxcbiAgICBwcm9ibGVtKDEzLCAnbWl4ZWQnLCA1LCAnaGludCcsICdlc2xpbnQnLCAnbm8tdW51c2VkLXZhcnMnLCBcIidtaXhlZCcgaXMgYXNzaWduZWQgYSB2YWx1ZSBidXQgbmV2ZXIgdXNlZC5cIiksXG4gIF1cbiAgZm9yIChsZXQgaW5kZXggPSAwOyBpbmRleCA8IGZpbGxlcjsgaW5kZXgrKykge1xuICAgIGNvbnN0IGxpbmUgPSBzY2VuZXMgKyBpbmRleFxuICAgIGNvbnN0IG5hbWUgPSA1ICsgU3RyaW5nKGluZGV4KS5sZW5ndGhcbiAgICBpZiAoaW5kZXggJSA2ID09PSAzKSB7IGhpbnRzLnB1c2goaGludChsaW5lLCAndmFsdWUnLCBuYW1lLCAnOiBudW1iZXInLCAndHlwZScpKSB9XG4gICAgaWYgKGluZGV4ICUgMTQgPT09IDUpIHsgaGludHMucHVzaChoaW50KGxpbmUsICcoJywgMSwgJ3dpZHRoOicsICdwYXJhbWV0ZXInKSwgaGludChsaW5lLCAnLCAnLCAyLCAnaGVpZ2h0OicsICdwYXJhbWV0ZXInKSkgfVxuICAgIGlmIChpbmRleCAlIDIzID09PSAxMSkgeyBkaWFnbm9zdGljcy5wdXNoKHByb2JsZW0obGluZSwgJ3ZhbHVlJywgbmFtZSwgJ2hpbnQnLCAndHMnLCAnNjEzMycsIFwiJ3ZhbHVlXCIgKyBTdHJpbmcoaW5kZXgpICsgXCInIGlzIGRlY2xhcmVkIGJ1dCBpdHMgdmFsdWUgaXMgbmV2ZXIgcmVhZC5cIikpIH1cbiAgfVxuICBjb25zdCBlbmQgPSBsaW5lcy5sZW5ndGggLSAxXG4gIGhpbnRzLnB1c2goaGludChlbmQgLSAxLCAnbGFzdCcsIDQsICc6IG51bWJlcicsICd0eXBlJyksIGhpbnQoZW5kIC0gMSwgJzcnLCAwLCAnd2lkdGg6JywgJ3BhcmFtZXRlcicpLCBoaW50KGVuZCAtIDEsICc4JywgMCwgJ2hlaWdodDonLCAncGFyYW1ldGVyJyksIGhpbnQoZW5kLCAnZG9uZScsIDQsICc6IG51bWJlcicsICd0eXBlJykpXG4gIGRpYWdub3N0aWNzLnB1c2gocHJvYmxlbShlbmQsICdtaXNzaW5nJywgNywgJ2Vycm9yJywgJ3RzJywgJzIzMDQnLCBcIkNhbm5vdCBmaW5kIG5hbWUgJ21pc3NpbmcnLlwiKSlcbiAgY29uc3QgcGFpciA9IChuYW1lKSA9PiB7XG4gICAgY29uc3QgcmF3ID0gcHJvY2Vzcy5lbnZbbmFtZV1cbiAgICBpZiAoIXJhdykgeyByZXR1cm4gdW5kZWZpbmVkIH1cbiAgICBpZiAoIS9eWzAtOV0rLFswLTldKyQvLnRlc3QocmF3KSkgeyB0aHJvdyBuZXcgRXJyb3IobmFtZSArICcgbXVzdCBiZSBISU5UUyxESUFHTk9TVElDUyBpbiBtaWxsaXNlY29uZHMnKSB9XG4gICAgY29uc3QgW2Vhcmx5LCBsYXRlXSA9IHJhdy5zcGxpdCgnLCcpLm1hcChOdW1iZXIpXG4gICAgcmV0dXJuIHsgaGludHM6IGVhcmx5LCBkaWFnbm9zdGljczogbGF0ZSB9XG4gIH1cbiAgY29uc3QgYW5ub3RhdGlvbnMgPSB7IGhpbnRzLCBkaWFnbm9zdGljcywgZGVsYXlzOiBwYWlyKCdJREVfTkFUSVZFX0FOTk9UQVRJT05fREVMQVlTJyksIHJlbG9hZF9kZWxheXM6IHBhaXIoJ0lERV9OQVRJVkVfQU5OT1RBVElPTl9SRUxPQURfREVMQVlTJykgfVxuICBjb25zdCBhbm5vdGF0aW9uRmlsZSA9IGpvaW4oc2NyYXRjaCwgJ2Fubm90YXRpb25zLmpzb24nKVxuICB3cml0ZUZpbGVTeW5jKGFubm90YXRpb25GaWxlLCBKU09OLnN0cmluZ2lmeShhbm5vdGF0aW9ucywgbnVsbCwgMikpXG4gIGVudi5JREVfSU5TUEVDVF9BTk5PVEFUSU9OUyA9IGFubm90YXRpb25GaWxlXG4gIGNvbnNvbGUuZXJyb3IoJ0lERV9JTlNQRUNUX0FOTk9UQVRJT05TPScgKyBhbm5vdGF0aW9uRmlsZSlcbn1cbndyaXRlRmlsZVN5bmMoc291cmNlRmlsZSwgbGluZXMuam9pbihTdHJpbmcuZnJvbUNoYXJDb2RlKDEwKSkpXG59XG5jb25zb2xlLmVycm9yKCdJREVfTkFUSVZFX1NPQ0tFVD0nICsgc29ja2V0KVxuY29uc29sZS5lcnJvcignSURFX05BVElWRV9GSVhUVVJFPScgKyBzb3VyY2VGaWxlKVxuY29uc3QgeyBjb21wb3NpdG9yLCBkZW1hbmRDdXJyZW50Q29tcG9zaXRvciB9ID0gYXdhaXQgaW1wb3J0KHJlc29sdmUoJ2Jpbi9uZXN0ZWQtY29tcG9zaXRvci50cycpKVxuZGVtYW5kQ3VycmVudENvbXBvc2l0b3IoKVxuLy8gSURFX05BVElWRV9TSVpFIHN0YXJ0cyB0aGUgbmVzdGVkIHNjcmVlbiBhdCBhbm90aGVyIHNpemU7IGEgbG9ja2VkIGhvc3Qgc2Vzc2lvbiBpZ25vcmVzIHRoZSBjb250cm9sIHNvY2tldCdzIHJlc2l6ZS5cbmNvbnN0IHNpemUgPSBwcm9jZXNzLmVudi5JREVfTkFUSVZFX1NJWkUgPz8gJzExMDB4NjYwJ1xuaWYgKCEvXlsxLTldWzAtOV0qeFsxLTldWzAtOV0qJC8udGVzdChzaXplKSkgeyB0aHJvdyBuZXcgRXJyb3IoJ0lERV9OQVRJVkVfU0laRSBtdXN0IGJlIFdJRFRIeEhFSUdIVCcpIH1cbi8vIElERV9OQVRJVkVfU0NBTEUgc3RhcnRzIHRoZSBuZXN0ZWQgb3V0cHV0IGF0IGFub3RoZXIgc2NhbGU7IHRoZSB3aW5kb3cga2VlcHMgaXRzIGxvZ2ljYWwgc2l6ZS5cbmNvbnN0IHNjYWxlID0gcHJvY2Vzcy5lbnYuSURFX05BVElWRV9TQ0FMRSA/PyAnMSdcbmlmICghL15bMC05XSsoWy5dWzAtOV0rKT8kLy50ZXN0KHNjYWxlKSkgeyB0aHJvdyBuZXcgRXJyb3IoJ0lERV9OQVRJVkVfU0NBTEUgbXVzdCBiZSBhIG51bWJlciBzdWNoIGFzIDIgb3IgMS4yNScpIH1cbi8vIC0tYWNjZXNzaWJpbGl0eSBzZXJ2ZXMgdGhlIGFjY2Vzc2liaWxpdHkgYnVzLCBzbyB0aGUgY29udHJvbCBzb2NrZXQncyBhMTF5IGNvbW1hbmQgcmVhZHMgdGhlIHdpbmRvdydzIGVsZW1lbnQgdHJlZVxuLy8gKHJvbGVzLCBuYW1lcywgc3RhdGVzLCBhbmQgc2NyZWVuIGJvdW5kcykuIEl0IGlzIG9uIGhlcmUgZm9yIHRoZSBhZ2VudCB0aGF0IGRyaXZlcyB0aGlzIHNlc3Npb24gYW5kIG9mZiBpbiB0aGVcbi8vIG1lYXN1cmluZyB0YXNrcywgd2hpY2ggcnVuIHRoZSBhcHBsaWNhdGlvbiBhcyBzaGlwcGVkLlxuZXhlY0ZpbGVTeW5jKGNvbXBvc2l0b3IsIFsnLS1zb2NrZXQnLCBzb2NrZXQsICctLXNpemUnLCBzaXplLCAnLS1zY2FsZScsIHNjYWxlLCAnLS1jb2xvci1zY2hlbWUnLCBzY2hlbWUsICctLWFjY2Vzc2liaWxpdHknLCAnLS0nLCByZXNvbHZlKCd0YXJnZXQvZGVidWcvbW9ub2Nocm9tYXRpYy1pZGUnKSwgcHJvamVjdCwgJy0tZmlsZScsIHNvdXJjZUZpbGVdLCB7IGVudiwgc3RkaW86ICdpbmhlcml0JyB9KSJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
)

# task //package/ide/app:inspect:cadence
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="inspect.cadence",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoic2NlbmFyaW8iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjp0cnVlfSx7Im5hbWUiOiJwcm9qZWN0IiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6dHJ1ZX0seyJuYW1lIjoiZmlsZSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOnRydWV9LHsibmFtZSI6InByb2ZpbGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZSwiZGVmYXVsdCI6ImRlYnVnIn0seyJuYW1lIjoic2l6ZSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlLCJkZWZhdWx0IjoiMTEwMHg2NjAifSx7Im5hbWUiOiJzdGVwcyIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlLCJkZWZhdWx0IjoiMTIwIn1dLCJlbnZpcm9ubWVudCI6eyJ1c2FnZV9wcm9maWxlIjoiZGVidWciLCJ1c2FnZV9zaXplIjoiMTEwMHg2NjAiLCJ1c2FnZV9zdGVwcyI6IjEyMCJ9fQ== WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJcblxuXG5jb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG5jb25zdCB7IGNvbnRhaW5lckJvdW5kcyB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vY29udGFpbmVyLWJvdW5kcy50cycpKVxuY29uc3QgY29udGFpbmVyTGltaXRzID0gY29udGFpbmVyQm91bmRzKClcbmNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4vLyBJREVfUkVMRUFTRT0xIHNlbGVjdHMgdGhlIFVidW50dSAyNC4wNCByZWxlYXNlIGltYWdlIHRoYXQgc2hpcHBlZCBiaW5hcmllcyBhcmUgY29tcGlsZWQgaW4gKENvbnRhaW5lcmZpbGUucmVsZWFzZSkuXG5jb25zdCByZWxlYXNlID0gcHJvY2Vzcy5lbnYuSURFX1JFTEVBU0UgPT09ICcxJ1xuY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4vLyBjb250YWluZXJJbWFnZUJ1aWxkIGJ1aWxkcyB0aGUgaW1hZ2Ugd2hlbiBpdCBpcyBtaXNzaW5nIG9yIHdhcyBidWlsdCBmcm9tIG90aGVyIGJ1aWxkIGFyZ3VtZW50cyB0aGFuIHRoZXNlICh0aGUgZGlnZXN0IHJpZGVzIG9uIHRoZSBpbWFnZSBhcyBhIGxhYmVsIGFuZCBhbHNvIGNvdmVycyB0aGUgbG9jYWwgaW1hZ2VzIGluIGJhc2VJbWFnZXMpLCBzbyBhbiBpbWFnZSBuZXZlciBvdXRsaXZlcyB0aGUgbG9jayByb3cgaXQgd2FzIGJ1aWx0IGZyb207IGZvcmNlIGJ1aWxkcyByZWdhcmRsZXNzLCBib3VuZGluZ0ZsYWdzIGxpbWl0IHRoZSBidWlsZCB3aXRob3V0IGVudGVyaW5nIHRoZSBkaWdlc3QuXG5jb25zdCBjb250YWluZXJJbWFnZUJ1aWxkID0gKHsgaW1hZ2UsIGNvbnRhaW5lcmZpbGUsIGJ1aWxkQXJndW1lbnRzLCBmb3JjZSA9IGZhbHNlLCBiYXNlSW1hZ2VzID0gW10sIGJvdW5kaW5nRmxhZ3MgPSBbXSB9KSA9PiBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi90ZXN0LWhhcm5lc3MvY29yZS1tYXRyaXgvc3JjL2Jpbi9jb250YWluZXItaW1hZ2UtYnVpbGQtaWYtaW5wdXRzLWNoYW5nZWQudHMnKSwgJy0taW1hZ2UnLCBpbWFnZSwgJy0tY29udGFpbmVyZmlsZScsIGNvbnRhaW5lcmZpbGUsIC4uLihmb3JjZSA/IFsnLS1mb3JjZSddIDogW10pLCAuLi5iYXNlSW1hZ2VzLmZsYXRNYXAoKGJhc2VJbWFnZSkgPT4gWyctLWJhc2UtaW1hZ2UnLCBiYXNlSW1hZ2VdKSwgLi4uYm91bmRpbmdGbGFncy5tYXAoKGZsYWcpID0+ICctLWJvdW5kaW5nLWZsYWc9JyArIGZsYWcpLCAnLS0nLCAuLi5idWlsZEFyZ3VtZW50c10sIHsgc3RkaW86ICdpbmhlcml0JyB9KVxuY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4vLyBUaGUgcmVwb3NpdG9yeS1yb290IGNsaXBweS50b21sIGhvbGRzIHRoZSBmbGVldC13aWRlIGRpc2FsbG93ZWQtbWV0aG9kcyBiYW4gdGhhdCBbbGludHMuY2xpcHB5XSBvbmx5IGFjdGl2YXRlcy5cbi8vIEl0IGlzIG1vdW50ZWQgcmVhZC1vbmx5IG91dHNpZGUgL3dvcmsgYW5kIG5hbWVkIGJ5IENMSVBQWV9DT05GX0RJUjogYSBtb3VudCBvdmVyIC93b3JrL2NsaXBweS50b21sIHdvdWxkIGxlYXZlIGFuXG4vLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbmNvbnN0IHJvb3RDbGlwcHlDb25maWcgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vLi4vY2xpcHB5LnRvbWwnKVxuLy8gVGhlIHJlcG9zaXRvcnktcm9vdCBydXN0Zm10LnRvbWwgZGVjaWRlcyB0aGUgbGF5b3V0IG9mIGV2ZXJ5IGNyYXRlLiBydXN0Zm10IHNlYXJjaGVzIHVwd2FyZCBmcm9tIGVhY2ggc291cmNlIGZpbGUgaW5cbi8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4vLyBsZWF2ZSBhbiBlbXB0eSBmaWxlIGluIHRoZSBwYWNrYWdlIGRpcmVjdG9yeSBvbiB0aGUgaG9zdC5cbmNvbnN0IHJvb3RSdXN0Zm10Q29uZmlnID0gKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJy4uLy4uLy4uL3J1c3RmbXQudG9tbCcpXG4vLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbi8vIGJpbi9ydW4tYm91bmRlZC50cywgc28gYSBtb3VudCwgZW52LCBvciBsaW1pdCBjaGFuZ2UgaXMgbWFkZSBvbmNlIHRoZXJlIChjaGVja2VkIGJ5IHJ1bi1ib3VuZGVkLnRlc3QudHMpLlxuY29uc3QgeyBjcmVhdGVSdW5Cb3VuZGVkIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9ydW4tYm91bmRlZC50cycpKVxuY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbmNvbnN0IHByb2ZpbGUgPSBwcm9jZXNzLmVudi51c2FnZV9wcm9maWxlID8/ICdkZWJ1ZydcbmlmIChwcm9maWxlICE9PSAnZGVidWcnICYmIHByb2ZpbGUgIT09ICdyZWxlYXNlJykgeyB0aHJvdyBuZXcgRXJyb3IoJ3Byb2ZpbGUgbXVzdCBiZSBkZWJ1ZyBvciByZWxlYXNlJykgfVxuLy8gT25seSB0aGUgYXBwbGljYXRpb24gYmluYXJ5LCBidWlsdCBhcyB0aGUgYnVpbGQ6ZGVidWcgYW5kIGJ1aWxkIHRhc2tzIGJ1aWxkIGl0LCBzbyB0aGUgZHJpdmVuIGJpbmFyeSBpcyB0aGUgc2hpcHBlZCBvbmUuXG5pZiAocHJvZmlsZSA9PT0gJ3JlbGVhc2UnKSB7XG4gIGF3YWl0IHJ1bkJvdW5kZWQoeyBhcmdzOiBbJ2VudicsICctLXVuc2V0PVNMSU5UX0VNSVRfREVCVUdfSU5GTycsICdjYXJnbycsICdidWlsZCcsICctLXJlbGVhc2UnLCAnLS1iaW4nLCAnbW9ub2Nocm9tYXRpYy1pZGUnXSB9KVxufSBlbHNlIHtcbiAgYXdhaXQgcnVuQ2FyZ28oeyBhcmdzOiBbJ2J1aWxkJywgJy0tYmluJywgJ21vbm9jaHJvbWF0aWMtaWRlJ10gfSlcbn1cbmV4ZWNGaWxlU3luYygnbm9kZScsIFsnYmluL2luc3BlY3QtY2FkZW5jZS50cyddLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSkiXQ== \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
)

# task //package/ide/app:run
# Workspace: runs shell text or a checkout executable from the workspace
adhoc_tool(
    name="run",
    runnable="//:sh",
    args=["-c", "./target/debug/monochromatic-ide"],
    execution_dependencies=[":sources", "//:gitignore", ":build.debug"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/ide/app",
        "--check",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_ACTIONS", "CI"],
    timeout=900,
    log_output=True,
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(for_own_checks=["nested-wayland-session/starting-a-program-in-a-test-rust", "speed-comparison-in-turns/core-rust", "test-harness/empty-home-rust"])
check_types(needs=[":build", ":runtime", ":notices"])
check_oxlint(needs=[":build"])
check_script("check.clippy", """
const { execFileSync } = await import('node:child_process')
const { ciJobRunsWithoutAContainer } = await import((await import('node:path')).resolve('bin/ci-job-runs-without-a-container.ts'))
// A CI job that runs this package's tasks on the machine itself runs Clippy there and skips the container image.
const host = ciJobRunsWithoutAContainer({ environment: process.env })
let runCargo = undefined
if (!host) {
  // Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
  const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
  const containerLimits = containerBounds()
  console.error(containerLimits.summary)
  // IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
  const release = process.env.IDE_RELEASE === '1'
  const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
  // containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
  const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
  containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
  // The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
  // It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
  // empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
  const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
  // The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
  // /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
  // leave an empty file in the package directory on the host.
  const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
  // The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
  // bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
  const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
  ;({ runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig }))
}
if (host) {
  // The job's cargo settings put the build folder below Cargo's home; the runtime and notices tasks wrote target files here.
  execFileSync('cargo', ['clippy', '--all-targets', '--', '--deny', 'warnings'], { stdio: 'inherit', env: { ...process.env, CARGO_BUILD_BUILD_DIR: (await import('node:path')).resolve('target') } })
} else {
  await runCargo({ args: ['clippy', '--all-targets', '--', '--deny', 'warnings'] })
}
""", needs=[":runtime", ":notices"], sees=["CI", "RUN_WITHOUT_A_CONTAINER"])
check_rustfmt()
check_script("check.inspect.no-software-renderer", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

// The inverted tree of the CPU renderer over every edge kind that reaches a compiled binary, for one release target.
// A package that is not in the build graph at all makes cargo print "nothing to print" to stderr and nothing to stdout.
// The checks run offline (--frozen); `online` is the index pass below, which uses --locked and the network instead.
// Both Linux release targets are checked on every host: `cargo tree --target` reads the lock file and the manifests of
// the crates, so the aarch64 graph can be checked on an x86_64 host and the other way round (platform-specific
// dependencies differ per target, so a renderer that only one target pulls in is still seen).
const releaseTargets = ['x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu']
const invertedTree = async (features, { online = false, target = releaseTargets[0] } = {}) => await runCargo({ args: ['tree', online ? '--locked' : '--frozen', '--edges', 'normal,dev,no-proc-macro', '--target', target, '--invert', 'i-slint-renderer-software', ...features], ...{ network: online, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] } })
// A cargo volume that is new (a CI runner, a fresh clone) holds registry index entries only for what the `fetch` task
// resolved. The slint/mcp positive control below resolves crates that no build of this package uses (async-net, for
// one), and --frozen cannot download their index entries: on a fresh volume it stopped with "no matching package named
// `async-net` found" (release workflow run 39832705367). One pass per request with the network on and --locked, which
// reads the same lock file and writes nothing, fills those entries; the checks below still run offline. Without a
// network the pass reports why it was skipped, and the checks use whatever the volume already holds.
for (const features of [['--all-features'], ['--features', 'slint/renderer-software'], ['--features', 'slint/mcp']]) {
  try { await invertedTree(features, { online: true }) } catch (error) { console.error('Index pass for ' + features.join(' ') + ' skipped: ' + String(error.message).split(String.fromCharCode(10))[0]) }
}
for (const target of releaseTargets) {
  // --all-features turns on every feature the package defines, so a feature added later that reaches the renderer is seen.
  const tree = await invertedTree(['--all-features'], { target })
  if (tree.trim() !== '') { throw new Error('Slint software renderer is linked for ' + target + ':' + String.fromCharCode(10) + tree) }
  // Positive controls: each request below must reach the renderer for this target, or the empty tree above proves
  // nothing. The second is Slint's MCP server, whose screenshots use the software renderer and which this package no
  // longer builds.
  for (const feature of ['slint/renderer-software', 'slint/mcp']) {
    if ((await invertedTree(['--features', feature], { target })).trim() === '') { throw new Error('The positive control --features ' + feature + ' did not reach the software renderer for ' + target + ', so this check cannot see it') }
  }
}
console.log('Slint software renderer is not linked into any build of this package for ' + releaseTargets.join(' and ') + '; --features slint/renderer-software and slint/mcp do reach it for each')
""", needs=[":build"], sees=["IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE", "CI"])
check("check.test", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsdGVyIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJjb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gQSBDSSBqb2IgdGhhdCBydW5zIHRoaXMgcGFja2FnZSdzIHRhc2tzIG9uIHRoZSBtYWNoaW5lIGl0c2VsZiB1c2VzIHRoZSBtYWNoaW5lJ3MgcmVsZWFzZSBidWlsZCB0aGUgd2luZG93IHRlc3Qgc3RhcnRzLCB3aXRoIHRoZSBzYW1lIGZlYXR1cmVzIGFuZCBpbiB0aGUgc2FtZSBwbGFjZS5cbmNvbnN0IHsgY2lKb2JSdW5zV2l0aG91dEFDb250YWluZXIgfSA9IGF3YWl0IGltcG9ydCgoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZSgnYmluL2NpLWpvYi1ydW5zLXdpdGhvdXQtYS1jb250YWluZXIudHMnKSlcbmNvbnN0IGhvc3QgPSBjaUpvYlJ1bnNXaXRob3V0QUNvbnRhaW5lcih7IGVudmlyb25tZW50OiBwcm9jZXNzLmVudiB9KVxuaWYgKGhvc3QpIHtcbiAgY29uc3QgeyByZWFkZGlyU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmZzJylcbiAgY29uc3QgeyByZXNvbHZlIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpXG4gIC8vIFRoZSBHVUktZ2F0ZWQgY2xpX3Byb2Nlc3MgdGVzdHMgcnVuIGluIHRlc3QuY2xpOyBrZWVwaW5nIHRoYXQgZmlsZSBvdXQgbGVhdmVzIHRoZSBzYW1lIGxpYnJhcnkgYW5kIGludGVncmF0aW9uIHRlc3RzIGFzIHRoZSBkZXYgcnVuLlxuICBjb25zdCB0ZXN0TmFtZXMgPSByZWFkZGlyU3luYygndGVzdHMnLCB7IHdpdGhGaWxlVHlwZXM6IHRydWUgfSlcbiAgICAuZmlsdGVyKGVudHJ5ID0+IGVudHJ5LmlzRmlsZSgpICYmIGVudHJ5Lm5hbWUuZW5kc1dpdGgoJy5ycycpICYmIGVudHJ5Lm5hbWUgIT09ICdjbGlfcHJvY2Vzcy5ycycpXG4gICAgLm1hcChlbnRyeSA9PiBlbnRyeS5uYW1lLnNsaWNlKDAsIC0zKSlcbiAgLy8gQSBmaWx0ZXJlZCBydW4ga2VlcHMgZ29pbmcgYWZ0ZXIgYSBmYWlsdXJlIHNvIHRoYXQgZXZlcnkgc2VsZWN0ZWQgdGVzdCByZXBvcnRzLCBhcyB0aGUgbmF0aXZlIHRhc2sgZG9lcy5cbiAgY29uc3QgZmlsdGVyID0gcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyID8gWyctLW5vLWZhaWwtZmFzdCcsICctLWZpbHRlci1leHByJywgcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyLCAnLS1uby10ZXN0cz1wYXNzJ10gOiBbXVxuICBjb25zdCBlbnYgPSB7XG4gICAgLi4ucHJvY2Vzcy5lbnYsXG4gICAgQ0FSR09fQlVJTERfQlVJTERfRElSOiByZXNvbHZlKCd0YXJnZXQnKSxcbiAgICBIRUxJWF9SVU5USU1FOiByZXNvbHZlKCd0YXJnZXQvZGVidWcvcnVudGltZScpLFxuICB9XG4gIGV4ZWNGaWxlU3luYygnY2FyZ28nLCBbXG4gICAgJ25leHRlc3QnLCAncnVuJywgJy0tcmVsZWFzZScsICctLWZlYXR1cmVzJywgJ2NwdS12dWxrYW4tZm9yLXRlc3RzJywgJy0tbGliJyxcbiAgICAuLi50ZXN0TmFtZXMuZmxhdE1hcChuYW1lID0+IFsnLS10ZXN0JywgbmFtZV0pLFxuICAgIC4uLmZpbHRlcixcbiAgXSwgeyBzdGRpbzogJ2luaGVyaXQnLCBlbnYgfSlcbiAgLy8gVGhlIHByb2dyYW0ncyBvd24gdGVzdHMga2VlcCBkZWJ1Z19hc3NlcnRpb25zLW9ubHkgc3RhdGUgYW5kIFNsaW50IGVsZW1lbnQgbmFtZXMsIHNvIHRoZXkgcnVuIGluIHRoZSB0ZXN0IHByb2ZpbGUgb24gTWVzYSdzIHByb2Nlc3Nvci1kcmF3biBWdWxrYW4gYWRhcHRlcjsgbm9uZSBuZWVkcyBhIGdyYXBoaWNzIGNhcmQuXG4gIC8vIFRoZSByZWxlYXNlIGJ1aWxkIGFib3ZlIGlzIHRoZSBvbmUgdGVzdC53YXlsYW5kIHJldXNlczsgdGhlIHRlc3QgcHJvZmlsZSdzIGRlcGVuZGVuY2llcyBkbyBub3Qgc2hhcmUgaXQuXG4gIGNvbnN0IHByb2dyYW1UZXN0RW52ID0geyAuLi5lbnYsIFNMSU5UX0VNSVRfREVCVUdfSU5GTzogJzEnIH1cbiAgLy8gTGFuZ3VhZ2UgbmF2aWdhdGlvbiB0ZXN0cyBzdGFydCB0aGUgc2NyaXB0ZWQgbGFuZ3VhZ2Ugc2VydmVyIGZyb20gYmVzaWRlIHRoZSB0ZXN0IGJpbmFyeS5cbiAgZXhlY0ZpbGVTeW5jKCdjYXJnbycsIFsnYnVpbGQnLCAnLS1mZWF0dXJlcycsICdjcHUtdnVsa2FuLWZvci10ZXN0cycsICctLWJpbicsICdpZGUtc2NyaXB0ZWQtbHNwJ10sIHsgc3RkaW86ICdpbmhlcml0JywgZW52OiBwcm9ncmFtVGVzdEVudiB9KVxuICBleGVjRmlsZVN5bmMoJ2NhcmdvJywgW1xuICAgICduZXh0ZXN0JywgJ3J1bicsICctLWZlYXR1cmVzJywgJ2NwdS12dWxrYW4tZm9yLXRlc3RzJywgJy0tYmluJywgJ21vbm9jaHJvbWF0aWMtaWRlJyxcbiAgICAuLi5maWx0ZXIsXG4gIF0sIHsgc3RkaW86ICdpbmhlcml0JywgZW52OiBwcm9ncmFtVGVzdEVudiB9KVxufSBlbHNlIHtcbiAgLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG4gIGNvbnN0IHsgY29udGFpbmVyQm91bmRzIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9jb250YWluZXItYm91bmRzLnRzJykpXG4gIGNvbnN0IGNvbnRhaW5lckxpbWl0cyA9IGNvbnRhaW5lckJvdW5kcygpXG4gIGNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4gIC8vIElERV9SRUxFQVNFPTEgc2VsZWN0cyB0aGUgVWJ1bnR1IDI0LjA0IHJlbGVhc2UgaW1hZ2UgdGhhdCBzaGlwcGVkIGJpbmFyaWVzIGFyZSBjb21waWxlZCBpbiAoQ29udGFpbmVyZmlsZS5yZWxlYXNlKS5cbiAgY29uc3QgcmVsZWFzZSA9IHByb2Nlc3MuZW52LklERV9SRUxFQVNFID09PSAnMSdcbiAgY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4gIC8vIGNvbnRhaW5lckltYWdlQnVpbGQgYnVpbGRzIHRoZSBpbWFnZSB3aGVuIGl0IGlzIG1pc3Npbmcgb3Igd2FzIGJ1aWx0IGZyb20gb3RoZXIgYnVpbGQgYXJndW1lbnRzIHRoYW4gdGhlc2UgKHRoZSBkaWdlc3QgcmlkZXMgb24gdGhlIGltYWdlIGFzIGEgbGFiZWwgYW5kIGFsc28gY292ZXJzIHRoZSBsb2NhbCBpbWFnZXMgaW4gYmFzZUltYWdlcyksIHNvIGFuIGltYWdlIG5ldmVyIG91dGxpdmVzIHRoZSBsb2NrIHJvdyBpdCB3YXMgYnVpbHQgZnJvbTsgZm9yY2UgYnVpbGRzIHJlZ2FyZGxlc3MsIGJvdW5kaW5nRmxhZ3MgbGltaXQgdGhlIGJ1aWxkIHdpdGhvdXQgZW50ZXJpbmcgdGhlIGRpZ2VzdC5cbiAgY29uc3QgY29udGFpbmVySW1hZ2VCdWlsZCA9ICh7IGltYWdlLCBjb250YWluZXJmaWxlLCBidWlsZEFyZ3VtZW50cywgZm9yY2UgPSBmYWxzZSwgYmFzZUltYWdlcyA9IFtdLCBib3VuZGluZ0ZsYWdzID0gW10gfSkgPT4gZXhlY0ZpbGVTeW5jKCdub2RlJywgW3Byb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9iaW4vY29udGFpbmVyLWltYWdlLWJ1aWxkLWlmLWlucHV0cy1jaGFuZ2VkLnRzJyksICctLWltYWdlJywgaW1hZ2UsICctLWNvbnRhaW5lcmZpbGUnLCBjb250YWluZXJmaWxlLCAuLi4oZm9yY2UgPyBbJy0tZm9yY2UnXSA6IFtdKSwgLi4uYmFzZUltYWdlcy5mbGF0TWFwKChiYXNlSW1hZ2UpID0+IFsnLS1iYXNlLWltYWdlJywgYmFzZUltYWdlXSksIC4uLmJvdW5kaW5nRmxhZ3MubWFwKChmbGFnKSA9PiAnLS1ib3VuZGluZy1mbGFnPScgKyBmbGFnKSwgJy0tJywgLi4uYnVpbGRBcmd1bWVudHNdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4gIC8vIFRoZSByZXBvc2l0b3J5LXJvb3QgY2xpcHB5LnRvbWwgaG9sZHMgdGhlIGZsZWV0LXdpZGUgZGlzYWxsb3dlZC1tZXRob2RzIGJhbiB0aGF0IFtsaW50cy5jbGlwcHldIG9ubHkgYWN0aXZhdGVzLlxuICAvLyBJdCBpcyBtb3VudGVkIHJlYWQtb25seSBvdXRzaWRlIC93b3JrIGFuZCBuYW1lZCBieSBDTElQUFlfQ09ORl9ESVI6IGEgbW91bnQgb3ZlciAvd29yay9jbGlwcHkudG9tbCB3b3VsZCBsZWF2ZSBhblxuICAvLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbiAgY29uc3Qgcm9vdENsaXBweUNvbmZpZyA9IChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi8uLi9jbGlwcHkudG9tbCcpXG4gIC8vIFRoZSByZXBvc2l0b3J5LXJvb3QgcnVzdGZtdC50b21sIGRlY2lkZXMgdGhlIGxheW91dCBvZiBldmVyeSBjcmF0ZS4gcnVzdGZtdCBzZWFyY2hlcyB1cHdhcmQgZnJvbSBlYWNoIHNvdXJjZSBmaWxlIGluXG4gIC8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4gIC8vIGxlYXZlIGFuIGVtcHR5IGZpbGUgaW4gdGhlIHBhY2thZ2UgZGlyZWN0b3J5IG9uIHRoZSBob3N0LlxuICBjb25zdCByb290UnVzdGZtdENvbmZpZyA9IChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi8uLi9ydXN0Zm10LnRvbWwnKVxuICAvLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbiAgLy8gYmluL3J1bi1ib3VuZGVkLnRzLCBzbyBhIG1vdW50LCBlbnYsIG9yIGxpbWl0IGNoYW5nZSBpcyBtYWRlIG9uY2UgdGhlcmUgKGNoZWNrZWQgYnkgcnVuLWJvdW5kZWQudGVzdC50cykuXG4gIGNvbnN0IHsgY3JlYXRlUnVuQm91bmRlZCB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vcnVuLWJvdW5kZWQudHMnKSlcbiAgY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbiAgLy8gQSBmaWx0ZXJlZCBydW4ga2VlcHMgZ29pbmcgYWZ0ZXIgYSBmYWlsdXJlIHNvIHRoYXQgZXZlcnkgc2VsZWN0ZWQgdGVzdCByZXBvcnRzLCBhcyB0aGUgbmF0aXZlIHRhc2sgZG9lcy5cbiAgY29uc3QgZmlsdGVyID0gcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyID8gWyctLW5vLWZhaWwtZmFzdCcsICctLWZpbHRlci1leHByJywgcHJvY2Vzcy5lbnYudXNhZ2VfZmlsdGVyXSA6IFtdXG4gIGF3YWl0IHJ1bkNhcmdvKHsgYXJnczogWyduZXh0ZXN0JywgJ3J1bicsICctLW5vLWRlZmF1bHQtZmVhdHVyZXMnLCAnLS1saWInLCAnLS10ZXN0cycsIC4uLmZpbHRlcl0gfSlcbn1cbiJd \"$@\"", needs=[":build", ":runtime", ":notices"])
check_script("check.test.wrap", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'wrap::'] })
await runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'wrap', '--test', 'wrap_rows', '--test', 'row_map', '--test', 'wrap_keys', '--test', 'vertical_motion'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.test.minimap", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'minimap', '--test', 'minimap_scene'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.test.fonts", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'font_features', '--test', 'inter_features', '--test', 'variable_fonts', '--no-capture'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.test.search", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'search_protocol', '--test', 'search_worker', '--test', 'search_scope', '--test', 'search_input'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.test.reader-lifecycle", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.test.open", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_open'] })
""", needs=[":build", ":runtime"], sees=["CI"], at_night=True)
check_script("check.test.cli", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--test', 'cli_args', '--test', 'cli_process'] })
""", needs=[":build", ":runtime", ":notices"], sees=["CI"], at_night=True)
check("check.test.nextest-config", "node bin/check-nextest-config.ts", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.test.bin", """
const { readdirSync } = await import('node:fs')
const { spawnSync } = await import('node:child_process')
const tests = readdirSync('bin').filter(name => name.endsWith('.test.ts')).map(name => `bin/${name}`)
if (tests.length === 0) { throw new Error('package/ide/app/bin holds no *.test.ts file, so this task would pass without testing') }
const { status } = spawnSync(process.execPath, ['--test', ...tests], { stdio: 'inherit' })
process.exit(status ?? 1)
""", needs=[":build"], sees=["CI"])
check("check.test.design", "node --test design/capture-shared.test.ts", needs=[":build"], sees=["CI"])
check_script("check.test.ignored", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'git_ignore::'] })
// The timing measurement behind the entry bound, ignored by default, prints its numbers.
await runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'git_ignore::tests::measure', '--run-ignored', 'only', '--no-capture'] })
await runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_tree', '--test', 'file_tree_validation', '--test', 'file_tree_requests', '--test', 'file_tree_ignored', '--test', 'directory_worker', '--test', 'directory_worker_ignored'] })
await runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'change_watch', 'an_ignore_rule_file'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.test.tree", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_tree', '--test', 'file_tree_validation', '--test', 'file_tree_requests', '--test', 'directory_worker'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.lint.release", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

// Code behind cfg(debug_assertions) is absent from release builds, so unused items there show only in this profile.
await runBounded({ args: ['env', '--unset=SLINT_EMIT_DEBUG_INFO', 'cargo', 'clippy', '--release', '--bin', 'monochromatic-ide', '--', '--deny', 'warnings'] })
""", needs=[":build", ":runtime", ":notices"], sees=["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "CI"], at_night=True)
check_script("check.inspect.search-runtime", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runBounded({ args: ['rg', '--version'] })
""", needs=[":build"], sees=["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "CI"], at_night=True)
check_script("check.inspect.layout-constraints", """
const { chmodSync, mkdirSync, mkdtempSync, writeFileSync } = await import('node:fs')
const { homedir } = await import('node:os')
const { join } = await import('node:path')
const { spawnSync } = await import('node:child_process')
const scratchRoot = join(homedir(), 'temp', 'agent')
mkdirSync(scratchRoot, { recursive: true, mode: 0o700 })
chmodSync(scratchRoot, 0o700)
const directory = mkdtempSync(join(homedir(), 'temp', 'agent', 'ide-layout-constraints-'))
const cases = [
  { name: 'fixed-plus-min', body: 'HorizontalLayout { Rectangle { width: 256px; min-width: 256px; } }', diagnostic: "Cannot specify both 'width' and 'min-width'" },
  { name: 'touch-fixed-plus-min', body: 'TouchArea { width: 48px; min-width: 48px; }', diagnostic: "Cannot specify both 'width' and 'min-width'" },
  { name: 'equal-min-max', body: 'HorizontalLayout { Rectangle { min-width: 256px; max-width: 256px; } }' },
  { name: 'bounded-row-touch', body: 'HorizontalLayout { Rectangle { min-width: 48px; min-height: 48px; TouchArea { width: parent.width; height: parent.height; } } }' },
]
const results = []
for (const item of cases) {
  const file = join(directory, item.name + '.slint')
  writeFileSync(file, 'export component Case inherits Window { ' + item.body + ' }')
  const result = spawnSync('slint-viewer', ['--check', file], { encoding: 'utf8' })
  if (result.error) throw result.error
  const stderr = result.stderr ?? ''
  const matches = item.diagnostic ? result.status !== 0 && stderr.includes(item.diagnostic) : result.status === 0
  if (!matches) throw new Error('Unexpected Slint result for ' + item.name + ': ' + stderr)
  results.push({ name: item.name, exit: result.status, stderr })
}
writeFileSync(join(directory, 'results.json'), JSON.stringify(results, null, 2))
console.log(JSON.stringify({ directory, results }, null, 2))
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "CI"])
check_script("check.test.find", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'find', '--test', 'find_navigation', '--test', 'find_worker', '--test', 'find_reference', '--test', 'find_paint', '--test', 'source_frame'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.test.annotations", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'row_map', '--test', 'virtual_row', '--test', 'annotation', '--test', 'annotation_frame', '--test', 'annotation_layout', '--test', 'annotation_placement', '--test', 'wrap_annotations', '--test', 'source_frame', '--no-capture'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.inspect.find-regex", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'find_reference', '--no-capture'] })
""", needs=[":build"], sees=["CI"], at_night=True)
check("check.inspect.find-reference", "node bin/inspect-find-reference.ts", needs=[":build"], sees=["CI"])
check("check.inspect.search-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXNlYXJjaC1ndWFyZHMudHMiXQ== \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.find-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWZpbmQtZ3VhcmRzLnRzIl0= \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.source-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXNvdXJjZS1ndWFyZHMudHMiXQ== \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.sidebar-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXNpZGViYXItZ3VhcmRzLnRzIl0= \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.theme-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXRoZW1lLWd1YXJkcy50cyJd \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.annotation-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWFubm90YXRpb24tZ3VhcmRzLnRzIl0= \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.ignored-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWlnbm9yZWQtZ3VhcmRzLnRzIl0= \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.watch-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LXdhdGNoLWd1YXJkcy50cyJd \"$@\"", needs=[":build"], at_night=True)
check_script("check.inspect.search-accessibility", """
const { chmodSync, mkdirSync, mkdtempSync, writeFileSync } = await import('node:fs')
const { homedir } = await import('node:os')
const { join } = await import('node:path')
const { spawnSync } = await import('node:child_process')
const scratchRoot = join(homedir(), 'temp', 'agent')
mkdirSync(scratchRoot, { recursive: true, mode: 0o700 })
chmodSync(scratchRoot, 0o700)
const directory = mkdtempSync(join(homedir(), 'temp', 'agent', 'ide-search-accessibility-'))
const version = spawnSync('slint-viewer', ['--version'], { encoding: 'utf8' })
if (version.error || version.status !== 0) throw version.error ?? new Error(version.stderr)
const results = []
for (const role of ['search', 'region', 'dialog']) {
  const path = join(directory, role + '.slint')
  writeFileSync(path, 'export component Case inherits Window { Rectangle { accessible-role: ' + role + '; } }')
  const result = spawnSync('slint-viewer', ['--check', path], { encoding: 'utf8' })
  if (result.error) throw result.error
  const expected = role === 'dialog' ? result.status !== 0 && result.stderr.includes("Unknown unqualified identifier 'dialog'") : result.status === 0
  if (!expected) throw new Error('Unexpected accessible role result: ' + role + ': ' + result.stderr)
  results.push({ role, status: result.status, stderr: result.stderr })
}
const record = { directory, version: version.stdout.trim(), results }
writeFileSync(join(directory, 'results.json'), JSON.stringify(record, null, 2))
console.log(JSON.stringify(record, null, 2))
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "CI"])
check("check.lint.slint", "slint-viewer --check ui/app.slint && slint-viewer --check ui/tree.slint && slint-viewer --check ui/search.slint && slint-viewer --check ui/find.slint && slint-viewer --check ui/query-input.slint && slint-viewer --check ui/divider.slint && slint-viewer --check ui/hover.slint && slint-viewer --check ui/references.slint", sees=["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "CI"])
check("check.test.syntax", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsdGVyIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJcblxuXG5jb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG5jb25zdCB7IGNvbnRhaW5lckJvdW5kcyB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vY29udGFpbmVyLWJvdW5kcy50cycpKVxuY29uc3QgY29udGFpbmVyTGltaXRzID0gY29udGFpbmVyQm91bmRzKClcbmNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4vLyBJREVfUkVMRUFTRT0xIHNlbGVjdHMgdGhlIFVidW50dSAyNC4wNCByZWxlYXNlIGltYWdlIHRoYXQgc2hpcHBlZCBiaW5hcmllcyBhcmUgY29tcGlsZWQgaW4gKENvbnRhaW5lcmZpbGUucmVsZWFzZSkuXG5jb25zdCByZWxlYXNlID0gcHJvY2Vzcy5lbnYuSURFX1JFTEVBU0UgPT09ICcxJ1xuY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4vLyBjb250YWluZXJJbWFnZUJ1aWxkIGJ1aWxkcyB0aGUgaW1hZ2Ugd2hlbiBpdCBpcyBtaXNzaW5nIG9yIHdhcyBidWlsdCBmcm9tIG90aGVyIGJ1aWxkIGFyZ3VtZW50cyB0aGFuIHRoZXNlICh0aGUgZGlnZXN0IHJpZGVzIG9uIHRoZSBpbWFnZSBhcyBhIGxhYmVsIGFuZCBhbHNvIGNvdmVycyB0aGUgbG9jYWwgaW1hZ2VzIGluIGJhc2VJbWFnZXMpLCBzbyBhbiBpbWFnZSBuZXZlciBvdXRsaXZlcyB0aGUgbG9jayByb3cgaXQgd2FzIGJ1aWx0IGZyb207IGZvcmNlIGJ1aWxkcyByZWdhcmRsZXNzLCBib3VuZGluZ0ZsYWdzIGxpbWl0IHRoZSBidWlsZCB3aXRob3V0IGVudGVyaW5nIHRoZSBkaWdlc3QuXG5jb25zdCBjb250YWluZXJJbWFnZUJ1aWxkID0gKHsgaW1hZ2UsIGNvbnRhaW5lcmZpbGUsIGJ1aWxkQXJndW1lbnRzLCBmb3JjZSA9IGZhbHNlLCBiYXNlSW1hZ2VzID0gW10sIGJvdW5kaW5nRmxhZ3MgPSBbXSB9KSA9PiBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi90ZXN0LWhhcm5lc3MvY29yZS1tYXRyaXgvc3JjL2Jpbi9jb250YWluZXItaW1hZ2UtYnVpbGQtaWYtaW5wdXRzLWNoYW5nZWQudHMnKSwgJy0taW1hZ2UnLCBpbWFnZSwgJy0tY29udGFpbmVyZmlsZScsIGNvbnRhaW5lcmZpbGUsIC4uLihmb3JjZSA/IFsnLS1mb3JjZSddIDogW10pLCAuLi5iYXNlSW1hZ2VzLmZsYXRNYXAoKGJhc2VJbWFnZSkgPT4gWyctLWJhc2UtaW1hZ2UnLCBiYXNlSW1hZ2VdKSwgLi4uYm91bmRpbmdGbGFncy5tYXAoKGZsYWcpID0+ICctLWJvdW5kaW5nLWZsYWc9JyArIGZsYWcpLCAnLS0nLCAuLi5idWlsZEFyZ3VtZW50c10sIHsgc3RkaW86ICdpbmhlcml0JyB9KVxuY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4vLyBUaGUgcmVwb3NpdG9yeS1yb290IGNsaXBweS50b21sIGhvbGRzIHRoZSBmbGVldC13aWRlIGRpc2FsbG93ZWQtbWV0aG9kcyBiYW4gdGhhdCBbbGludHMuY2xpcHB5XSBvbmx5IGFjdGl2YXRlcy5cbi8vIEl0IGlzIG1vdW50ZWQgcmVhZC1vbmx5IG91dHNpZGUgL3dvcmsgYW5kIG5hbWVkIGJ5IENMSVBQWV9DT05GX0RJUjogYSBtb3VudCBvdmVyIC93b3JrL2NsaXBweS50b21sIHdvdWxkIGxlYXZlIGFuXG4vLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbmNvbnN0IHJvb3RDbGlwcHlDb25maWcgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vLi4vY2xpcHB5LnRvbWwnKVxuLy8gVGhlIHJlcG9zaXRvcnktcm9vdCBydXN0Zm10LnRvbWwgZGVjaWRlcyB0aGUgbGF5b3V0IG9mIGV2ZXJ5IGNyYXRlLiBydXN0Zm10IHNlYXJjaGVzIHVwd2FyZCBmcm9tIGVhY2ggc291cmNlIGZpbGUgaW5cbi8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4vLyBsZWF2ZSBhbiBlbXB0eSBmaWxlIGluIHRoZSBwYWNrYWdlIGRpcmVjdG9yeSBvbiB0aGUgaG9zdC5cbmNvbnN0IHJvb3RSdXN0Zm10Q29uZmlnID0gKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJy4uLy4uLy4uL3J1c3RmbXQudG9tbCcpXG4vLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbi8vIGJpbi9ydW4tYm91bmRlZC50cywgc28gYSBtb3VudCwgZW52LCBvciBsaW1pdCBjaGFuZ2UgaXMgbWFkZSBvbmNlIHRoZXJlIChjaGVja2VkIGJ5IHJ1bi1ib3VuZGVkLnRlc3QudHMpLlxuY29uc3QgeyBjcmVhdGVSdW5Cb3VuZGVkIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9ydW4tYm91bmRlZC50cycpKVxuY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbmNvbnN0IGZpbHRlciA9IHByb2Nlc3MuZW52LnVzYWdlX2ZpbHRlciA/IFtwcm9jZXNzLmVudi51c2FnZV9maWx0ZXJdIDogW11cbmF3YWl0IHJ1bkNhcmdvKHsgYXJnczogWyduZXh0ZXN0JywgJ3J1bicsICctLW5vLWRlZmF1bHQtZmVhdHVyZXMnLCAnLS10ZXN0JywgJ3N5bnRheCcsICctLXRlc3QnLCAnc3ludGF4X2luamVjdGlvbicsICctLXRlc3QnLCAnc3ludGF4X2ludmVudG9yeScsICctLXRlc3QnLCAnc3ludGF4X21hcmtkb3duJywgJy0tdGVzdCcsICdzeW50YXhfbWFya2Rvd25fZmFjZXMnLCAnLS10ZXN0JywgJ3N5bnRheF9wcm92aXNpb25pbmcnLCAnLS10ZXN0JywgJ3N5bnRheF9zaGFkb3dpbmcnLCAuLi5maWx0ZXIsIC4uLihmaWx0ZXIubGVuZ3RoID8gWyctLScsICctLW5vY2FwdHVyZSddIDogW10pXSB9KSJd \"$@\"", needs=[":build", ":runtime"], at_night=True)
check("check.test.language", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZmlsdGVyIiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJcblxuXG5jb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuLy8gTm9kZSBzdHJpcHMgdGhlIHR5cGVzIG9mIHRoZSBzaGFyZWQgYm91bmQgbW9kdWxlOyB0aGUgaW1wb3J0IG5hbWVzIGFuIGFic29sdXRlIHBhdGggYmVjYXVzZSB0aGUgdGFzayBydW5zIGZyb20gLWUuXG5jb25zdCB7IGNvbnRhaW5lckJvdW5kcyB9ID0gYXdhaXQgaW1wb3J0KChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKCdiaW4vY29udGFpbmVyLWJvdW5kcy50cycpKVxuY29uc3QgY29udGFpbmVyTGltaXRzID0gY29udGFpbmVyQm91bmRzKClcbmNvbnNvbGUuZXJyb3IoY29udGFpbmVyTGltaXRzLnN1bW1hcnkpXG4vLyBJREVfUkVMRUFTRT0xIHNlbGVjdHMgdGhlIFVidW50dSAyNC4wNCByZWxlYXNlIGltYWdlIHRoYXQgc2hpcHBlZCBiaW5hcmllcyBhcmUgY29tcGlsZWQgaW4gKENvbnRhaW5lcmZpbGUucmVsZWFzZSkuXG5jb25zdCByZWxlYXNlID0gcHJvY2Vzcy5lbnYuSURFX1JFTEVBU0UgPT09ICcxJ1xuY29uc3QgaW1hZ2UgPSByZWxlYXNlID8gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL2lkZS1yZWxlYXNlJyA6ICdsb2NhbGhvc3QvbW9ub2Nocm9tYXRpYy9pZGUnXG4vLyBjb250YWluZXJJbWFnZUJ1aWxkIGJ1aWxkcyB0aGUgaW1hZ2Ugd2hlbiBpdCBpcyBtaXNzaW5nIG9yIHdhcyBidWlsdCBmcm9tIG90aGVyIGJ1aWxkIGFyZ3VtZW50cyB0aGFuIHRoZXNlICh0aGUgZGlnZXN0IHJpZGVzIG9uIHRoZSBpbWFnZSBhcyBhIGxhYmVsIGFuZCBhbHNvIGNvdmVycyB0aGUgbG9jYWwgaW1hZ2VzIGluIGJhc2VJbWFnZXMpLCBzbyBhbiBpbWFnZSBuZXZlciBvdXRsaXZlcyB0aGUgbG9jayByb3cgaXQgd2FzIGJ1aWx0IGZyb207IGZvcmNlIGJ1aWxkcyByZWdhcmRsZXNzLCBib3VuZGluZ0ZsYWdzIGxpbWl0IHRoZSBidWlsZCB3aXRob3V0IGVudGVyaW5nIHRoZSBkaWdlc3QuXG5jb25zdCBjb250YWluZXJJbWFnZUJ1aWxkID0gKHsgaW1hZ2UsIGNvbnRhaW5lcmZpbGUsIGJ1aWxkQXJndW1lbnRzLCBmb3JjZSA9IGZhbHNlLCBiYXNlSW1hZ2VzID0gW10sIGJvdW5kaW5nRmxhZ3MgPSBbXSB9KSA9PiBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi90ZXN0LWhhcm5lc3MvY29yZS1tYXRyaXgvc3JjL2Jpbi9jb250YWluZXItaW1hZ2UtYnVpbGQtaWYtaW5wdXRzLWNoYW5nZWQudHMnKSwgJy0taW1hZ2UnLCBpbWFnZSwgJy0tY29udGFpbmVyZmlsZScsIGNvbnRhaW5lcmZpbGUsIC4uLihmb3JjZSA/IFsnLS1mb3JjZSddIDogW10pLCAuLi5iYXNlSW1hZ2VzLmZsYXRNYXAoKGJhc2VJbWFnZSkgPT4gWyctLWJhc2UtaW1hZ2UnLCBiYXNlSW1hZ2VdKSwgLi4uYm91bmRpbmdGbGFncy5tYXAoKGZsYWcpID0+ICctLWJvdW5kaW5nLWZsYWc9JyArIGZsYWcpLCAnLS0nLCAuLi5idWlsZEFyZ3VtZW50c10sIHsgc3RkaW86ICdpbmhlcml0JyB9KVxuY29udGFpbmVySW1hZ2VCdWlsZCh7IGltYWdlLCBjb250YWluZXJmaWxlOiByZWxlYXNlID8gJ0NvbnRhaW5lcmZpbGUucmVsZWFzZScgOiAnQ29udGFpbmVyZmlsZScsIGJ1aWxkQXJndW1lbnRzOiBhd2FpdCAoYXdhaXQgaW1wb3J0KHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTpwYXRoJykucmVzb2x2ZSgnYmluL2ltYWdlLWJ1aWxkLWFyZ3VtZW50cy50cycpKSkuaWRlSW1hZ2VCdWlsZEFyZ3VtZW50cyh7IHJlbGVhc2UgfSksIGJvdW5kaW5nRmxhZ3M6IGNvbnRhaW5lckxpbWl0cy5pbWFnZUJ1aWxkQXJndW1lbnRzIH0pXG4vLyBUaGUgcmVwb3NpdG9yeS1yb290IGNsaXBweS50b21sIGhvbGRzIHRoZSBmbGVldC13aWRlIGRpc2FsbG93ZWQtbWV0aG9kcyBiYW4gdGhhdCBbbGludHMuY2xpcHB5XSBvbmx5IGFjdGl2YXRlcy5cbi8vIEl0IGlzIG1vdW50ZWQgcmVhZC1vbmx5IG91dHNpZGUgL3dvcmsgYW5kIG5hbWVkIGJ5IENMSVBQWV9DT05GX0RJUjogYSBtb3VudCBvdmVyIC93b3JrL2NsaXBweS50b21sIHdvdWxkIGxlYXZlIGFuXG4vLyBlbXB0eSBjbGlwcHkudG9tbCBpbiB0aGUgcGFja2FnZSBkaXJlY3Rvcnkgb24gdGhlIGhvc3QuIEhvc3QgY2xpcHB5IGZpbmRzIHRoZSBmaWxlIGluIGFuIGFuY2VzdG9yIGRpcmVjdG9yeS5cbmNvbnN0IHJvb3RDbGlwcHlDb25maWcgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vLi4vY2xpcHB5LnRvbWwnKVxuLy8gVGhlIHJlcG9zaXRvcnktcm9vdCBydXN0Zm10LnRvbWwgZGVjaWRlcyB0aGUgbGF5b3V0IG9mIGV2ZXJ5IGNyYXRlLiBydXN0Zm10IHNlYXJjaGVzIHVwd2FyZCBmcm9tIGVhY2ggc291cmNlIGZpbGUgaW5cbi8vIC93b3JrLCBzbyBpdCBpcyBtb3VudGVkIHJlYWQtb25seSBhdCAvcnVzdGZtdC50b21sLCB0aGUgc2FtZSBmaWxlIHRoZSBob3N0IHJlYWRzOyBhIG1vdW50IG92ZXIgL3dvcmsvcnVzdGZtdC50b21sIHdvdWxkXG4vLyBsZWF2ZSBhbiBlbXB0eSBmaWxlIGluIHRoZSBwYWNrYWdlIGRpcmVjdG9yeSBvbiB0aGUgaG9zdC5cbmNvbnN0IHJvb3RSdXN0Zm10Q29uZmlnID0gKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJy4uLy4uLy4uL3J1c3RmbXQudG9tbCcpXG4vLyBUaGUgYm91bmRlZCBwb2RtYW4gYXJndiwgdGhlIHJlYWQtb25seSByb290IGNsaXBweSBhbmQgcnVzdGZtdCBjb25maWdzLCBhbmQgdGhlIEdQVSBkZXZpY2UgYXJndW1lbnRzIGxpdmUgaW5cbi8vIGJpbi9ydW4tYm91bmRlZC50cywgc28gYSBtb3VudCwgZW52LCBvciBsaW1pdCBjaGFuZ2UgaXMgbWFkZSBvbmNlIHRoZXJlIChjaGVja2VkIGJ5IHJ1bi1ib3VuZGVkLnRlc3QudHMpLlxuY29uc3QgeyBjcmVhdGVSdW5Cb3VuZGVkIH0gPSBhd2FpdCBpbXBvcnQoKGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJykpLnJlc29sdmUoJ2Jpbi9ydW4tYm91bmRlZC50cycpKVxuY29uc3QgeyBydW5Cb3VuZGVkLCBydW5DYXJnbyB9ID0gY3JlYXRlUnVuQm91bmRlZCh7IGltYWdlLCBjb250YWluZXJMaW1pdHMsIHJvb3RDbGlwcHlDb25maWcsIHJvb3RSdXN0Zm10Q29uZmlnIH0pXG5cbmNvbnN0IGZpbHRlciA9IHByb2Nlc3MuZW52LnVzYWdlX2ZpbHRlciA/IFtwcm9jZXNzLmVudi51c2FnZV9maWx0ZXJdIDogW11cbmF3YWl0IHJ1bkNhcmdvKHsgYXJnczogWyduZXh0ZXN0JywgJ3J1bicsICctLW5vLWRlZmF1bHQtZmVhdHVyZXMnLCAnLS1saWInLCAnLS10ZXN0JywgJ2xhbmd1YWdlJywgLi4uZmlsdGVyXSB9KSJd \"$@\"", needs=[":build"], at_night=True)
check_script("check.inspect.language", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })
execFileSync('node', ['bin/inspect-language.ts'], { stdio: 'inherit' })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.inspect.language-lifecycle", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })
execFileSync('node', ['bin/inspect-language-lifecycle.ts'], { stdio: 'inherit' })
""", needs=[":build"], sees=["CI"], at_night=True)
check_script("check.inspect.language-confinement", """
const { execFileSync } = await import('node:child_process')
// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.
const { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))
const containerLimits = containerBounds()
console.error(containerLimits.summary)
// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).
const release = process.env.IDE_RELEASE === '1'
const image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
containerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: await (await import(process.getBuiltinModule('node:path').resolve('bin/image-build-arguments.ts'))).ideImageBuildArguments({ release }), boundingFlags: containerLimits.imageBuildArguments })
// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
// The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source file in
// /work, so it is mounted read-only at /rustfmt.toml, the same file the host reads; a mount over /work/rustfmt.toml would
// leave an empty file in the package directory on the host.
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
// The bounded podman argv, the read-only root clippy and rustfmt configs, and the GPU device arguments live in
// bin/run-bounded.ts, so a mount, env, or limit change is made once there (checked by run-bounded.test.ts).
const { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))
const { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig, rootRustfmtConfig })

await runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect', '--bin', 'ide-scripted-lsp'] })
execFileSync('node', ['bin/inspect-language-confinement.ts'], { stdio: 'inherit' })
""", needs=[":build"], sees=["CI"], at_night=True)
check("check.inspect.language-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWxhbmd1YWdlLWd1YXJkcy50cyJd \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.language-lifecycle-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWxhbmd1YWdlLWxpZmVjeWNsZS1ndWFyZHMudHMiXQ== \"$@\"", needs=[":build"], at_night=True)
check("check.inspect.language-navigation-guards", "node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2FjaGUiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoiY2FyZ28iLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjpmYWxzZX0seyJuYW1lIjoib25seSIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgImJpbi9pbnNwZWN0LWxhbmd1YWdlLW5hdmlnYXRpb24tZ3VhcmRzLnRzIl0= \"$@\"", needs=[":build"], at_night=True)
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
