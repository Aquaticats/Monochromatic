# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/ide/app:image
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="image",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\nconst { execFileSync } = await import('node:child_process')\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image: 'localhost/monochromatic/ide', containerfile: 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: ['localhost/monochromatic/terminal'], force: true })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:image:release
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="image.release",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\nconst { execFileSync } = await import('node:child_process')\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image: 'localhost/monochromatic/ide-release', containerfile: 'Containerfile.release', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: ['localhost/monochromatic/terminal-release'], force: true })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "GITHUB_TOKEN", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/ide/app:fetch
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="fetch",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['fetch'], ...{ network: true } })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:runtime
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="runtime",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nconst { existsSync, mkdirSync, readFileSync, readdirSync } = await import('node:fs')\nconst { dirname, join, resolve } = await import('node:path')\n// Callers that depend on this task can start together (build and test, or two sessions in one tree). The helper module\n// holds the lock that serializes them and the publishing functions that stage each file under a name of its own, skip\n// a file that is already current, and rename into place (bin/runtime-publish.ts, tested in runtime-publish.test.ts).\nconst { publishBytes, publishFile, publishTree, removeStaging, withExclusiveLock } = await import(resolve('bin/runtime-publish.ts'))\nconst revision = 'ba40e547426b0f9896c8bdc699a4ab11f2b37dbc'\n// REUSE-layout sources keep license texts in LICENSES/ and the copyright line only in source headers.\n// Accept them only when every header names one license whose text is present; otherwise the notice is missing.\nconst reuseHeaders = (sourceRoot, name) => {\n  const texts = existsSync(join(sourceRoot, 'LICENSES')) ? readdirSync(join(sourceRoot, 'LICENSES')) : []\n  const lines = ['grammar.js', 'src/scanner.c', 'src/scanner.cc', 'src/parser.c'].filter(file => existsSync(join(sourceRoot, file)))\n    .flatMap(file => readFileSync(join(sourceRoot, file), 'utf8').split(String.fromCharCode(10), 8).filter(line => /Copyright|SPDX-License-Identifier/.test(line)).map(line => file + ': ' + line))\n  const declared = lines.filter(line => line.includes('SPDX-License-Identifier'))\n  const covered = declared.every(line => texts.includes((line.match(/SPDX-License-Identifier: *([A-Za-z0-9.+-]+) *$/)?.[1] ?? '') + '.txt'))\n  if (!lines.some(line => line.includes('Copyright')) || !declared.length || !covered) throw new Error('Missing grammar license notices for ' + name)\n  return lines.join(String.fromCharCode(10)) + String.fromCharCode(10)\n}\nconst metadata = JSON.parse(await runCargo({ args: ['metadata', '--format-version', '1'], ...{ network: true, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], maxBuffer: 16 * 1024 * 1024 } }))\nconst loader = metadata.packages.find(item => item.name === 'helix-loader')\nif (!loader?.source?.endsWith('#' + revision)) throw new Error('Cargo did not resolve the pinned helix-loader revision')\nconst source = join(dirname(dirname(loader.manifest_path)), 'runtime')\nmkdirSync('target', { recursive: true })\n// Everything below writes shared state: the ide-runtime binary, the private fetch and build directory\n// target/runtime-config (git checkouts and compiled grammars), and target/<profile>/runtime. One caller at a time does\n// it; the next one finds the grammars built and publishes nothing that is already current. The kernel releases the lock\n// when its holder ends in any way, so a killed run leaves none behind.\nawait withExclusiveLock({ lockFile: 'target/runtime.lock', work: async () => {\n  await runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-runtime'] })\n  const privateEnvironment = ['env', '--unset=CARGO_MANIFEST_DIR', 'XDG_CONFIG_HOME=/work/target/runtime-config', 'XDG_CACHE_HOME=/work/target/runtime-cache', 'XDG_DATA_HOME=/work/target/runtime-data']\n  await runBounded({ args: [...privateEnvironment, '/work/target/debug/ide-runtime', 'fetch', source], ...{ network: true } })\n  await runBounded({ args: [...privateEnvironment, '/work/target/debug/ide-runtime', 'build', source] })\n  const built = 'target/runtime-config/helix/runtime'\n  const grammars = readdirSync(join(built, 'grammars'), { withFileTypes: true }).filter(entry => entry.isFile() && entry.name.endsWith('.so'))\n  const selected = JSON.parse(readFileSync(join(built, 'selected-grammars.json'), 'utf8'))\n  if (grammars.length !== selected.length || !selected.every(name => grammars.some(entry => entry.name === name + '.so'))) {\n    throw new Error('Built grammar files do not match the selected runtime inventory')\n  }\n  for (const profile of ['debug', 'release']) {\n    const destination = join('target', profile, 'runtime')\n    mkdirSync(join(destination, 'grammars'), { recursive: true })\n    // The build script reads manifest.json and then every file it lists, and embeds every file below queries and\n    // licenses. A reader must see the previous or the new version of each file and never a half-written one, so each\n    // file goes through a staging name of its own, and the manifest, which makes the directory valid, is written last.\n    await removeStaging({ root: destination })\n    await publishTree({ source: join(built, 'queries'), destination: join(destination, 'queries') })\n    await publishFile({ source: join(built, 'Helix-LICENSE'), output: join(destination, 'Helix-LICENSE') })\n    for (const grammar of grammars) {\n      await publishFile({ source: join(built, 'grammars', grammar.name), output: join(destination, 'grammars', grammar.name) })\n      const name = grammar.name.slice(0, -3)\n      const sourceRoot = join(built, 'grammars', 'sources', name)\n      const notices = readdirSync(sourceRoot).filter(file => /^(?:licen[cs]e|copying|notice|authors)(?:[._-]|$)/i.test(file))\n      const headers = notices.length ? '' : reuseHeaders(sourceRoot, name)\n      const licenseDirectory = join(destination, 'licenses', name)\n      mkdirSync(licenseDirectory, { recursive: true })\n      if (headers) {\n        await publishBytes({ output: join(licenseDirectory, 'REUSE-headers.txt'), bytes: Buffer.from(headers) })\n        notices.push('LICENSES')\n      }\n      for (const notice of notices) await publishTree({ source: join(sourceRoot, notice), destination: join(licenseDirectory, notice) })\n    }\n    const manifest = JSON.stringify({ helixRevision: revision, grammars: grammars.map(entry => entry.name) }, null, 2)\n    await publishBytes({ output: join(destination, 'manifest.json'), bytes: Buffer.from(manifest) })\n  }\n} })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:notices
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="notices",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nconst { createHash } = await import('node:crypto')\nconst { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } = await import('node:fs')\nconst output = 'target/crate-licenses.json'\nconst stamp = 'target/crate-licenses.inputs'\n// cargo-about is installed in the build image (Containerfile); an image built before 2026-10-06 lacks it.\nlet version = ''\ntry {\n  version = (await runBounded({ args: ['cargo-about', '--version'], ...{ encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] } })).trim()\n} catch (error) {\n  version = 'none (' + String(error.message).split(String.fromCharCode(10))[0] + ')'\n}\n// The image installs the cargo-about version the repository lock records (Containerfile, build argument\n// CARGO_ABOUT_VERSION; `chromapm.lock.json`), so a lock update leaves an older image stale and this check names the\n// rebuild.\nconst lockedVersion = execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim().replace('CARGO_ABOUT_VERSION=', 'cargo-about ')\nif (version !== lockedVersion) {\n  throw new Error('The build image has ' + version + ', but the repository lock records ' + lockedVersion + '. Rebuild the image with pants --no-pantsd export-codegen //package/ide/app:image, which installs it, then run this task again.')\n}\n// The list depends only on these inputs, and one run takes about a minute, so an unchanged list is kept.\nconst inputs = createHash('sha256')\nfor (const file of ['Cargo.lock', 'Cargo.toml', 'about.toml', 'about.json.hbs']) inputs.update(file + String.fromCharCode(0)).update(readFileSync(file)).update(String.fromCharCode(0))\ninputs.update(version)\nconst digest = inputs.digest('hex')\nif (existsSync(output) && existsSync(stamp) && readFileSync(stamp, 'utf8').trim() === digest) {\n  console.log(output + ' is current for these inputs')\n} else {\n  mkdirSync('target', { recursive: true })\n  rmSync(output + '.new', { force: true })\n  // --frozen: the locked graph, crate sources from the ide-cargo volume (the fetch task fills it), and no network.\n  // --fail: a crate whose license cannot be determined or is not accepted by about.toml stops the task.\n  await runBounded({ args: ['cargo-about', '--color', 'never', 'generate', '--frozen', '--fail', '--config', 'about.toml', '--output-file', output + '.new', 'about.json.hbs'] })\n  const list = JSON.parse(readFileSync(output + '.new', 'utf8'))\n  if (!Array.isArray(list.licenses) || list.licenses.length === 0) throw new Error('cargo-about wrote no license text to ' + output + '.new')\n  renameSync(output + '.new', output)\n  writeFileSync(stamp, digest + String.fromCharCode(10))\n  console.log('Wrote ' + output + ': ' + list.licenses.length + ' license texts for ' + new Set(list.licenses.flatMap(item => item.crates.map(used => used.name + ' ' + used.version))).size + ' crates')\n}"],
    execution_dependencies=[":sources", "//:gitignore", ":fetch"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:linked-crates
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="linked-crates",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nconst { writeFileSync } = await import('node:fs')\n// cargo tree --edges normal,no-proc-macro follows what is compiled into the binary for its one target: the target the\n// build container compiles for natively (the container runs the host's architecture, so an arm64 runner builds\n// aarch64-unknown-linux-gnu and every other host builds x86_64-unknown-linux-gnu).\nconst hostTarget = process.arch === 'arm64' ? 'aarch64-unknown-linux-gnu' : 'x86_64-unknown-linux-gnu'\nconsole.error('Linked crates for ' + hostTarget)\nconst tree = await runCargo({ args: ['tree', '--frozen', '--edges', 'normal,no-proc-macro', '--target', hostTarget, '--prefix', 'none', '--format', '{p}'], ...{ encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], maxBuffer: 16 * 1024 * 1024 } })\nconst crates = [...new Set(tree.split(String.fromCharCode(10)).filter(Boolean).map(line => line.replace(/ [(][*][)]$/, '').replace(/ [(].*[)]$/, '').replace(' v', ' ')))].sort()\nwriteFileSync('target/linked-crates.txt', crates.join(String.fromCharCode(10)) + String.fromCharCode(10))\nconsole.log('Wrote target/linked-crates.txt: ' + crates.length + ' crates, the package itself included')"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:no-software-renderer
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.no-software-renderer",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\n// The inverted tree of the CPU renderer over every edge kind that reaches a compiled binary, for one release target.\n// A package that is not in the build graph at all makes cargo print \"nothing to print\" to stderr and nothing to stdout.\n// The checks run offline (--frozen); `online` is the index pass below, which uses --locked and the network instead.\n// Both Linux release targets are checked on every host: `cargo tree --target` reads the lock file and the manifests of\n// the crates, so the aarch64 graph can be checked on an x86_64 host and the other way round (platform-specific\n// dependencies differ per target, so a renderer that only one target pulls in is still seen).\nconst releaseTargets = ['x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu']\nconst invertedTree = async (features, { online = false, target = releaseTargets[0] } = {}) => await runCargo({ args: ['tree', online ? '--locked' : '--frozen', '--edges', 'normal,dev,no-proc-macro', '--target', target, '--invert', 'i-slint-renderer-software', ...features], ...{ network: online, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] } })\n// A cargo volume that is new (a CI runner, a fresh clone) holds registry index entries only for what the `fetch` task\n// resolved. The slint/mcp positive control below resolves crates that no build of this package uses (async-net, for\n// one), and --frozen cannot download their index entries: on a fresh volume it stopped with \"no matching package named\n// `async-net` found\" (release workflow run 39832705367). One pass per request with the network on and --locked, which\n// reads the same lock file and writes nothing, fills those entries; the checks below still run offline. Without a\n// network the pass reports why it was skipped, and the checks use whatever the volume already holds.\nfor (const features of [['--all-features'], ['--features', 'slint/renderer-software'], ['--features', 'slint/mcp']]) {\n  try { await invertedTree(features, { online: true }) } catch (error) { console.error('Index pass for ' + features.join(' ') + ' skipped: ' + String(error.message).split(String.fromCharCode(10))[0]) }\n}\nfor (const target of releaseTargets) {\n  // --all-features turns on every feature the package defines, so a feature added later that reaches the renderer is seen.\n  const tree = await invertedTree(['--all-features'], { target })\n  if (tree.trim() !== '') { throw new Error('Slint software renderer is linked for ' + target + ':' + String.fromCharCode(10) + tree) }\n  // Positive controls: each request below must reach the renderer for this target, or the empty tree above proves\n  // nothing. The second is Slint's MCP server, whose screenshots use the software renderer and which this package no\n  // longer builds.\n  for (const feature of ['slint/renderer-software', 'slint/mcp']) {\n    if ((await invertedTree(['--features', feature], { target })).trim() === '') { throw new Error('The positive control --features ' + feature + ' did not reach the software renderer for ' + target + ', so this check cannot see it') }\n  }\n}\nconsole.log('Slint software renderer is not linked into any build of this package for ' + releaseTargets.join(' and ') + '; --features slint/renderer-software and slint/mcp do reach it for each')"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:build:debug
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build.debug",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['build'] })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\n// Only the application binary: the runtime, inspection, and scripted-server helpers are build and test tools.\n// SLINT_EMIT_DEBUG_INFO keeps element ids, which the native tests need to find elements by name; sibling release builds do not set it.\n// The earlier fixed 2 GiB and 2 CPU bound was enough: measured on 2026-10-05, a build from an empty release directory\n// peaked at 1,116 MiB of anonymous memory with no out-of-memory kill and took 15 to 19 minutes on a loaded host.\nawait runBounded({ args: ['env', '--unset=SLINT_EMIT_DEBUG_INFO', 'cargo', 'build', '--release', '--bin', 'monochromatic-ide'] })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:bundle
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="bundle",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { chmodSync, copyFileSync, existsSync, mkdirSync, renameSync, rmSync, statSync } = await import('node:fs')\nconst binary = 'target/release/monochromatic-ide'\nif (!existsSync(binary)) throw new Error('Missing ' + binary + '; run the build task')\n// The build script embedded target/release/runtime and the license texts into the binary; nothing goes beside it.\n// It is copied unstripped, so its symbol names stay in backtraces and profiles.\nmkdirSync('dist', { recursive: true })\nconst destination = 'dist/monochromatic-ide'\nconst staging = destination + '.new'\nrmSync(staging, { recursive: true, force: true })\ncopyFileSync(binary, staging)\nchmodSync(staging, 0o755)\n// Until 2026-10-06 the bundle was a directory of this name; the file replaces it.\nrmSync(destination, { recursive: true, force: true })\nrenameSync(staging, destination)\nconsole.log('Copied ' + destination + ' (' + statSync(destination).size + ' bytes)')"],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "GITHUB_TOKEN", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/ide/app:inspect:bundle
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.bundle",
    runnable="//:node",
    args=["bin/inspect-bundle.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":linked-crates"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_file=dist/monochromatic-ide", "usage_runtime=target/release/runtime", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:bundle-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.bundle-guards",
    runnable="//:node",
    args=["bin/inspect-bundle-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":linked-crates"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_file=dist/monochromatic-ide", "usage_runtime=target/release/runtime"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:run:bundle
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="run.bundle",
    runnable="//:sh",
    args=["-c", "./dist/monochromatic-ide"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\n\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\n// A filtered run keeps going after a failure so that every selected test reports, as the native task does.\nconst filter = process.env.usage_filter ? ['--no-fail-fast', '--filter-expr', process.env.usage_filter] : []\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--tests', ...filter] })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:wrap
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.wrap",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'wrap::'] })\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'wrap', '--test', 'wrap_rows', '--test', 'row_map', '--test', 'wrap_keys', '--test', 'vertical_motion'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:minimap
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.minimap",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'minimap', '--test', 'minimap_scene'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:native
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.native",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\n\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\n// Language navigation tests start the scripted language server from beside the test binary.\nawait runCargo({ args: ['build', '--bin', 'ide-scripted-lsp'] })\n// A filtered run prints what its tests print, such as measured contrast ratios, and runs every selected test.\nconst filter = process.env.usage_filter ? ['--no-capture', '--no-fail-fast', '--filter-expr', process.env.usage_filter] : []\nawait runBounded({ args: ['cargo', 'nextest', 'run', '--bin', 'monochromatic-ide', ...filter], ...{ gpu: true } })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:native:stress
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.native.stress",
    runnable="//:sh",
    args=["-c", "node bin/stress-native.ts --filter \"${usage_filter}\" --count \"${usage_count}\" --copies \"${usage_copies}\" --retries \"${usage_retries}\" --threads \"${usage_threads}\" --deadline-minutes \"${usage_deadline_minutes}\""],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_copies=4", "usage_count=20", "usage_deadline_minutes=60", "usage_retries=0", "usage_threads=2", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME", "usage_filter"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:fonts
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.fonts",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'font_features', '--test', 'inter_features', '--test', 'variable_fonts', '--no-capture'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:search
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.search",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'search_protocol', '--test', 'search_worker', '--test', 'search_scope', '--test', 'search_input'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:reader-lifecycle
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.reader-lifecycle",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:open
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.open",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_open'] })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:cli
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.cli",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--test', 'cli_args', '--test', 'cli_process'] })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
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
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:bin
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.bin",
    runnable="//:node",
    args=["--test", "bin/nested-compositor.test.ts", "bin/container-bounds.test.ts", "bin/run-bounded.test.ts", "bin/server-watch-steps.test.ts", "bin/task-scratch-root.test.ts", "bin/typescript-in-store.test.ts", "bin/cadence.test.ts", "bin/stress-native-report.test.ts", "bin/stress-native-signals.test.ts", "bin/language-log-records.test.ts", "bin/process-number-name.test.ts", "bin/credential-environment-name.test.ts", "bin/project-state-directory-name.test.ts", "bin/runtime-publish.test.ts", "bin/scan-characters.test.ts", "bin/refresh-policy-sweep.test.ts", "bin/inotify-fdinfo.test.ts", "bin/pressure-shares.test.ts", "bin/directory-snapshot-path.test.ts", "bin/strace-summary.test.ts", "bin/grammar-library-name.test.ts", "bin/hexadecimal-text.test.ts", "bin/median.test.ts", "bin/home-write-control.test.ts", "bin/nextest-run-summary.test.ts", "bin/copyright-lines.test.ts", "bin/runtime-cache-key.test.ts", "bin/png-sampled-colors.test.ts", "bin/strace-timestamp.test.ts", "bin/test-name-part.test.ts", "bin/language-confinement-probe.test.ts", "bin/confinement-probe-classification.test.ts", "bin/prepared-syntax-record.test.ts", "bin/logged-elapsed-time.test.ts", "bin/application-version-line.test.ts", "bin/language-reap-records.test.ts", "bin/crate-license-listing.test.ts", "bin/registry-crate-paths.test.ts", "bin/crate-license-sections.test.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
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
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:ignored
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.ignored",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'git_ignore::'] })\n// The timing measurement behind the entry bound, ignored by default, prints its numbers.\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', 'git_ignore::tests::measure', '--run-ignored', 'only', '--no-capture'] })\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_tree', '--test', 'file_tree_validation', '--test', 'file_tree_requests', '--test', 'file_tree_ignored', '--test', 'directory_worker', '--test', 'directory_worker_ignored'] })\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'change_watch', 'an_ignore_rule_file'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:tree
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.tree",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'file_tree', '--test', 'file_tree_validation', '--test', 'file_tree_requests', '--test', 'directory_worker'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['clippy', '--all-targets', '--', '--deny', 'warnings'] })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:release
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="lint.release",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\n// Code behind cfg(debug_assertions) is absent from release builds, so unused items there show only in this profile.\nawait runBounded({ args: ['env', '--unset=SLINT_EMIT_DEBUG_INFO', 'cargo', 'clippy', '--release', '--bin', 'monochromatic-ide', '--', '--deny', 'warnings'] })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/ide/app:inspect:search-runtime
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.search-runtime",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runBounded({ args: ['rg', '--version'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:rg"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:listview-algorithm
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="inspect.listview-algorithm",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\n\nconst { mkdtempSync, readFileSync, writeFileSync, copyFileSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join, resolve } = await import('node:path')\nconst source = readFileSync(process.env.usage_source, 'utf8')\nconst start = source.indexOf('fn update_visible_instances(')\nconst end = source.indexOf('/// Adapter implementing [`RepeaterInstanceOps`]', start)\nif (start < 0 || end < start) throw new Error('Slint virtualization function boundaries were not found')\nconst directory = mkdtempSync(join(homedir(), 'temp', 'agent', 'ide-listview-algorithm-'))\nwriteFileSync(join(directory, 'algorithm.rs'), source.slice(start, end))\ncopyFileSync(resolve('../../../doc/troubleshooting/slint-listview-random-seek-probe.rs'), join(directory, 'harness.rs'))\nconst { containerBounds } = await import(resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconst { createRunBounded } = await import(resolve('bin/run-bounded.ts'))\nconst { runBounded } = createRunBounded({ image: 'localhost/monochromatic/ide', containerLimits, rootClippyConfig: resolve('../../../clippy.toml'), workDirectory: directory })\nconsole.log('Standalone algorithm controls: ' + directory)\nawait runBounded({ args: ['rustc', '--edition=2024', '--test', 'harness.rs', '--out-dir', '/work'] })\nawait runBounded({ args: ['/work/harness', '--nocapture'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "GITHUB_TOKEN", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:layout-constraints
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.layout-constraints",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { mkdtempSync, writeFileSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { spawnSync } = await import('node:child_process')\nconst directory = mkdtempSync(join(homedir(), 'temp', 'agent', 'ide-layout-constraints-'))\nconst cases = [\n  { name: 'fixed-plus-min', body: 'HorizontalLayout { Rectangle { width: 256px; min-width: 256px; } }', diagnostic: \"Cannot specify both 'width' and 'min-width'\" },\n  { name: 'touch-fixed-plus-min', body: 'TouchArea { width: 48px; min-width: 48px; }', diagnostic: \"Cannot specify both 'width' and 'min-width'\" },\n  { name: 'equal-min-max', body: 'HorizontalLayout { Rectangle { min-width: 256px; max-width: 256px; } }' },\n  { name: 'bounded-row-touch', body: 'HorizontalLayout { Rectangle { min-width: 48px; min-height: 48px; TouchArea { width: parent.width; height: parent.height; } } }' },\n]\nconst results = []\nfor (const item of cases) {\n  const file = join(directory, item.name + '.slint')\n  writeFileSync(file, 'export component Case inherits Window { ' + item.body + ' }')\n  const result = spawnSync('slint-viewer', ['--check', file], { encoding: 'utf8' })\n  if (result.error) throw result.error\n  const stderr = result.stderr ?? ''\n  const matches = item.diagnostic ? result.status !== 0 && stderr.includes(item.diagnostic) : result.status === 0\n  if (!matches) throw new Error('Unexpected Slint result for ' + item.name + ': ' + stderr)\n  results.push({ name: item.name, exit: result.status, stderr })\n}\nwriteFileSync(join(directory, 'results.json'), JSON.stringify(results, null, 2))\nconsole.log(JSON.stringify({ directory, results }, null, 2))"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "GITHUB_TOKEN", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:find
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.find",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'find', '--test', 'find_navigation', '--test', 'find_worker', '--test', 'find_reference', '--test', 'find_paint', '--test', 'source_frame'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:annotations
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.annotations",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'row_map', '--test', 'virtual_row', '--test', 'annotation', '--test', 'annotation_frame', '--test', 'annotation_layout', '--test', 'annotation_placement', '--test', 'wrap_annotations', '--test', 'source_frame', '--no-capture'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:annotations-native
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.annotations-native",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runBounded({ args: ['cargo', 'nextest', 'run', '--bin', 'monochromatic-ide', '--no-capture', '--filter-expr', 'test(/annotation/)'], ...{ gpu: true } })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:find-regex
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.find-regex",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'find_reference', '--no-capture'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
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
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:search-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.search-guards",
    runnable="//:node",
    args=["bin/inspect-search-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:find-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.find-guards",
    runnable="//:node",
    args=["bin/inspect-find-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:source-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.source-guards",
    runnable="//:node",
    args=["bin/inspect-source-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:sidebar-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.sidebar-guards",
    runnable="//:node",
    args=["bin/inspect-sidebar-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:theme-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.theme-guards",
    runnable="//:node",
    args=["bin/inspect-theme-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:annotation-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.annotation-guards",
    runnable="//:node",
    args=["bin/inspect-annotation-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:ignored-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.ignored-guards",
    runnable="//:node",
    args=["bin/inspect-ignored-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:watch-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.watch-guards",
    runnable="//:node",
    args=["bin/inspect-watch-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:refresh-latency
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.refresh-latency",
    runnable="//:node",
    args=["bin/inspect-refresh-latency.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_filter=refresh_latency", "usage_runs=3"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:idle-cost
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.idle-cost",
    runnable="//:node",
    args=["bin/inspect-idle-cost.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_compare=10", "usage_folders=1,12,100", "usage_profile=debug", "usage_runs=3", "usage_seconds=60"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:watch-limit
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.watch-limit",
    runnable="//:node",
    args=["bin/inspect-watch-limit.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    runnable_dependencies=["//:strace"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_folders=12", "usage_limit=4", "usage_seconds=60", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:watch-scope
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.watch-scope",
    runnable="//:node",
    args=["bin/inspect-watch-scope.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_runs=3"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:server-watches
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.server-watches",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })\nexecFileSync('node', ['bin/inspect-server-watches.ts'], { stdio: 'inherit' })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:search-accessibility
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.search-accessibility",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { mkdtempSync, writeFileSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { spawnSync } = await import('node:child_process')\nconst directory = mkdtempSync(join(homedir(), 'temp', 'agent', 'ide-search-accessibility-'))\nconst version = spawnSync('slint-viewer', ['--version'], { encoding: 'utf8' })\nif (version.error || version.status !== 0) throw version.error ?? new Error(version.stderr)\nconst results = []\nfor (const role of ['search', 'region', 'dialog']) {\n  const path = join(directory, role + '.slint')\n  writeFileSync(path, 'export component Case inherits Window { Rectangle { accessible-role: ' + role + '; } }')\n  const result = spawnSync('slint-viewer', ['--check', path], { encoding: 'utf8' })\n  if (result.error) throw result.error\n  const expected = role === 'dialog' ? result.status !== 0 && result.stderr.includes(\"Unknown unqualified identifier 'dialog'\") : result.status === 0\n  if (!expected) throw new Error('Unexpected accessible role result: ' + role + ': ' + result.stderr)\n  results.push({ role, status: result.status, stderr: result.stderr })\n}\nconst record = { directory, version: version.stdout.trim(), results }\nwriteFileSync(join(directory, 'results.json'), JSON.stringify(record, null, 2))\nconsole.log(JSON.stringify(record, null, 2))"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "GITHUB_TOKEN", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "GITHUB_TOKEN", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:rustfmt
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.rustfmt",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['fmt', '--check'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:oxlint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', [])"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:buildAndLint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\n// Only the application binary: the runtime, inspection, and scripted-server helpers are build and test tools.\n// SLINT_EMIT_DEBUG_INFO keeps element ids, which the native tests need to find elements by name; sibling release builds do not set it.\n// The earlier fixed 2 GiB and 2 CPU bound was enough: measured on 2026-10-05, a build from an empty release directory\n// peaked at 1,116 MiB of anonymous memory with no out-of-memory kill and took 15 to 19 minutes on a loaded host.\nawait runBounded({ args: ['env', '--unset=SLINT_EMIT_DEBUG_INFO', 'cargo', 'build', '--release', '--bin', 'monochromatic-ide'] })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CONTAINER_LIMIT_DISK_WEIGHT", "IDE_CONTAINER_CPUS", "IDE_CONTAINER_MEMORY", "IDE_RELEASE"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])"],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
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
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:format:oxlint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.oxlint",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', ['--fix'])"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:lint
# Workspace: runs //:lint:monochromatic-lint with fixed forwarded arguments, so it reads that task from the checkout
adhoc_tool(
    name="_lint_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", "//package/ide/app:lint.clippy"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_0", "//package/ide/app:lint.rustfmt"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_2",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nconst parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'lint-monochromatic-lint', parseUsageArgs(usageArgWords())) package/ide/app"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_1"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_3",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_2", "//package/ide/app:lint.slint"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_4",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_3", "//package/ide/app:lint.oxlint"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_5",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_4", "//package/ide/app:lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:format:rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['fmt'] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:syntax
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.syntax",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\n\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nconst filter = process.env.usage_filter ? [process.env.usage_filter] : []\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--test', 'syntax', '--test', 'syntax_injection', '--test', 'syntax_inventory', '--test', 'syntax_markdown', '--test', 'syntax_markdown_faces', '--test', 'syntax_provisioning', '--test', 'syntax_shadowing', ...filter, ...(filter.length ? ['--', '--nocapture'] : [])] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:test:language
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.language",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\n\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nconst filter = process.env.usage_filter ? [process.env.usage_filter] : []\nawait runCargo({ args: ['nextest', 'run', '--no-default-features', '--lib', '--test', 'language', ...filter] })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })\nexecFileSync('node', ['bin/inspect-language.ts'], { stdio: 'inherit' })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-lifecycle
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-lifecycle",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })\nexecFileSync('node', ['bin/inspect-language-lifecycle.ts'], { stdio: 'inherit' })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-confinement
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-confinement",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect', '--bin', 'ide-scripted-lsp'] })\nexecFileSync('node', ['bin/inspect-language-confinement.ts'], { stdio: 'inherit' })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-toolchain
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-toolchain",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nawait runCargo({ args: ['build', '--no-default-features', '--bin', 'ide-language-inspect'] })\nexecFileSync('node', ['bin/inspect-language-toolchain.ts'], { stdio: 'inherit' })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-guards",
    runnable="//:node",
    args=["bin/inspect-language-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-lifecycle-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-lifecycle-guards",
    runnable="//:node",
    args=["bin/inspect-language-lifecycle-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:log-stall
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.log-stall",
    runnable="//:node",
    args=["bin/inspect-log-stall.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-reap-rate
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-reap-rate",
    runnable="//:node",
    args=["bin/inspect-language-reap-rate.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:language-navigation-guards
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.language-navigation-guards",
    runnable="//:node",
    args=["bin/inspect-language-navigation-guards.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:native
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.native",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\n\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nconst { mkdtempSync, mkdirSync, writeFileSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join, resolve } = await import('node:path')\nconst scheme = process.env.usage_scheme ?? 'dark'\nconst fixture = process.env.usage_fixture ?? 'basic'\nif (scheme !== 'dark' && scheme !== 'light') { throw new Error('scheme must be dark or light') }\nif (!['basic', 'scroll', 'syntax', 'annotations'].includes(fixture)) { throw new Error('fixture must be basic, scroll, syntax, or annotations') }\nawait runCargo({ args: ['build', '--bin', 'monochromatic-ide'] })\nconst scratch = mkdtempSync(join(homedir(), 'temp', 'agent', 'monochromatic-ide-native-'))\nfor (const name of ['config', 'cache', 'data']) { mkdirSync(join(scratch, name)) }\nconst fontConfig = join(scratch, 'fonts.conf')\nwriteFileSync(fontConfig, '<fontconfig><dir>/usr/share/fonts</dir><cachedir prefix=\"xdg\">fontconfig</cachedir></fontconfig>')\nconst env = {\n  ...process.env,\n  HELIX_RUNTIME: resolve('target/debug/runtime'),\n  SLINT_BACKEND: 'winit',\n  FONTCONFIG_FILE: fontConfig,\n  XDG_CONFIG_HOME: join(scratch, 'config'),\n  XDG_CACHE_HOME: join(scratch, 'cache'),\n  XDG_DATA_HOME: join(scratch, 'data'),\n}\nfor (const family of ['Inter Variable', 'JetBrains Mono']) {\n  const fallback = execFileSync('fc-match', ['--format', '%{family}', family], { env, encoding: 'utf8' }).trim()\n  if (fallback.split(',').includes(family)) { throw new Error('font isolation still exposes ' + family) }\n  console.error('System-font isolation: ' + family + ' resolves to ' + fallback)\n}\nconst socket = join(scratch, 'control.sock')\n// IDE_NATIVE_PROJECT and IDE_NATIVE_FILE open an existing disposable project instead of the generated fixture.\n// Language servers run confined and cannot write into the project they analyze; a directory below the\n// private agent scratch root is still required, so a session never points real servers at a real project.\nconst { realpathSync } = await import('node:fs')\nconst { sep } = await import('node:path')\nlet project = join(scratch, 'project')\nlet sourceFile = join(project, 'fixture.ts')\nif (process.env.IDE_NATIVE_PROJECT) {\n  project = realpathSync(process.env.IDE_NATIVE_PROJECT)\n  if (!project.startsWith(realpathSync(join(homedir(), 'temp', 'agent')) + sep)) { throw new Error('IDE_NATIVE_PROJECT must be a disposable directory below ' + join(homedir(), 'temp', 'agent')) }\n  sourceFile = realpathSync(resolve(project, process.env.IDE_NATIVE_FILE ?? ''))\n  if (!sourceFile.startsWith(project + sep)) { throw new Error('IDE_NATIVE_FILE must name a file inside IDE_NATIVE_PROJECT') }\n} else {\nmkdirSync(project)\nconst lines = fixture === 'syntax' ? [\n  'const 猫: string = \"cat\";',\n  '// Mixed source scripts keep their shared baseline.',\n  'function describe(name: string): string {',\n  '  return name + \" 猫\";',\n  '}',\n  'const answer: number = 42;',\n  'const accent = \"é\";',\n  'describe(猫);',\n] : ['I am a big cat.', 'Select text and use the native Copy action.', '猫 and é are grapheme test cases.']\nif (fixture === 'scroll') { for (let index = 0; index < 200; index++) { lines.push('Line ' + String(index + 4) + ': smooth pixel scrolling, 猫 and Latin.') } }\n// The annotations fixture: hints and diagnostics are injected from a file through the debug-only inspection path.\n// Its first lines hold one scene each: several hints on one row, hints that would touch on further rows,\n// a tab and CJK line with a hint and a message, one message, a message of every severity on one line,\n// a long message, a message with line breaks, a range over several lines, and hints together with messages.\n// Further lines make the file long, with hints and messages spread over it and on its last line.\n// IDE_NATIVE_ANNOTATION_DELAYS=HINTS,DIAGNOSTICS makes them arrive that many milliseconds after startup, and\n// IDE_NATIVE_ANNOTATION_RELOAD_DELAYS=HINTS,DIAGNOSTICS makes them arrive again that long after each external reload.\nif (fixture === 'annotations') {\n  const tab = String.fromCharCode(9)\n  const newline = String.fromCharCode(10)\n  const accent = 'e' + String.fromCharCode(0x301)\n  lines.splice(0, lines.length,\n    '// Hints stand on rows above their line, each at the x of its anchor.',\n    'const label = \"héllo 😀\", count = 3, ratio = 0.5;',\n    'const total = area(2, 3) + area(count, ratio);',\n    'const sized = resize(box(1, 2), 3, 4, 5);',\n    tab + 'const 猫 = ' + accent + ' !== x;',\n    '// Diagnostic messages stand on rows of their own, beneath the hint rows.',\n    'const wrong: number = \"not a number\";',\n    'const every = [first, second, third, fourth, fifth];',\n    'const long = configure({ strict: true });',\n    'const shape: Shape = { kind: \"circle\", radius: \"1\" };',\n    'const range = compute(',\n    '  first,',\n    ');',\n    'const mixed = area(count, label);',\n    'function area(width: number, height: number): number {',\n    '  return width * height;',\n    '}')\n  const scenes = lines.length\n  const filler = 220\n  for (let index = 0; index < filler; index++) { lines.push('const value' + String(index) + ' = area(' + String(index) + ', ' + String(index + 1) + ');') }\n  lines.push('const last = area(7, 8);', 'export const done = last + missing;')\n  const points = (value) => [...value].length\n  const starts = []\n  let total = 0\n  for (const line of lines) { starts.push(total); total += points(line) + 1 }\n  const on = (line, needle, within = 0) => { const index = lines[line].indexOf(needle); if (index < 0) { throw new Error('fixture line ' + String(line) + ' lacks ' + needle) } return starts[line] + points(lines[line].slice(0, index)) + within }\n  const hint = (line, needle, within, label, kind) => ({ position: on(line, needle, within), label, kind })\n  const problem = (line, needle, length, severity, source, code, message) => ({ source, start: on(line, needle), end: on(line, needle, length), severity, code, message })\n  const hints = [\n    hint(1, 'label', 5, ': string', 'type'), hint(1, 'count', 5, ': number', 'type'), hint(1, 'ratio', 5, ': number', 'type'),\n    hint(2, 'total', 5, ': number', 'type'), hint(2, '2,', 0, 'width:', 'parameter'), hint(2, '3)', 0, 'height:', 'parameter'),\n    hint(2, 'count', 0, 'width:', 'parameter'), hint(2, 'ratio', 0, 'height:', 'parameter'),\n    hint(3, 'sized', 5, ': Box', 'type'), hint(3, 'box(', 0, 'shape:', 'parameter'), hint(3, '1,', 0, 'width:', 'parameter'),\n    hint(3, '2)', 0, 'height:', 'parameter'), hint(3, '3,', 0, 'scale:', 'parameter'), hint(3, '4,', 0, 'dx:', 'parameter'), hint(3, '5)', 0, 'dy:', 'parameter'),\n    hint(4, '猫', 1, ': boolean', 'type'),\n    hint(13, 'mixed', 5, ': number', 'type'), hint(13, 'count', 0, 'width:', 'parameter'), hint(13, 'label', 0, 'height:', 'parameter'),\n  ]\n  const diagnostics = [\n    problem(4, '猫', 1, 'warning', 'ts', '6133', \"'猫' is declared but its value is never read.\"),\n    problem(6, '\"not a number\"', 14, 'error', 'ts', '2322', \"Type 'string' is not assignable to type 'number'.\"),\n    problem(7, 'first', 5, 'error', 'ts', '2304', \"Cannot find name 'first'.\"),\n    problem(7, 'second', 6, 'warning', 'eslint', 'no-undef', \"'second' is not defined.\"),\n    problem(7, 'third', 5, 'information', 'ts', '80001', 'File is a CommonJS module; it may be converted to an ES module.'),\n    problem(7, 'fourth', 6, 'hint', 'ts', '6385', \"'fourth' is deprecated.\"),\n    problem(7, 'fifth', 5, undefined, 'lint', undefined, 'A server may leave the severity out; such a problem is shown as a warning.'),\n    problem(8, '{ strict: true }', 16, 'warning', 'ts', '2345', \"Argument of type '{ strict: boolean; }' is not assignable to parameter of type 'Options', because the property 'target' is missing in type '{ strict: boolean; }' but required in type 'Options', which is declared in 'configure.d.ts' and exported again from the entry point of the package.\"),\n    problem(9, 'shape', 5, 'error', 'ts', '2322', [\"Type '{ kind: string; radius: string; }' is not assignable to type 'Shape'.\", \"  Types of property 'radius' are incompatible.\", \"    Type 'string' is not assignable to type 'number'.\"].join(newline)),\n    { source: 'ts', start: on(10, 'compute'), end: on(12, ')', 1), severity: 'error', code: '2554', message: 'Expected 2 arguments, but got 1.' },\n    problem(13, 'label', 5, 'error', 'ts', '2345', \"Argument of type 'string' is not assignable to parameter of type 'number'.\"),\n    problem(13, 'mixed', 5, 'hint', 'eslint', 'no-unused-vars', \"'mixed' is assigned a value but never used.\"),\n  ]\n  for (let index = 0; index < filler; index++) {\n    const line = scenes + index\n    const name = 5 + String(index).length\n    if (index % 6 === 3) { hints.push(hint(line, 'value', name, ': number', 'type')) }\n    if (index % 14 === 5) { hints.push(hint(line, '(', 1, 'width:', 'parameter'), hint(line, ', ', 2, 'height:', 'parameter')) }\n    if (index % 23 === 11) { diagnostics.push(problem(line, 'value', name, 'hint', 'ts', '6133', \"'value\" + String(index) + \"' is declared but its value is never read.\")) }\n  }\n  const end = lines.length - 1\n  hints.push(hint(end - 1, 'last', 4, ': number', 'type'), hint(end - 1, '7', 0, 'width:', 'parameter'), hint(end - 1, '8', 0, 'height:', 'parameter'), hint(end, 'done', 4, ': number', 'type'))\n  diagnostics.push(problem(end, 'missing', 7, 'error', 'ts', '2304', \"Cannot find name 'missing'.\"))\n  const pair = (name) => {\n    const raw = process.env[name]\n    if (!raw) { return undefined }\n    if (!/^[0-9]+,[0-9]+$/.test(raw)) { throw new Error(name + ' must be HINTS,DIAGNOSTICS in milliseconds') }\n    const [early, late] = raw.split(',').map(Number)\n    return { hints: early, diagnostics: late }\n  }\n  const annotations = { hints, diagnostics, delays: pair('IDE_NATIVE_ANNOTATION_DELAYS'), reload_delays: pair('IDE_NATIVE_ANNOTATION_RELOAD_DELAYS') }\n  const annotationFile = join(scratch, 'annotations.json')\n  writeFileSync(annotationFile, JSON.stringify(annotations, null, 2))\n  env.IDE_INSPECT_ANNOTATIONS = annotationFile\n  console.error('IDE_INSPECT_ANNOTATIONS=' + annotationFile)\n}\nwriteFileSync(sourceFile, lines.join(String.fromCharCode(10)))\n}\nconsole.error('IDE_NATIVE_SOCKET=' + socket)\nconsole.error('IDE_NATIVE_FIXTURE=' + sourceFile)\nconst { compositor, demandCurrentCompositor } = await import(resolve('bin/nested-compositor.ts'))\ndemandCurrentCompositor()\n// IDE_NATIVE_SIZE starts the nested screen at another size; a locked host session ignores the control socket's resize.\nconst size = process.env.IDE_NATIVE_SIZE ?? '1100x660'\nif (!/^[1-9][0-9]*x[1-9][0-9]*$/.test(size)) { throw new Error('IDE_NATIVE_SIZE must be WIDTHxHEIGHT') }\n// IDE_NATIVE_SCALE starts the nested output at another scale; the window keeps its logical size.\nconst scale = process.env.IDE_NATIVE_SCALE ?? '1'\nif (!/^[0-9]+([.][0-9]+)?$/.test(scale)) { throw new Error('IDE_NATIVE_SCALE must be a number such as 2 or 1.25') }\n// --accessibility serves the accessibility bus, so the control socket's a11y command reads the window's element tree\n// (roles, names, states, and screen bounds). It is on here for the agent that drives this session and off in the\n// measuring tasks, which run the application as shipped.\nexecFileSync(compositor, ['--socket', socket, '--size', size, '--scale', scale, '--color-scheme', scheme, '--accessibility', '--', resolve('target/debug/monochromatic-ide'), project, '--file', sourceFile], { env, stdio: 'inherit' })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    runnable_dependencies=["//:fc-match"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_fixture=basic", "usage_scheme=dark", "DBUS_SESSION_BUS_ADDRESS", "GITHUB_TOKEN", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:inspect:cadence
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="inspect.cadence",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\n\nconst { execFileSync } = await import('node:child_process')\n// Node strips the types of the shared bound module; the import names an absolute path because the task runs from -e.\nconst { containerBounds } = await import((await import('node:path')).resolve('bin/container-bounds.ts'))\nconst containerLimits = containerBounds()\nconsole.error(containerLimits.summary)\n// IDE_RELEASE=1 selects the Ubuntu 24.04 release image that shipped binaries are compiled in (Containerfile.release).\nconst release = process.env.IDE_RELEASE === '1'\nconst image = release ? 'localhost/monochromatic/ide-release' : 'localhost/monochromatic/ide'\n// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.\nconst containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\ncontainerImageBuild({ image, containerfile: release ? 'Containerfile.release' : 'Containerfile', buildArguments: ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-about'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()], boundingFlags: containerLimits.imageBuildArguments, baseImages: [release ? 'localhost/monochromatic/terminal-release' : 'localhost/monochromatic/terminal'] })\n// The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.\n// It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an\n// empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\n// The bounded podman argv, the read-only root clippy config, and the GPU device arguments live in bin/run-bounded.ts, so\n// a mount, env, or limit change is made once there (checked by run-bounded.test.ts).\nconst { createRunBounded } = await import((await import('node:path')).resolve('bin/run-bounded.ts'))\nconst { runBounded, runCargo } = createRunBounded({ image, containerLimits, rootClippyConfig })\n\nconst profile = process.env.usage_profile ?? 'debug'\nif (profile !== 'debug' && profile !== 'release') { throw new Error('profile must be debug or release') }\n// Only the application binary, built as the build:debug and build tasks build it, so the driven binary is the shipped one.\nif (profile === 'release') {\n  await runBounded({ args: ['env', '--unset=SLINT_EMIT_DEBUG_INFO', 'cargo', 'build', '--release', '--bin', 'monochromatic-ide'] })\n} else {\n  await runCargo({ args: ['build', '--bin', 'monochromatic-ide'] })\n}\nexecFileSync('node', ['bin/inspect-cadence.ts'], { stdio: 'inherit' })"],
    execution_dependencies=[":sources", "//:gitignore", ":runtime", ":notices"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "Containerfile", "Containerfile.release", "LICENSES/**", "README.md", "about.json.hbs", "about.toml", "asset/**", "bin/**", "build.rs", "design/**", "monochromatic-lint.prerequisites.jsonc", "pants-tasks.json", "share/**", "src/**", "tests/**", "tsconfig.json", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "usage_profile=debug", "usage_size=1100x660", "usage_steps=120"],
    timeout=900,
    log_output=True,
)

# task //package/ide/app:run
# Workspace: runs shell text or a checkout executable from the workspace
adhoc_tool(
    name="run",
    runnable="//:sh",
    args=["-c", "./target/debug/monochromatic-ide"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
