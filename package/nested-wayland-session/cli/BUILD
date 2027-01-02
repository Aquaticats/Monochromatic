# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/nested-wayland-session/cli:image
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="image",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst { resolve } = await import('node:path')\nconst baseImageArgument = execFileSync('node', [resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts'), '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\nconst rustToolchainArgument = execFileSync('node', [resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts'), '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\nconst nextestVersionArgument = execFileSync('node', [resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The build takes the same memory and CPUs as the container the image serves (podman build has no weight or process option).\nconst { imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\n// The shared image builder mounts a pacman wrapper that tries another mirror when one lacks a file, and skips the build when its inputs are unchanged.\nconst buildArguments = ['--build-arg', baseImageArgument, '--build-arg', rustToolchainArgument, '--build-arg', nextestVersionArgument]\nexecFileSync('node', [resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', 'localhost/monochromatic/nested-wayland-session', '--containerfile', 'Containerfile', ...imageBuildLimitArguments({ memory: '2g', cpus: 2 }).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:build
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="build",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\nconst { existsSync } = await import('node:fs')\nif (existsSync('target/release/.from-the-github-cache-verified') && existsSync('target/release/monochromatic-nested-wayland-session')) {\n  console.log('The nested compositor binary restored from the GitHub cache was already checked; skipping cargo build')\n  process.exit(0)\n}\nrunCargo(['build', '--release'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:build:debug
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="build.debug",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\nrunCargo(['build'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:lint
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\nrunCargo(['check'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:lint:clippy
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.clippy",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\nrunCargo(['clippy', '--release', '--all-targets', '--', '-D', 'warnings'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:format:clippy
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.clippy",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\nrunCargo(['clippy', '--fix', '--allow-dirty', '--allow-staged', '--allow-no-vcs', '--all-targets'])",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:format:rust
# The script is the one definition of both targets, so what this writes the check accepts.
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/nested-wayland-session/cli",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/nested-wayland-session/cli",
        "--check",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:test
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\nrunCargo(['nextest', 'run'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:test:all
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.all",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 1024 processes (concurrent real-Orca tests peaked at 572 tasks on 2026-12-22; 512 starved Firefox), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 1024 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\nrunCargo(['nextest', 'run', '--no-fail-fast'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:package
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="package",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\nrunCargo(['package'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:clipboard
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.clipboard",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst client = async () => {\n  const { spawn, spawnSync } = await import('node:child_process')\n  const { once } = await import('node:events')\n  const { setTimeout: wait } = await import('node:timers/promises')\n  const { default: assert } = await import('node:assert/strict')\n  assert(process.env.WAYLAND_DISPLAY)\n  assert.notEqual(process.env.WAYLAND_DISPLAY, process.argv[1])\n  assert.equal(process.env.WAYLAND_SOCKET, undefined)\n  assert.equal(process.env.DISPLAY, undefined)\n  assert.equal(process.env.XAUTHORITY, undefined)\n  const primary = spawnSync('wl-paste', ['--primary', '--list-types'], { timeout: 1000 })\n  assert.equal(primary.status, 1)\n  assert.match(primary.stderr.toString(), /does not seem to support primary selection/)\n  const fixtures = [\n    { mime: 'text/plain;charset=utf-8', bytes: Buffer.from('Nested clipboard: 猫 é') },\n    { mime: 'application/octet-stream', bytes: Buffer.from([0, 1, 127, 128, 255, 10]) },\n    { mime: 'application/octet-stream', bytes: Buffer.alloc(2 * 1024 * 1024, 0xa5), abrupt: true },\n  ]\n  for (const fixture of fixtures) {\n    const producer = spawn('wl-copy', ['--foreground', '--type', fixture.mime], { stdio: ['pipe', 'ignore', 'pipe'] })\n    const exited = once(producer, 'exit')\n    const errors = []\n    producer.stderr.on('data', chunk => errors.push(chunk))\n    const deadline = setTimeout(() => producer.kill(), 5000)\n    producer.stdin.end(fixture.bytes)\n    try {\n      let transferred = false\n      const started = performance.now()\n      for (let attempt = 0; attempt < 30 && performance.now() - started < 3000; attempt++) {\n        const result = spawnSync('wl-paste', ['--no-newline', '--type', fixture.mime], {\n          env: { ...process.env, WAYLAND_DEBUG: 'client' }, timeout: 500, maxBuffer: 4 * 1024 * 1024,\n        })\n        if (result.status === 0) {\n          assert.deepEqual(result.stdout, fixture.bytes)\n          const protocol = result.stderr.toString()\n          assert(protocol.includes('zwlr_data_control_manager_v1'))\n          assert(protocol.includes('ext_data_control_manager_v1'))\n          transferred = true\n          break\n        }\n        await wait(20)\n      }\n      assert(transferred, 'nested clipboard did not serve ' + fixture.mime)\n      if (fixture.abrupt) {\n        producer.kill('SIGKILL')\n      } else {\n        const cleared = spawnSync('wl-copy', ['--clear'], { timeout: 1000 })\n        assert.equal(cleared.status, 0)\n      }\n      const [code, signal] = await exited\n      assert.equal(code, fixture.abrupt ? null : 0, 'clipboard source must reach the expected shutdown state')\n      assert.equal(signal, fixture.abrupt ? 'SIGKILL' : null)\n      const empty = spawnSync('wl-paste', ['--list-types'], { timeout: 1000 })\n      assert.equal(empty.status, 1)\n      assert.match(empty.stderr.toString(), /Nothing is copied/)\n      assert.equal(Buffer.concat(errors).length, 0, 'clipboard source shutdown must not emit errors')\n      console.log('Nested clipboard verified: ' + fixture.mime + ', ' + fixture.bytes.length + ' bytes, ' + (fixture.abrupt ? 'abrupt owner disconnect' : 'clear and clean source exit'))\n    } finally {\n      clearTimeout(deadline)\n      if (producer.exitCode === null && producer.signalCode === null) producer.kill()\n      await exited\n    }\n  }\n}\nexecFileSync('./target/release/monochromatic-nested-wayland-session', [\n  '--headless', '--gpu', 'software', '--size', '480x320', '--', 'node', '--input-type=module', '-e',\n  'await (' + client.toString() + ')()', '--', process.env.WAYLAND_DISPLAY ?? '',\n], { stdio: 'inherit' })",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:wl-copy", "//:wl-paste"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CURRENT_DESKTOP",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_SESSION_TYPE",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:color-scheme
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.color-scheme",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn, spawnSync } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { mkdtempSync, writeFileSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { setTimeout: wait } = await import('node:timers/promises')\nconst { default: assert } = await import('node:assert/strict')\n// Runs inside the nested session as the hosted command.\nconst client = async () => {\n  const { spawn, spawnSync } = await import('node:child_process')\n  const { once } = await import('node:events')\n  const { createConnection } = await import('node:net')\n  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')\n  const { join } = await import('node:path')\n  const { createHash } = await import('node:crypto')\n  const { setTimeout: wait } = await import('node:timers/promises')\n  const { default: assert } = await import('node:assert/strict')\n  // Time for the client to draw and commit after it reports a value.\n  const settle = 400\n  const until = async (label, probe, limit = 10000) => {\n    const started = performance.now()\n    while (performance.now() - started < limit) {\n      const value = probe()\n      if (value) return value\n      await wait(25)\n    }\n    assert.fail('timed out waiting for ' + label)\n  }\n  const control = (socketPath, line) => new Promise((resolve, reject) => {\n    const socket = createConnection(socketPath)\n    let reply = ''\n    socket.on('error', reject)\n    socket.on('data', chunk => {\n      reply += chunk\n      if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n    })\n    socket.write(line + '\\n')\n  })\n  const startViewer = evidence => {\n    const scene = join(evidence, 'scene.slint')\n    writeFileSync(scene, [\n      'import { Palette } from \"std-widgets.slint\";',\n      'export component Scene inherits Window {',\n      '    callback scheme-seen(string);',\n      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? \"dark\"',\n      '        : Palette.color-scheme == ColorScheme.light ? \"light\" : \"unknown\";',\n      '    background: Palette.background;',\n      '    init => { root.scheme-seen(root.scheme); }',\n      '    changed scheme => { root.scheme-seen(root.scheme); }',\n      '    Text {',\n      '        text: \"Palette.color-scheme: \" + root.scheme;',\n      '        color: Palette.foreground;',\n      '        font-size: 28px;',\n      '    }',\n      '}',\n      '',\n    ].join('\\n'))\n    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const output = []\n    viewer.stdout.on('data', chunk => output.push(chunk))\n    const reported = () => Buffer.concat(output).toString()\n    const seen = () => reported().split('\\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))\n    const stop = async () => {\n      viewer.kill()\n      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n    }\n    return { reported, seen, stop }\n  }\n  const screenshot = async (socketPath, evidence, name) => {\n    const path = join(evidence, name + '.png')\n    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')\n    return createHash('sha256').update(readFileSync(path)).digest('hex')\n  }\n  // The toolkit reports its first value before its first frame is committed, so poll until\n  // the screenshot stops being the empty screen captured before the client started.\n  const firstFrame = async (socketPath, evidence, emptyHash) => {\n    const started = performance.now()\n    while (performance.now() - started < 10000) {\n      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return\n      await wait(50)\n    }\n    assert.fail('timed out waiting for the client to commit its first frame')\n  }\n\n  const [hostDisplay, decoyAddress, socketPath, evidence] = process.argv.slice(1)\n  const privateAddress = process.env.DBUS_SESSION_BUS_ADDRESS ?? String()\n  assert(process.env.WAYLAND_DISPLAY)\n  assert.notEqual(process.env.WAYLAND_DISPLAY, hostDisplay)\n  assert.equal(process.env.DISPLAY, undefined)\n  assert.match(privateAddress, /monochromatic-nested-wayland-session-/)\n  assert.notEqual(privateAddress, decoyAddress)\n  assert.equal(process.env.DBUS_STARTER_ADDRESS, undefined)\n  const portal = ['--session', '--dest', 'org.freedesktop.portal.Desktop', '--object-path', '/org/freedesktop/portal/desktop']\n  const served = () => {\n    const result = spawnSync('gdbus', ['call', ...portal, '--method', 'org.freedesktop.portal.Settings.ReadOne', 'org.freedesktop.appearance', 'color-scheme'], { timeout: 3000 })\n    assert.equal(result.status, 0, result.stderr.toString())\n    return result.stdout.toString().trim()\n  }\n  // Bus-level observer: every signal the private portal emits, in order.\n  const monitor = spawn('gdbus', ['monitor', ...portal], { stdio: ['ignore', 'pipe', 'inherit'] })\n  const monitorOutput = []\n  monitor.stdout.on('data', chunk => monitorOutput.push(chunk))\n  const monitored = () => Buffer.concat(monitorOutput).toString()\n  const signals = () => monitored().split('\\n').filter(line => line.includes('SettingChanged'))\n  // Mean luminance of one background pixel in the last frame of a short recording.\n  const frame = async name => {\n    const directory = join(evidence, 'frames-' + name)\n    mkdirSync(directory)\n    assert.equal(await control(socketPath, 'record ' + directory + ' 20 bmp'), 'ok')\n    await wait(500)\n    assert.match(await control(socketPath, 'record stop'), /^ok captured=/)\n    const bytes = readFileSync(join(directory, readdirSync(directory).sort().at(-1)))\n    const pixel = bytes.readUInt32LE(10) + 4 * 9\n    return (bytes[pixel] + bytes[pixel + 1] + bytes[pixel + 2]) / 3\n  }\n  const empty = await screenshot(socketPath, evidence, 'empty')\n  // Toolkit-level observer: Slint reports each Palette.color-scheme value it applies.\n  const viewer = startViewer(evidence)\n  const { seen } = viewer\n  try {\n    await until('the bus monitor to attach', () => monitored().includes('Monitoring signals'))\n    await until('Slint to apply the startup scheme', () => seen().at(-1) === 'dark')\n    assert.equal(served(), '(<uint32 1>,)')\n    const startup = seen().length\n\n    // Phase one never records, so each screenshot shows only what the client committed unprompted.\n    await firstFrame(socketPath, evidence, empty)\n    await wait(settle)\n    const darkShot = await screenshot(socketPath, evidence, 'dark')\n    // Negative control: the value already served changes nothing and emits nothing.\n    assert.equal(await control(socketPath, 'color-scheme dark'), 'ok unchanged')\n    // Positive control: a real change reaches the bus monitor and the toolkit.\n    assert.equal(await control(socketPath, 'color-scheme light'), 'ok changed')\n    await until('Slint to apply light', () => seen().at(-1) === 'light')\n    await until('the light signal', () => signals().length >= 1)\n    assert.equal(served(), '(<uint32 2>,)')\n    await wait(settle)\n    const lightShot = await screenshot(socketPath, evidence, 'light')\n    assert.notEqual(lightShot, darkShot, 'screenshot did not change after the switch to light')\n\n    assert.equal(await control(socketPath, 'color-scheme light'), 'ok unchanged')\n    assert.equal(await control(socketPath, 'color-scheme dark'), 'ok changed')\n    await until('Slint to apply dark again', () => seen().length === startup + 2 && seen().at(-1) === 'dark')\n    await until('the dark signal', () => signals().length >= 2)\n    assert.equal(served(), '(<uint32 1>,)')\n    await wait(settle)\n    const darkAgainShot = await screenshot(socketPath, evidence, 'dark-again')\n    assert.notEqual(darkAgainShot, lightShot, 'screenshot did not change after the switch back to dark')\n    assert.equal(darkAgainShot, darkShot, 'the first dark screenshot was not the frame the client shows for dark')\n\n    // Signals arrive in order, so exactly these two prove both unchanged requests emitted nothing.\n    assert.deepEqual(signals().map(line => line.replace(/^.*SettingChanged /, String())), [\n      \"('org.freedesktop.appearance', 'color-scheme', <uint32 2>)\",\n      \"('org.freedesktop.appearance', 'color-scheme', <uint32 1>)\",\n    ])\n    assert.deepEqual(seen().slice(startup), ['light', 'dark'])\n    assert.match(await control(socketPath, 'color-scheme system'), /^err color-scheme value must be dark or light/)\n\n    // Phase two reads pixels from recorded frames, an independent capture path.\n    const darkLuminance = await frame('dark')\n    assert(darkLuminance < 96, 'dark frame luminance ' + darkLuminance)\n    assert.equal(await control(socketPath, 'color-scheme light'), 'ok changed')\n    await until('Slint to apply light again', () => seen().at(-1) === 'light')\n    const lightLuminance = await frame('light')\n    assert(lightLuminance > 160, 'light frame luminance ' + lightLuminance)\n\n    writeFileSync(join(evidence, 'private-bus-monitor.log'), monitored())\n    writeFileSync(join(evidence, 'slint-seen.log'), viewer.reported())\n    console.log('Slint observed: ' + seen().join(' -> '))\n    console.log('Private bus signals: ' + signals().length + '; the two unchanged requests emitted none')\n    console.log('Screenshots without recording: dark ' + darkShot.slice(0, 12) + ', light ' + lightShot.slice(0, 12) + ', dark ' + darkAgainShot.slice(0, 12))\n    console.log('Recorded frame luminance: dark ' + darkLuminance + ', light ' + lightLuminance)\n  } finally {\n    monitor.kill()\n    await viewer.stop()\n  }\n}\nconst evidence = mkdtempSync(join(tmpdir(), 'nested-color-scheme-'))\nconst socketPath = join(evidence, 'control.sock')\n// A disposable decoy stands in for the host session bus in the compositor's own environment.\nconst decoyAddress = 'unix:path=' + join(evidence, 'decoy-bus')\nconst decoy = spawn('dbus-daemon', ['--session', '--nofork', '--nopidfile', '--nosyslog', '--print-address=1', '--address=' + decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })\nlet failure\ntry {\n  await once(decoy.stdout, 'data')\n  const watcher = spawn('dbus-monitor', ['--address', decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })\n  const watcherOutput = []\n  watcher.stdout.on('data', chunk => watcherOutput.push(chunk))\n  const watched = () => Buffer.concat(watcherOutput).toString()\n  const untilWatched = async text => {\n    const started = performance.now()\n    while (!watched().includes(text) && performance.now() - started < 3000) await wait(25)\n    assert(watched().includes(text), 'decoy session bus watcher did not report ' + text)\n  }\n  try {\n    await untilWatched('NameAcquired')\n    const session = spawn('./target/release/monochromatic-nested-wayland-session', [\n      '--headless', '--gpu', 'software', '--size', '640x240', '--socket', socketPath, '--color-scheme', 'dark', '--',\n      'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--',\n      process.env.WAYLAND_DISPLAY ?? String(), decoyAddress, socketPath, evidence,\n    ], { stdio: 'inherit', env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress } })\n    const [code] = await once(session, 'exit')\n    assert.equal(code, 0, 'nested color-scheme client failed')\n    // Positive control: the watcher must see a deliberate environment-addressed connection.\n    const sentinel = spawnSync('dbus-send', ['--session', '--type=signal', '/sentinel', 'org.example.Sentinel.Ping'], {\n      timeout: 3000, env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress },\n    })\n    assert.equal(sentinel.status, 0, sentinel.stderr.toString())\n    await untilWatched('member=Ping')\n    writeFileSync(join(evidence, 'decoy-session-bus.log'), watched())\n    // Every connection must call Hello first, so one Hello before the sentinel signal is the sentinel itself.\n    const beforeSentinel = watched().slice(0, watched().indexOf('member=Ping'))\n    assert.equal(beforeSentinel.split('member=Hello').length - 1, 1,\n      'something other than the sentinel connected to the decoy session bus')\n    assert(!watched().includes('SettingChanged'), 'a SettingChanged signal reached the decoy session bus')\n    console.log('Decoy session bus saw only the sentinel connection; no portal traffic left the private bus')\n  } finally {\n    watcher.kill()\n  }\n} catch (error) {\n  failure = error\n} finally {\n  decoy.kill()\n}\nconsole.log('Evidence: ' + evidence)\nif (failure) throw failure\nconsole.log('Nested runtime color-scheme switch verified')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:dbus-daemon", "//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CURRENT_DESKTOP",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_SESSION_TYPE",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:stalled-parent
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.stalled-parent",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { mkdtempSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { default: assert } = await import('node:assert/strict')\n// Runs inside the inner session as its hosted command.\nconst client = async () => {\n  const { spawn, spawnSync } = await import('node:child_process')\n  const { once } = await import('node:events')\n  const { createConnection } = await import('node:net')\n  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')\n  const { join } = await import('node:path')\n  const { createHash } = await import('node:crypto')\n  const { setTimeout: wait } = await import('node:timers/promises')\n  const { default: assert } = await import('node:assert/strict')\n  // Time for the client to draw and commit after it reports a value.\n  const settle = 400\n  const until = async (label, probe, limit = 10000) => {\n    const started = performance.now()\n    while (performance.now() - started < limit) {\n      const value = probe()\n      if (value) return value\n      await wait(25)\n    }\n    assert.fail('timed out waiting for ' + label)\n  }\n  const control = (socketPath, line) => new Promise((resolve, reject) => {\n    const socket = createConnection(socketPath)\n    let reply = ''\n    socket.on('error', reject)\n    socket.on('data', chunk => {\n      reply += chunk\n      if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n    })\n    socket.write(line + '\\n')\n  })\n  const startViewer = evidence => {\n    const scene = join(evidence, 'scene.slint')\n    writeFileSync(scene, [\n      'import { Palette } from \"std-widgets.slint\";',\n      'export component Scene inherits Window {',\n      '    callback scheme-seen(string);',\n      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? \"dark\"',\n      '        : Palette.color-scheme == ColorScheme.light ? \"light\" : \"unknown\";',\n      '    background: Palette.background;',\n      '    init => { root.scheme-seen(root.scheme); }',\n      '    changed scheme => { root.scheme-seen(root.scheme); }',\n      '    Text {',\n      '        text: \"Palette.color-scheme: \" + root.scheme;',\n      '        color: Palette.foreground;',\n      '        font-size: 28px;',\n      '    }',\n      '}',\n      '',\n    ].join('\\n'))\n    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const output = []\n    viewer.stdout.on('data', chunk => output.push(chunk))\n    const reported = () => Buffer.concat(output).toString()\n    const seen = () => reported().split('\\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))\n    const stop = async () => {\n      viewer.kill()\n      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n    }\n    return { reported, seen, stop }\n  }\n  const screenshot = async (socketPath, evidence, name) => {\n    const path = join(evidence, name + '.png')\n    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')\n    return createHash('sha256').update(readFileSync(path)).digest('hex')\n  }\n  // The toolkit reports its first value before its first frame is committed, so poll until\n  // the screenshot stops being the empty screen captured before the client started.\n  const firstFrame = async (socketPath, evidence, emptyHash) => {\n    const started = performance.now()\n    while (performance.now() - started < 10000) {\n      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return\n      await wait(50)\n    }\n    assert.fail('timed out waiting for the client to commit its first frame')\n  }\n\n  const [outerSocket, innerSocket, evidence] = process.argv.slice(1)\n  const empty = await screenshot(innerSocket, evidence, 'empty')\n  const viewer = startViewer(evidence)\n  const { seen } = viewer\n  const switchTo = async (value, count) => {\n    assert.equal(await control(innerSocket, 'color-scheme ' + value), 'ok changed')\n    await until('Slint to apply ' + value, () => seen().length === count && seen().at(-1) === value)\n    await wait(settle)\n  }\n  let recording = false\n  try {\n    await until('Slint to apply the startup scheme', () => seen().at(-1) === 'dark')\n    const startup = seen().length\n    await firstFrame(innerSocket, evidence, empty)\n    await wait(settle)\n    // One frame every ten seconds: the outer session now withholds frame callbacks from the\n    // inner one, which is what a locked or hidden host window does to a single session.\n    const frames = join(evidence, 'outer-frames')\n    mkdirSync(frames)\n    assert.equal(await control(outerSocket, 'record ' + frames + ' 0.1 bmp'), 'ok')\n    recording = true\n    const starved = performance.now()\n    await wait(600)\n    const dark = await screenshot(innerSocket, evidence, 'starved-dark')\n    await switchTo('light', startup + 1)\n    const light = await screenshot(innerSocket, evidence, 'starved-light')\n    await switchTo('dark', startup + 2)\n    const darkAgain = await screenshot(innerSocket, evidence, 'starved-dark-again')\n    await switchTo('light', startup + 3)\n    const lightAgain = await screenshot(innerSocket, evidence, 'starved-light-again')\n    const elapsed = Math.round(performance.now() - starved)\n    assert(elapsed < 8000, 'the starved phase outlived one outer recording period: ' + elapsed + ' ms')\n    console.log('Starved screenshots: dark ' + dark.slice(0, 12) + ', light ' + light.slice(0, 12)\n      + ', dark ' + darkAgain.slice(0, 12) + ', light ' + lightAgain.slice(0, 12) + ' in ' + elapsed + ' ms')\n    // A client may still draw its first change unprompted; the later ones need frame callbacks.\n    assert.notEqual(light, dark, 'inner screenshot did not change after the first switch')\n    assert.equal(darkAgain, dark, 'inner screenshot is stale after the second switch')\n    assert.equal(lightAgain, light, 'inner screenshot is stale after the third switch')\n  } finally {\n    if (recording) await control(outerSocket, 'record stop')\n    await viewer.stop()\n  }\n}\nconst binary = './target/release/monochromatic-nested-wayland-session'\nconst evidence = mkdtempSync(join(tmpdir(), 'nested-stalled-parent-'))\nconst outerSocket = join(evidence, 'outer.sock')\nconst innerSocket = join(evidence, 'inner.sock')\nconst session = spawn(binary, [\n  '--headless', '--gpu', 'software', '--size', '640x240', '--socket', outerSocket, '--',\n  binary, '--size', '640x240', '--socket', innerSocket, '--color-scheme', 'dark', '--',\n  'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--',\n  outerSocket, innerSocket, evidence,\n], { stdio: 'inherit' })\nconst [code] = await once(session, 'exit')\nconsole.log('Evidence: ' + evidence)\nassert.equal(code, 0, 'the inner session did not keep its client current while its parent withheld frames')\nconsole.log('Hosted client stays current while the parent compositor withholds frame callbacks')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:scale
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.scale",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { mkdtempSync, mkdirSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { default: assert } = await import('node:assert/strict')\n// Runs inside the nested session as the hosted command.\nconst client = async () => {\n  const { spawn, spawnSync } = await import('node:child_process')\n  const { once } = await import('node:events')\n  const { createConnection } = await import('node:net')\n  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')\n  const { join } = await import('node:path')\n  const { createHash } = await import('node:crypto')\n  const { setTimeout: wait } = await import('node:timers/promises')\n  const { default: assert } = await import('node:assert/strict')\n  // Time for the client to draw and commit after it reports a value.\n  const settle = 400\n  const until = async (label, probe, limit = 10000) => {\n    const started = performance.now()\n    while (performance.now() - started < limit) {\n      const value = probe()\n      if (value) return value\n      await wait(25)\n    }\n    assert.fail('timed out waiting for ' + label)\n  }\n  const control = (socketPath, line) => new Promise((resolve, reject) => {\n    const socket = createConnection(socketPath)\n    let reply = ''\n    socket.on('error', reject)\n    socket.on('data', chunk => {\n      reply += chunk\n      if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n    })\n    socket.write(line + '\\n')\n  })\n  const startViewer = evidence => {\n    const scene = join(evidence, 'scene.slint')\n    writeFileSync(scene, [\n      'import { Palette } from \"std-widgets.slint\";',\n      'export component Scene inherits Window {',\n      '    callback scheme-seen(string);',\n      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? \"dark\"',\n      '        : Palette.color-scheme == ColorScheme.light ? \"light\" : \"unknown\";',\n      '    background: Palette.background;',\n      '    init => { root.scheme-seen(root.scheme); }',\n      '    changed scheme => { root.scheme-seen(root.scheme); }',\n      '    Text {',\n      '        text: \"Palette.color-scheme: \" + root.scheme;',\n      '        color: Palette.foreground;',\n      '        font-size: 28px;',\n      '    }',\n      '}',\n      '',\n    ].join('\\n'))\n    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const output = []\n    viewer.stdout.on('data', chunk => output.push(chunk))\n    const reported = () => Buffer.concat(output).toString()\n    const seen = () => reported().split('\\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))\n    const stop = async () => {\n      viewer.kill()\n      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n    }\n    return { reported, seen, stop }\n  }\n  const screenshot = async (socketPath, evidence, name) => {\n    const path = join(evidence, name + '.png')\n    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')\n    return createHash('sha256').update(readFileSync(path)).digest('hex')\n  }\n  // The toolkit reports its first value before its first frame is committed, so poll until\n  // the screenshot stops being the empty screen captured before the client started.\n  const firstFrame = async (socketPath, evidence, emptyHash) => {\n    const started = performance.now()\n    while (performance.now() - started < 10000) {\n      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return\n      await wait(50)\n    }\n    assert.fail('timed out waiting for the client to commit its first frame')\n  }\n\n  const [socketPath, evidence, phase] = process.argv.slice(1)\n  const logical = phase === 'runtime' ? { width: 640, height: 360 } : { width: 400, height: 300 }\n  // The scene reports the scale Slint applies (one logical pixel in physical pixels), its logical\n  // size, and every click position in logical pixels. The top-left quadrant is yellow on blue.\n  // slint-viewer attaches --on handlers after `init` runs, so a one-shot timer reports the start.\n  const scene = join(evidence, 'scale-scene.slint')\n  writeFileSync(scene, [\n    'export component Scene inherits Window {',\n    '    callback scale-seen(float);',\n    '    callback size-seen(float, float);',\n    '    callback clicked-at(float, float);',\n    '    property <float> scale: 1px / 1phx;',\n    '    Timer {',\n    '        interval: 50ms;',\n    '        triggered => { root.scale-seen(root.scale); root.size-seen(root.width / 1px, root.height / 1px); self.running = false; }',\n    '    }',\n    '    changed scale => { root.scale-seen(root.scale); }',\n    '    changed width => { root.size-seen(root.width / 1px, root.height / 1px); }',\n    '    changed height => { root.size-seen(root.width / 1px, root.height / 1px); }',\n    '    background: #204060;',\n    '    Rectangle { x: 0px; y: 0px; width: root.width / 2; height: root.height / 2; background: #e0c040; }',\n    '    TouchArea { clicked => { root.clicked-at(self.mouse-x / 1px, self.mouse-y / 1px); } }',\n    '}',\n    '',\n  ].join('\\n'))\n  // WAYLAND_DEBUG makes the client's Wayland library print every event it receives on stderr.\n  const viewer = spawn('slint-viewer', [\n    '--on', 'scale-seen', 'echo scale-seen $1',\n    '--on', 'size-seen', 'echo size-seen $1 $2',\n    '--on', 'clicked-at', 'echo clicked-at $1 $2',\n    scene,\n  ], { stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, WAYLAND_DEBUG: 'client' } })\n  const output = []\n  const protocol = []\n  viewer.stdout.on('data', chunk => output.push(chunk))\n  viewer.stderr.on('data', chunk => protocol.push(chunk))\n  const reported = kind => Buffer.concat(output).toString().split('\\n')\n    .filter(line => line.startsWith(kind + ' ')).map(line => line.slice(kind.length + 1).split(' ').map(Number))\n  const scales = () => reported('scale-seen').map(values => values[0])\n  const clicks = () => reported('clicked-at')\n  const events = pattern => [...Buffer.concat(protocol).toString().matchAll(pattern)].map(match => Number(match[1]))\n  // Consecutive duplicates collapse, so the sequences read as changes.\n  const changes = values => values.filter((value, index) => index === 0 || values[index - 1] !== value)\n  const near = (actual, expected) => Math.abs(actual - expected) < 0.01\n  // PNG stores width and height as big-endian words at bytes 16 and 20.\n  const pngSize = name => {\n    const bytes = readFileSync(join(evidence, name + '.png'))\n    return [bytes.readUInt32BE(16), bytes.readUInt32BE(20)]\n  }\n  // The green channel of a few points in the last frame recorded into a directory.\n  const lastFrameGreens = (directory, points) => {\n    const bytes = readFileSync(join(directory, readdirSync(directory).sort().at(-1)))\n    const offset = bytes.readUInt32LE(10)\n    const width = bytes.readInt32LE(18)\n    const height = bytes.readInt32LE(22)\n    assert.equal(bytes.readUInt16LE(28), 32, 'recorded frames are 32-bit')\n    // A positive height stores rows bottom-up; the green byte is second in either channel order.\n    return points.map(([x, y]) => {\n      const row = height > 0 ? Math.abs(height) - 1 - y : y\n      return bytes[offset + (row * width + x) * 4 + 1]\n    })\n  }\n  // The same points in the last frame of a short BMP recording made now.\n  const greens = async (name, points) => {\n    const directory = join(evidence, 'frames-' + name)\n    mkdirSync(directory)\n    assert.equal(await control(socketPath, 'record ' + directory + ' 20 bmp'), 'ok')\n    await wait(400)\n    assert.match(await control(socketPath, 'record stop'), /^ok captured=/)\n    return lastFrameGreens(directory, points)\n  }\n  // Physical size the protocol prescribes: logical size times scale, rounded half away from zero.\n  const physical = scale => [Math.round(logical.width * scale), Math.round(logical.height * scale)]\n  // Checks one scale: client report, framebuffer size, client geometry, and click mapping.\n  const check = async (scale, name) => {\n    await until('Slint to apply scale ' + scale, () => near(scales().at(-1) ?? 0, scale))\n    await wait(settle)\n    await screenshot(socketPath, evidence, name)\n    const [width, height] = pngSize(name)\n    const [expectedWidth, expectedHeight] = physical(scale)\n    // The parent may round the window up by less than its own scale, never down.\n    assert(width >= expectedWidth && width <= expectedWidth + 3, name + ' width ' + width + ' for ' + expectedWidth)\n    assert(height >= expectedHeight && height <= expectedHeight + 3, name + ' height ' + height + ' for ' + expectedHeight)\n    // The yellow quadrant must end at half the physical size, and blue must reach the far corner.\n    const halfX = Math.round(expectedWidth / 2)\n    const halfY = Math.round(expectedHeight / 2)\n    const [insideYellow, outsideYellow, farCorner] = await greens(name, [\n      [halfX - 3, halfY - 3], [halfX + 3, halfY + 3], [expectedWidth - 3, expectedHeight - 3],\n    ])\n    assert(insideYellow > 150, name + ': yellow quadrant green ' + insideYellow)\n    assert(outsideYellow > 50 && outsideYellow < 90, name + ': blue past the quadrant green ' + outsideYellow)\n    assert(farCorner > 50 && farCorner < 90, name + ': blue at the far corner green ' + farCorner)\n    // Logical clicks land on the same logical point at every scale.\n    for (const [x, y] of [[500, 300], [100, 50]].filter(([x, y]) => x < logical.width && y < logical.height)) {\n      const before = clicks().length\n      assert.equal(await control(socketPath, 'click ' + x + ' ' + y), 'ok')\n      await until('the click at ' + x + ',' + y, () => clicks().length === before + 1)\n      const [seenX, seenY] = clicks().at(-1)\n      assert(Math.abs(seenX - x) <= 0.5 && Math.abs(seenY - y) <= 0.5, name + ': click ' + x + ',' + y + ' seen at ' + seenX + ',' + seenY)\n    }\n    console.log('scale ' + scale + ': client reports ' + scales().at(-1) + ', screenshot ' + width + 'x' + height\n      + ', quadrant greens ' + insideYellow + '/' + outsideYellow + '/' + farCorner)\n  }\n  const empty = await screenshot(socketPath, evidence, 'empty')\n  try {\n    await until('Slint to report its first scale', () => scales().length > 0)\n    await firstFrame(socketPath, evidence, empty)\n    if (phase === 'runtime') {\n      await check(1, 'scale-1')\n      // The scene's startup timer may report before the first configure, so only reports that\n      // arrive after this point count; any of them would be a resize.\n      const sizesBefore = reported('size-seen').length\n      assert.deepEqual(reported('size-seen').at(-1), [logical.width, logical.height])\n      // Negative control: the scale already applied changes nothing.\n      assert.equal(await control(socketPath, 'scale 1'), 'ok unchanged')\n      for (const [scale, name] of [[2, 'scale-2'], [1.25, 'scale-1.25'], [1.5, 'scale-1.5'], [1, 'scale-1-again']]) {\n        assert.equal(await control(socketPath, 'scale ' + scale), 'ok changed')\n        await check(scale, name)\n      }\n      assert.match(await control(socketPath, 'scale 1.333'), /^err scale must be a whole number of 120ths/)\n      assert.match(await control(socketPath, 'scale'), /^err scale requires a value/)\n      // A switch changes only the scale: the client reported no new logical size across four switches.\n      assert.deepEqual(reported('size-seen').slice(sizesBefore), [], 'a scale switch resized the client')\n      // A switch while recording: the frames after it must already have the new size, and the\n      // last one the client's full drawing; nothing swaps the window while a recording runs.\n      const during = join(evidence, 'frames-during-switch')\n      mkdirSync(during)\n      assert.equal(await control(socketPath, 'record ' + during + ' 20 bmp'), 'ok')\n      // Let the recorder draw a few frames first: a window back buffer drawn into since its last\n      // swap keeps its size, which is how a capture of the window itself went wrong.\n      await wait(300)\n      assert.equal(await control(socketPath, 'scale 2'), 'ok changed')\n      await until('Slint to apply scale 2 while recording', () => near(scales().at(-1) ?? 0, 2))\n      await wait(settle)\n      assert.match(await control(socketPath, 'record stop'), /^ok captured=/)\n      const lastDuring = readFileSync(join(during, readdirSync(during).sort().at(-1)))\n      const [duringWidth, duringHeight] = physical(2)\n      const recordedWidth = lastDuring.readInt32LE(18)\n      const recordedHeight = Math.abs(lastDuring.readInt32LE(22))\n      assert(recordedWidth >= duringWidth && recordedWidth <= duringWidth + 3, 'recorded width ' + recordedWidth + ' after a switch while recording')\n      assert(recordedHeight >= duringHeight && recordedHeight <= duringHeight + 3, 'recorded height ' + recordedHeight + ' after a switch while recording')\n      const [duringYellow, duringBlue, duringCorner] = lastFrameGreens(during, [\n        [duringWidth / 2 - 3, duringHeight / 2 - 3], [duringWidth / 2 + 3, duringHeight / 2 + 3], [duringWidth - 3, duringHeight - 3],\n      ])\n      assert(duringYellow > 150 && duringBlue > 50 && duringBlue < 90 && duringCorner > 50 && duringCorner < 90,\n        'frame recorded after a switch while recording: greens ' + [duringYellow, duringBlue, duringCorner])\n      console.log('switch while recording: last frame ' + duringWidth + 'x' + duringHeight + ', greens '\n        + [duringYellow, duringBlue, duringCorner].join('/'))\n      await check(2, 'scale-2-again')\n      // Positive control for that size detector, and resize at a scale other than 1: the logical\n      // size changes at once and the framebuffer follows at the current scale.\n      logical.width = 600\n      logical.height = 340\n      assert.equal(await control(socketPath, 'resize 600 340'), 'ok')\n      await until('the client to report the new logical size', () => String(reported('size-seen').at(-1)) === '600,340')\n      await check(2, 'resized-at-2')\n      assert.deepEqual(changes(scales()), [1, 2, 1.25, 1.5, 1, 2])\n    } else {\n      // Started with --scale 1.5, the client never draws at scale 1.\n      assert.deepEqual(changes(scales()), [1.5])\n      await check(1.5, 'startup-1.5')\n    }\n  } finally {\n    viewer.kill()\n    if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n  }\n  // What the client was told, from its own protocol log.\n  const log = Buffer.concat(protocol).toString()\n  writeFileSync(join(evidence, phase + '-client-protocol.log'), log)\n  writeFileSync(join(evidence, phase + '-client-reports.log'), Buffer.concat(output).toString())\n  const preferred = changes(events(/wp_fractional_scale_v1[@#]\\d+\\.preferred_scale\\((\\d+)\\)/g))\n  const outputScales = changes(events(/wl_output[@#]\\d+\\.scale\\((-?\\d+)\\)/g))\n  const destinations = events(/wp_viewport[@#]\\d+\\.set_destination\\((\\d+), \\d+\\)/g)\n  console.log(phase + ': preferred_scale ' + preferred.join(' -> ') + '; wl_output.scale ' + outputScales.join(' -> ')\n    + '; viewport widths ' + [...new Set(destinations)].join(', '))\n  if (phase === 'runtime') {\n    assert.deepEqual(preferred, [120, 240, 150, 180, 120, 240])\n    assert.deepEqual(outputScales, [1, 2, 1, 2])\n  } else {\n    assert.deepEqual(preferred, [180])\n    assert.deepEqual(outputScales, [2])\n  }\n  // The client sized its window in logical pixels through the viewport, never in physical pixels.\n  // A cursor surface may set its own small viewport, so widths under 100 are not window widths.\n  const windowWidths = phase === 'runtime' ? [640, 600] : [400]\n  assert(windowWidths.every(width => destinations.includes(width)), 'viewport widths ' + destinations)\n  assert(destinations.every(width => width < 100 || windowWidths.includes(width)),\n    'a viewport was sized in physical pixels: ' + destinations)\n  const other = log.split('\\n').filter(line => line.trim() !== '' && !line.startsWith('['))\n  console.log(phase + ': client stderr besides the protocol log: ' + (other.length === 0 ? 'none' : other.join(' | ')))\n}\nconst binary = './target/release/monochromatic-nested-wayland-session'\nconst evidence = mkdtempSync(join(tmpdir(), 'nested-scale-'))\nconst host = async (phase, options) => {\n  const directory = join(evidence, phase)\n  mkdirSync(directory)\n  const socketPath = join(directory, 'control.sock')\n  const session = spawn(binary, [...options, '--headless', '--gpu', 'software', '--socket', socketPath, '--color-scheme', 'dark', '--',\n    'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--', socketPath, directory, phase,\n  ], { stdio: 'inherit' })\n  const [code] = await once(session, 'exit')\n  assert.equal(code, 0, phase + ' scale client failed')\n}\ntry {\n  await host('runtime', ['--size', '640x360'])\n  await host('startup', ['--size', '400x300', '--scale', '1.5'])\n} finally {\n  console.log('Evidence: ' + evidence)\n}\nconsole.log('Nested output scale verified at startup and at runtime')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:resize-callbacks
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.resize-callbacks",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { mkdtempSync, mkdirSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { default: assert } = await import('node:assert/strict')\n// Runs inside the nested session as the hosted command.\nconst client = async () => {\n  const { spawn, spawnSync } = await import('node:child_process')\n  const { once } = await import('node:events')\n  const { createConnection } = await import('node:net')\n  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')\n  const { join } = await import('node:path')\n  const { createHash } = await import('node:crypto')\n  const { setTimeout: wait } = await import('node:timers/promises')\n  const { default: assert } = await import('node:assert/strict')\n  // Time for the client to draw and commit after it reports a value.\n  const settle = 400\n  const until = async (label, probe, limit = 10000) => {\n    const started = performance.now()\n    while (performance.now() - started < limit) {\n      const value = probe()\n      if (value) return value\n      await wait(25)\n    }\n    printClientProtocol(label)\n    assert.fail('timed out waiting for ' + label)\n  }\n  const control = (socketPath, line) => new Promise((resolve, reject) => {\n    const socket = createConnection(socketPath)\n    let reply = ''\n    socket.on('error', reject)\n    socket.on('data', chunk => {\n      reply += chunk\n      if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n    })\n    socket.write(line + '\\n')\n  })\n  const startViewer = evidence => {\n    const scene = join(evidence, 'scene.slint')\n    writeFileSync(scene, [\n      'import { Palette } from \"std-widgets.slint\";',\n      'export component Scene inherits Window {',\n      '    callback scheme-seen(string);',\n      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? \"dark\"',\n      '        : Palette.color-scheme == ColorScheme.light ? \"light\" : \"unknown\";',\n      '    background: Palette.background;',\n      '    init => { root.scheme-seen(root.scheme); }',\n      '    changed scheme => { root.scheme-seen(root.scheme); }',\n      '    Text {',\n      '        text: \"Palette.color-scheme: \" + root.scheme;',\n      '        color: Palette.foreground;',\n      '        font-size: 28px;',\n      '    }',\n      '}',\n      '',\n    ].join('\\n'))\n    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const output = []\n    viewer.stdout.on('data', chunk => output.push(chunk))\n    const reported = () => Buffer.concat(output).toString()\n    const seen = () => reported().split('\\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))\n    const stop = async () => {\n      viewer.kill()\n      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n    }\n    return { reported, seen, stop }\n  }\n  const screenshot = async (socketPath, evidence, name) => {\n    const path = join(evidence, name + '.png')\n    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')\n    return createHash('sha256').update(readFileSync(path)).digest('hex')\n  }\n  // The toolkit reports its first value before its first frame is committed, so poll until\n  // the screenshot stops being the empty screen captured before the client started.\n  const firstFrame = async (socketPath, evidence, emptyHash) => {\n    const started = performance.now()\n    while (performance.now() - started < 10000) {\n      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return\n      await wait(50)\n    }\n    assert.fail('timed out waiting for the client to commit its first frame')\n  }\n\n  const [socketPath, evidence] = process.argv.slice(1)\n  // The scene animates all the time, so its renderer holds a frame request whenever the recorder is\n  // the only sender of frame callbacks. The full-height strip at the right edge is yellow only in a\n  // buffer drawn for the current width; a stale buffer shows blue there, or nothing past its edge.\n  const scene = join(evidence, 'resize-scene.slint')\n  writeFileSync(scene, [\n    'export component Scene inherits Window {',\n    '    property <int> step: 0;',\n    '    background: #204060;',\n    '    Timer { interval: 16ms; triggered => { root.step = Math.mod(root.step + 1, 200); } }',\n    '    Rectangle { x: root.step * 1px; y: 10px; width: 40px; height: 40px; background: #e0c040; }',\n    '    Rectangle { x: root.width - 30px; y: 0px; width: 30px; height: root.height; background: #e0c040; }',\n    '}',\n    '',\n  ].join('\\n'))\n  // WAYLAND_DEBUG makes the client's Wayland library print every request and event with a\n  // wall clock timestamp to the microsecond, so one clock orders the configure and the callbacks.\n  const viewer = spawn('slint-viewer', [scene], {\n    stdio: ['ignore', 'ignore', 'pipe'], env: { ...process.env, WAYLAND_DEBUG: 'client' },\n  })\n  const protocol = []\n  viewer.stderr.on('data', chunk => protocol.push(chunk))\n  // The client's own protocol log, bounded for a failure message: every line quoted so control characters show,\n  // long lines cut, and both ends kept. The log says what the client printed when a wait for its events runs out.\n  function printClientProtocol(label) {\n    const raw = Buffer.concat(protocol).toString()\n    const clientLines = raw.split('\\n').filter(line => line !== '')\n    const quoted = clientLines.map(line => {\n      const text = JSON.stringify(line)\n      return text.length > 400 ? text.slice(0, 400) + ' ... [line cut]' : text\n    })\n    const joined = quoted.join('\\n')\n    const limit = 12000\n    const evidence = joined.length <= limit ? joined : joined.slice(0, limit / 2)\n      + '\\n... ' + (joined.length - limit) + ' characters omitted ...\\n' + joined.slice(-limit / 2)\n    console.error('--- the client protocol log on the timeout of \"' + label + '\" ---')\n    console.error('viewer WAYLAND_DEBUG=client, FORCE_COLOR=' + JSON.stringify(process.env.FORCE_COLOR)\n      + ', NO_COLOR=' + JSON.stringify(process.env.NO_COLOR) + ', chunks=' + protocol.length\n      + ', bytes=' + Buffer.byteLength(raw) + ', lines=' + clientLines.length + ', parsed=' + lines().length\n      + ', configures=' + configures().length)\n    const configureLines = clientLines.filter(line => line.includes('.configure('))\n    console.error('lines naming a configure (' + configureLines.length + '): ' + JSON.stringify(\n      configureLines.slice(0, 4).map(line => line.length > 400 ? line.slice(0, 400) + ' ... [line cut]' : line)))\n    console.error(evidence)\n    console.error('--- end of the client protocol log ---')\n  }\n  // A line reads [HH:MM:SS.microseconds] or [seconds.milliseconds], an optional {queue name}, an arrow for requests,\n  // then the call.\n  const lines = () => Buffer.concat(protocol).toString().replace(/\\x1b\\[[0-9;]*m/g, '').split('\\n').flatMap(line => {\n    // libwayland 1.26 prints [HH:MM:SS.microseconds]; older libwayland prints [seconds.milliseconds] padded to seven\n    // digits, which leaves a space after the opening bracket while the seconds part is shorter than seven digits.\n    const match = /^\\[\\s*(?:(\\d+):(\\d+):)?(\\d+(?:\\.\\d+)?)\\]\\s+(?:\\{[^}]*\\}\\s+)?(->\\s+)?(.*)$/.exec(line)\n    const time = match ? (Number(match[1] ?? 0) * 3600 + Number(match[2] ?? 0) * 60 + Number(match[3])) * 1000 : 0\n    return match ? [{ time, request: match[4] !== undefined, text: match[5] }] : []\n  })\n  // The done events of frame callbacks only: wl_display.sync callbacks answer in the same way.\n  const dones = () => {\n    const frameCallbacks = new Set()\n    return lines().filter(line => {\n      const request = /^wl_surface[@#]\\d+\\.frame\\(new id wl_callback[@#](\\d+)\\)/.exec(line.text)\n      const done = /^wl_callback[@#](\\d+)\\.done\\(/.exec(line.text)\n      if (line.request && request) frameCallbacks.add(request[1])\n      return !line.request && done !== null && frameCallbacks.has(done[1])\n    })\n  }\n  const configures = () => lines().flatMap(line => {\n    const match = /^xdg_toplevel[@#]\\d+\\.configure\\((\\d+), (\\d+),/.exec(line.text)\n    return !line.request && match ? [{ time: line.time, size: [Number(match[1]), Number(match[2])] }] : []\n  })\n  // A BMP of 32-bit pixels: the header names the pixel data offset and the size, and a positive\n  // height stores rows bottom-up. The green byte is second in either channel order.\n  const frameGreen = (file, x, y) => {\n    const bytes = readFileSync(file)\n    const offset = bytes.readUInt32LE(10)\n    const width = bytes.readInt32LE(18)\n    const height = bytes.readInt32LE(22)\n    assert.equal(bytes.readUInt16LE(28), 32, 'recorded frames are 32-bit')\n    const row = height > 0 ? height - 1 - y : y\n    return { width, height: Math.abs(height), green: bytes[offset + (row * width + x) * 4 + 1] }\n  }\n  // Every frame request is answered by exactly one done event, and a done event only ever answers a request.\n  const callbackAccounting = () => {\n    // Callback ids are reused, so each request decides whether its id is a frame callback or a sync.\n    const pending = new Set()\n    const frameIds = new Set()\n    const problems = []\n    for (const line of lines()) {\n      const request = /^(\\w+)[@#]\\d+\\.(\\w+)\\(new id wl_callback[@#](\\d+)\\)/.exec(line.text)\n      const done = /^wl_callback[@#](\\d+)\\.done\\(/.exec(line.text)\n      if (line.request && request) {\n        frameIds.delete(request[3])\n        if (request[1] === 'wl_surface' && request[2] === 'frame') {\n          if (pending.has(request[3])) problems.push('callback ' + request[3] + ' requested again before it was answered')\n          pending.add(request[3])\n          frameIds.add(request[3])\n        }\n      } else if (!line.request && done && frameIds.has(done[1])) {\n        if (!pending.has(done[1])) problems.push('callback ' + done[1] + ' answered twice')\n        pending.delete(done[1])\n      }\n    }\n    return { problems, outstanding: pending.size }\n  }\n  const frames = join(evidence, 'frames')\n  mkdirSync(frames)\n  const rows = []\n  try {\n    await until('the first configure', () => configures().length > 0)\n    assert.equal(await control(socketPath, 'record ' + frames + ' 2 bmp'), 'ok')\n    // Two recorder ticks of 500 ms answer the client before the first resize is made.\n    const started = dones().length\n    await until('two recorder ticks', () => dones().length >= started + 2)\n    for (const [width, height] of [[600, 340], [640, 360], [560, 300], [640, 360]]) {\n      // Resize 150 ms after a tick: the client has drawn and holds a request that only a\n      // callback sent now, or the next tick 350 ms later, can answer.\n      const ticks = dones().length\n      await until('a recorder tick', () => dones().length > ticks, 3000)\n      await wait(150)\n      const recorded = readdirSync(frames).length\n      const configured = configures().length\n      assert.equal(await control(socketPath, 'resize ' + width + ' ' + height), 'ok')\n      await until('the configure for ' + width + 'x' + height, () => configures().length > configured)\n      const configure = configures()[configured]\n      assert.deepEqual(configure.size, [width, height])\n      await until('the first frame recorded after the command', () => readdirSync(frames).length > recorded)\n      // The encoder writes the file a moment after the capture; the callbacks of the window\n      // after the configure are all in the log by then.\n      await wait(100)\n      const answered = dones().filter(line => line.time >= configure.time)\n      const gap = answered[0].time - configure.time\n      // Mesa's swap throttle and the toolkit's redraw gate each hold a request on the surface, so one\n      // send answers two callbacks together; a second send would answer the requests made after them.\n      const burst = answered.filter(line => line.time - answered[0].time < 20).length\n      const later = answered.filter(line => line.time - answered[0].time >= 20 && line.time - configure.time < 100).length\n      const file = join(frames, readdirSync(frames).sort()[recorded])\n      const edge = frameGreen(file, width - 10, Math.floor(height / 2))\n      console.log('resize ' + width + 'x' + height + ': first callback ' + gap.toFixed(1) + ' ms after the configure, '\n        + burst + ' answered together, ' + later + ' more in the first 100 ms; first frame recorded after it is ' + edge.width + 'x' + edge.height\n        + ', right edge green ' + edge.green)\n      rows.push({ width, height, gap, burst, later, edge })\n    }\n    assert.match(await control(socketPath, 'record stop'), /^ok captured=/)\n  } finally {\n    viewer.kill()\n    if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n    writeFileSync(join(evidence, 'client-protocol.log'), Buffer.concat(protocol).toString())\n  }\n  for (const { width, height, gap, burst, later, edge } of rows) {\n    const name = width + 'x' + height\n    // Recorder ticks are 500 ms apart and the command came 150 ms after one, so a callback that\n    // waited for the next tick would arrive about 350 ms after the configure.\n    assert(gap < 100, name + ': the frame callback came ' + gap.toFixed(1) + ' ms after the configure, not at once')\n    assert(burst >= 1 && burst <= 2, name + ': ' + burst + ' frame callbacks answered together after the configure')\n    assert.equal(later, 0, name + ': ' + later + ' more frame callbacks in the first 100 ms after the configure')\n    assert.deepEqual([edge.width, edge.height], [width, height], name + ': first recorded frame size')\n    assert(edge.green > 150, name + ': the first frame recorded after the resize is stale, green ' + edge.green + ' at the right edge')\n  }\n  const { problems, outstanding } = callbackAccounting()\n  assert.deepEqual(problems, [], 'frame callback accounting')\n  // At the end the swap throttle and the redraw gate each wait for the next tick.\n  assert(outstanding <= 2, outstanding + ' frame callbacks still unanswered')\n  console.log('Every frame request was answered once; the log is in ' + join(evidence, 'client-protocol.log'))\n}\nconst binary = './target/release/monochromatic-nested-wayland-session'\nconst evidence = mkdtempSync(join(tmpdir(), 'nested-resize-callbacks-'))\ntry {\n  const session = spawn(binary, ['--headless', '--gpu', 'software', '--size', '640x360', '--socket', join(evidence, 'control.sock'), '--',\n    'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--', join(evidence, 'control.sock'), evidence,\n  ], { stdio: 'inherit' })\n  const [code] = await once(session, 'exit')\n  assert.equal(code, 0, 'the resize callback client failed')\n} finally {\n  console.log('Evidence: ' + evidence)\n}\nconsole.log('A resize while recording reaches an animating client within the same recorder tick')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:run:built
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="run.built",
    runnable="//:sh",
    args=["-c", "./target/release/monochromatic-nested-wayland-session"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:test:cli:container
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.cli.container",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['nextest', 'run', '--lib', 'cli::tests'])\ncontainerCargo(['nextest', 'run', '--test', 'cli'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:format:rust:container
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust.container",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['fmt'])",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:build:container
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="build.container",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['build', '--release'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:lint:clippy:container
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.clippy.container",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['clippy', '--release', '--', '-D', 'warnings'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:test:container
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.container",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 1024 processes (concurrent real-Orca tests peaked at 572 tasks on 2026-12-22; 512 starved Firefox), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 1024 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['nextest', 'run'])",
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
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:verify:container
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_verify.container_step_0",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['build', '--release'])",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":image"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_verify.container_step_1",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['clippy', '--release', '--', '-D', 'warnings'])",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":_verify.container_step_0"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_verify.container_step_2",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')\nconst rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')\nconst onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }\nconst hostOk = onPath('cargo') && pkgConfigOk()\nconst IMAGE = 'localhost/monochromatic/nested-wayland-session'\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')\nconst baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')\nconst rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')\nconst nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)\n// 8g and 1024 processes: the real-Orca browser tests run two at a time on 2 CPUs; 2g starved Firefox and Chromium and concurrent real-Orca tests peaked at 572 tasks, so 512 starved Firefox thread creation (2026-12-22).\nconst containerBound = { memory: '8g', cpus: 2, pidsLimit: 1024 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })\n  }\n  containerImageBuild()\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['nextest', 'run', '--run-ignored', 'all'])",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":_verify.container_step_1"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="verify.container",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":image",
        ":_verify.container_step_2",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:run
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="run",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4ZWNGaWxlU3luYyB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuY29uc3Qgcm9vdENsaXBweUNvbmZpZyA9IChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi8uLi9jbGlwcHkudG9tbCcpXG5jb25zdCByb290UnVzdGZtdENvbmZpZyA9IChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi8uLi9ydXN0Zm10LnRvbWwnKVxuY29uc3Qgb25QYXRoID0gKGNvbW1hbmQpID0+IHsgdHJ5IHsgZXhlY0ZpbGVTeW5jKCd3aGljaCcsIFtjb21tYW5kXSwgeyBzdGRpbzogJ2lnbm9yZScgfSk7IHJldHVybiB0cnVlIH0gY2F0Y2ggeyByZXR1cm4gZmFsc2UgfSB9XG5jb25zdCBwa2dDb25maWdPayA9ICgpID0+IHsgdHJ5IHsgZXhlY0ZpbGVTeW5jKCdwa2ctY29uZmlnJywgWyctLWV4aXN0cycsICd3YXlsYW5kLXNlcnZlcicsICd4a2Jjb21tb24nLCAnbGliZHJtJ10sIHsgc3RkaW86ICdpZ25vcmUnIH0pOyByZXR1cm4gdHJ1ZSB9IGNhdGNoIHsgcmV0dXJuIGZhbHNlIH0gfVxuY29uc3QgaG9zdE9rID0gb25QYXRoKCdjYXJnbycpICYmIHBrZ0NvbmZpZ09rKClcbmNvbnN0IElNQUdFID0gJ2xvY2FsaG9zdC9tb25vY2hyb21hdGljL25lc3RlZC13YXlsYW5kLXNlc3Npb24nXG4vLyBDQUNIWU9TX0lNQUdFIGlzIHRoZSBDYWNoeU9TIGltYWdlIHRoaXMgaG9zdCdzIENQVSBsZXZlbCBzdXBwb3J0cyAoZG9ja2VyLmlvL2NhY2h5b3MvY2FjaHlvcy12NCwgLXYzIG9yIHBsYWluKSwgcmVzb2x2ZWQgYnkgdGhlXG4vLyByZXBvc2l0b3J5J3MgY2FjaHlvcy1pbWFnZSBjb21tYW5kOyBpdCB0aHJvd3Mgb24gYSBob3N0IHRoYXQgaXMgbm90IHg4Ni02NCwgYmVjYXVzZSB0aGlzIGltYWdlIGhhcyBubyBBbHBpbmUgdmFyaWFudC5cbmNvbnN0IGNhY2h5b3NJbWFnZUNvbW1hbmQgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9iaW4vY2FjaHlvcy1pbWFnZS50cycpXG5jb25zdCBiYXNlSW1hZ2VBcmd1bWVudCA9ICgpID0+IGV4ZWNGaWxlU3luYygnbm9kZScsIFtjYWNoeW9zSW1hZ2VDb21tYW5kLCAnLS1pbWFnZS1uYW1lJywgJ25lc3RlZC13YXlsYW5kLXNlc3Npb24nLCAnLS1idWlsZC1hcmd1bWVudCddLCB7IGVuY29kaW5nOiAndXRmOCcsIHN0ZGlvOiBbJ2lnbm9yZScsICdwaXBlJywgJ2luaGVyaXQnXSB9KS50cmltKClcbi8vIFJVU1RfVE9PTENIQUlOIGlzIHRoZSBuaWdodGx5IGNocm9tYXBtLmxvY2suanNvbiByZWNvcmRzOyB0aGUgQ29udGFpbmVyZmlsZSBoYXMgbm8gZGVmYXVsdCwgc28gYSBidWlsZCB3aXRob3V0IGl0IHN0b3BzLlxuY29uc3QgcnVzdFRvb2xjaGFpbkNvbW1hbmQgPSAoYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKSkucmVzb2x2ZShwcm9jZXNzLmN3ZCgpLCAnLi4vLi4vdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9iaW4vbG9ja2VkLXJ1c3QtdG9vbGNoYWluLnRzJylcbmNvbnN0IHJ1c3RUb29sY2hhaW5Bcmd1bWVudCA9ICgpID0+IGV4ZWNGaWxlU3luYygnbm9kZScsIFtydXN0VG9vbGNoYWluQ29tbWFuZCwgJy0tYnVpbGQtYXJndW1lbnQnXSwgeyBlbmNvZGluZzogJ3V0ZjgnLCBzdGRpbzogWydpZ25vcmUnLCAncGlwZScsICdpbmhlcml0J10gfSkudHJpbSgpXG4vLyBORVhURVNUX1ZFUlNJT04gaXMgdGhlIGNhcmdvLW5leHRlc3QgdmVyc2lvbiBjaHJvbWFwbS5sb2NrLmpzb24gcmVjb3JkczsgdGhlIENvbnRhaW5lcmZpbGUgaGFzIG5vIGRlZmF1bHQsIHNvIGEgYnVpbGQgd2l0aG91dCBpdCBzdG9wcy5cbmNvbnN0IG5leHRlc3RWZXJzaW9uQ29tbWFuZCA9IChhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICcuLi8uLi90ZXN0LWhhcm5lc3MvY29yZS1tYXRyaXgvc3JjL2Jpbi9sb2NrZWQtdG9vbC1idWlsZC1hcmd1bWVudHMudHMnKVxuY29uc3QgbmV4dGVzdFZlcnNpb25Bcmd1bWVudCA9ICgpID0+IGV4ZWNGaWxlU3luYygnbm9kZScsIFtuZXh0ZXN0VmVyc2lvbkNvbW1hbmQsICdjYXJnby1uZXh0ZXN0J10sIHsgZW5jb2Rpbmc6ICd1dGY4Jywgc3RkaW86IFsnaWdub3JlJywgJ3BpcGUnLCAnaW5oZXJpdCddIH0pLnRyaW0oKVxuLy8gVGhlIGxvd2VzdCBkaXNrIHdlaWdodCBhbmQgdGhlIHBvZG1hbiBib3VuZCBvcHRpb25zIGNvbWUgZnJvbSBwYWNrYWdlL2NvbnRhaW5lci1saW1pdC9jb3JlIChyZXBvc2l0b3J5IHJ1bGUgSFhSKTogYSByb290bGVzc1xuLy8gY29udGFpbmVyIHNpdHMgaW4gaXRzIG93biBsaWJwb2Qgc2NvcGUgb3V0c2lkZSB0aGlzIHRhc2sncyB1bml0LCBzbyB0aGUgbGF1bmNoZXIncyBJT1dlaWdodCBuZXZlciByZWFjaGVzIGl0LiBUaGUgY29udGFpbmVyXG4vLyB0YWtlcyAyIEdpQiwgMiBDUFVzIGFuZCA1MTIgcHJvY2Vzc2VzICh0aGUgY2FyZ28tbXV0YW50cyBkZWZhdWx0UGlkc0xpbWl0KSwgYW5kIHRoZSBpbWFnZSBidWlsZCB0aGUgc2FtZSBtZW1vcnkgYW5kIENQVXMuXG5jb25zdCB7IGNvbnRhaW5lckxpbWl0QXJndW1lbnRzLCBpbWFnZUJ1aWxkTGltaXRBcmd1bWVudHMgfSA9IGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6cGF0aCcpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJy4uLy4uL2NvbnRhaW5lci1saW1pdC9jb3JlL3NyYy9pbmRleC50cycpKS5ocmVmKVxuY29uc3QgY29udGFpbmVyQm91bmQgPSB7IG1lbW9yeTogJzJnJywgY3B1czogMiwgcGlkc0xpbWl0OiA1MTIgfVxuY29uc3QgY29udGFpbmVyQ2FyZ28gPSAoY2FyZ29BcmdzKSA9PiB7XG4gIGxldCBpbWFnZUV4aXN0cyA9IHRydWVcbiAgdHJ5IHsgZXhlY0ZpbGVTeW5jKCdwb2RtYW4nLCBbJ2ltYWdlJywgJ2V4aXN0cycsIElNQUdFXSwgeyBzdGRpbzogJ2lnbm9yZScgfSkgfSBjYXRjaCB7IGltYWdlRXhpc3RzID0gZmFsc2UgfVxuICAvLyBCdWlsZGFoJ3MgYnVpbGQtY29udGV4dCBvdmVybGF5IG5lZWRzIGl0cyB1cHBlciBhbmQgd29yayBkaXJlY3RvcmllcyBvbiB0bXBmcyB3aGVuIHRoZSBob3N0IHJvb3QgaXMgb3ZlcmxheWZzLlxuICBpZiAoIWltYWdlRXhpc3RzKSB7IGV4ZWNGaWxlU3luYygncG9kbWFuJywgWydidWlsZCcsIC4uLmltYWdlQnVpbGRMaW1pdEFyZ3VtZW50cyhjb250YWluZXJCb3VuZCksICctLWJ1aWxkLWFyZycsIGJhc2VJbWFnZUFyZ3VtZW50KCksICctLWJ1aWxkLWFyZycsIHJ1c3RUb29sY2hhaW5Bcmd1bWVudCgpLCAnLS1idWlsZC1hcmcnLCBuZXh0ZXN0VmVyc2lvbkFyZ3VtZW50KCksICctdCcsIElNQUdFLCAnLWYnLCAnQ29udGFpbmVyZmlsZScsICcuJ10sIHsgc3RkaW86ICdpbmhlcml0JywgZW52OiB7IC4uLnByb2Nlc3MuZW52LCBUTVBESVI6ICcvZGV2L3NobScgfSB9KSB9XG4gIGV4ZWNGaWxlU3luYygncG9kbWFuJywgWydydW4nLCAnLS1ybScsIC4uLmNvbnRhaW5lckxpbWl0QXJndW1lbnRzKGNvbnRhaW5lckJvdW5kKSwgJy0tdWxpbWl0JywgJ25vZmlsZT00MDk2OjQwOTYnLCAnLS1lbnYnLCAnQ0FSR09fQlVJTERfSk9CUz0yJywgJy0tc2VjdXJpdHktb3B0JywgJ2xhYmVsPWRpc2FibGUnLCAnLS12b2x1bWUnLCBgJHtwcm9jZXNzLmN3ZCgpfTovd29ya2AsICctLXZvbHVtZScsIGAke3Jvb3RDbGlwcHlDb25maWd9Oi9jbGlwcHktY29uZi9jbGlwcHkudG9tbDpyb2AsICctLWVudicsICdDTElQUFlfQ09ORl9ESVI9L2NsaXBweS1jb25mJywgJy0tdm9sdW1lJywgYCR7cm9vdFJ1c3RmbXRDb25maWd9Oi9ydXN0Zm10LnRvbWw6cm9gLCAnLS10bXBmcycsICcvcnVuL3VzZXIvMDptb2RlPTA3MDAnLCAnLS1lbnYnLCAnWERHX1JVTlRJTUVfRElSPS9ydW4vdXNlci8wJywgJy0tdm9sdW1lJywgJ25lc3RlZC13YXlsYW5kLXNlc3Npb24tY2FyZ286L2NhcmdvJywgJy0td29ya2RpcicsICcvd29yaycsIElNQUdFLCAnY2FyZ28nLCAuLi5jYXJnb0FyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IHJ1bkNhcmdvID0gKGNhcmdvQXJncykgPT4geyBpZiAoaG9zdE9rKSB7IGV4ZWNGaWxlU3luYygnY2FyZ28nLCBjYXJnb0FyZ3MsIHsgc3RkaW86ICdpbmhlcml0JyB9KSB9IGVsc2UgeyBjb250YWluZXJDYXJnbyhjYXJnb0FyZ3MpIH0gfVxuXG5cbnJ1bkNhcmdvKFsnYnVpbGQnLCAnLS1yZWxlYXNlJ10pXG5jb25zdCBhcmdzID0gSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXG5leGVjRmlsZVN5bmMoJy4vdGFyZ2V0L3JlbGVhc2UvbW9ub2Nocm9tYXRpYy1uZXN0ZWQtd2F5bGFuZC1zZXNzaW9uJywgYXJncywgeyBzdGRpbzogJ2luaGVyaXQnIH0pIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/nested-wayland-session/cli:inspect:pointer-title
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.pointer-title",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { mkdtempSync, mkdirSync, writeFileSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { default: assert } = await import('node:assert/strict')\n// Runs inside the nested session as the hosted command.\nconst client = async () => {\n  const { spawn, spawnSync } = await import('node:child_process')\n  const { once } = await import('node:events')\n  const { createConnection } = await import('node:net')\n  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')\n  const { join } = await import('node:path')\n  const { createHash } = await import('node:crypto')\n  const { setTimeout: wait } = await import('node:timers/promises')\n  const { default: assert } = await import('node:assert/strict')\n  // Time for the client to draw and commit after it reports a value.\n  const settle = 400\n  const until = async (label, probe, limit = 10000) => {\n    const started = performance.now()\n    while (performance.now() - started < limit) {\n      const value = probe()\n      if (value) return value\n      await wait(25)\n    }\n    assert.fail('timed out waiting for ' + label)\n  }\n  const control = (socketPath, line) => new Promise((resolve, reject) => {\n    const socket = createConnection(socketPath)\n    let reply = ''\n    socket.on('error', reject)\n    socket.on('data', chunk => {\n      reply += chunk\n      if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n    })\n    socket.write(line + '\\n')\n  })\n  const startViewer = evidence => {\n    const scene = join(evidence, 'scene.slint')\n    writeFileSync(scene, [\n      'import { Palette } from \"std-widgets.slint\";',\n      'export component Scene inherits Window {',\n      '    callback scheme-seen(string);',\n      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? \"dark\"',\n      '        : Palette.color-scheme == ColorScheme.light ? \"light\" : \"unknown\";',\n      '    background: Palette.background;',\n      '    init => { root.scheme-seen(root.scheme); }',\n      '    changed scheme => { root.scheme-seen(root.scheme); }',\n      '    Text {',\n      '        text: \"Palette.color-scheme: \" + root.scheme;',\n      '        color: Palette.foreground;',\n      '        font-size: 28px;',\n      '    }',\n      '}',\n      '',\n    ].join('\\n'))\n    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const output = []\n    viewer.stdout.on('data', chunk => output.push(chunk))\n    const reported = () => Buffer.concat(output).toString()\n    const seen = () => reported().split('\\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))\n    const stop = async () => {\n      viewer.kill()\n      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n    }\n    return { reported, seen, stop }\n  }\n  const screenshot = async (socketPath, evidence, name) => {\n    const path = join(evidence, name + '.png')\n    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')\n    return createHash('sha256').update(readFileSync(path)).digest('hex')\n  }\n  // The toolkit reports its first value before its first frame is committed, so poll until\n  // the screenshot stops being the empty screen captured before the client started.\n  const firstFrame = async (socketPath, evidence, emptyHash) => {\n    const started = performance.now()\n    while (performance.now() - started < 10000) {\n      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return\n      await wait(50)\n    }\n    assert.fail('timed out waiting for the client to commit its first frame')\n  }\n\n  const [socketPath, evidence] = process.argv.slice(1)\n  // The scene starts with one title; a click on it changes the title at runtime.\n  const scene = join(evidence, 'pointer-scene.slint')\n  writeFileSync(scene, [\n    'export component Scene inherits Window {',\n    '    title: \"first title\";',\n    '    background: #204060;',\n    '    TouchArea { }',\n    '    Timer { interval: 6000ms; running: true; triggered => { root.title = \"second title\"; self.running = false; } }',\n    '}',\n    '',\n  ].join('\\n'))\n  // WAYLAND_DEBUG makes the client's Wayland library print every event it receives on stderr.\n  // The empty screen is captured before the window exists, so the first committed frame is recognised.\n  const empty = await screenshot(socketPath, evidence, 'empty')\n  const viewer = spawn('slint-viewer', [scene], { stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, WAYLAND_DEBUG: 'client' } })\n  const protocol = []\n  viewer.stderr.on('data', chunk => protocol.push(chunk))\n  const log = () => Buffer.concat(protocol).toString()\n  // Polls an asynchronous probe, such as a control answer, until it is truthy or the limit in milliseconds passes.\n  const untilAsync = async (label, probe, limit = 10000) => {\n    const started = performance.now()\n    while (performance.now() - started < limit) {\n      if (await probe()) return\n      await wait(25)\n    }\n    assert.fail(\"timed out waiting for \" + label)\n  }\n  // Pointer events in the order the client received them, as kind plus its arguments.\n  const pointerEvents = () => [...log().matchAll(/wl_pointer[@#]\\d+\\.(enter|leave|motion|button)\\(([^)]*)\\)/g)]\n    .map(match => ({ kind: match[1], args: match[2].split(', ') }))\n  const near = (actual, expected) => Math.abs(Number(actual) - expected) < 0.01\n  // Every motion reported so far, as numbers in surface coordinates.\n  // Every pointer position reported so far: enter carries it as (serial, surface, x, y), motion as (time, x, y).\n  const motions = () => pointerEvents().filter(event => event.kind === 'motion' || event.kind === 'enter')\n    .map(event => event.kind === 'enter'\n      ? { x: Number(event.args[2]), y: Number(event.args[3]) }\n      : { x: Number(event.args[1]), y: Number(event.args[2]) })\n  // Button events carry (serial, time, button, state); state 1 is pressed and 0 is released.\n  const buttons = () => pointerEvents().filter(event => event.kind === 'button')\n    .map(event => ({ time: Number(event.args[1]), code: Number(event.args[2]), state: Number(event.args[3]) }))\n  try {\n    await until('the client to set its first title', () => log().includes('set_title(\"first title\")'), 60000)\n    assert.equal(await control(socketPath, 'title'), 'ok first title')\n    // A pointer event needs a surface under it, and the window has none until its first frame is committed.\n    await untilAsync('the client to commit its first frame', async () => await screenshot(socketPath, evidence, 'first-frame') !== empty, 60000)\n    // The app ID is whatever the client's toolkit sent, so the answer must match the protocol log.\n    const sent = [...log().matchAll(/xdg_toplevel[@#]\\d+\\.set_app_id\\(\"([^\"]*)\"\\)/g)].map(match => match[1])\n    const expectedAppId = sent.at(-1) ?? ''\n    assert.equal(await control(socketPath, 'app-id'), expectedAppId === '' ? 'ok' : 'ok ' + expectedAppId)\n\n    // Hover: enter, then motion at the requested point, with no button event.\n    assert.equal(await control(socketPath, 'move 100 100'), 'ok')\n    await until('a pointer enter event', () => pointerEvents().some(event => event.kind === 'enter'))\n    await until('motion to 100,100', () => motions().some(point => near(point.x, 100) && near(point.y, 100)))\n    assert.equal(await control(socketPath, 'move 150 120'), 'ok')\n    await until('motion to 150,120', () => motions().some(point => near(point.x, 150) && near(point.y, 120)))\n    assert.equal(buttons().length, 0, 'a move pressed a button')\n\n    // Long press: down, a movement while held, a pause of 600 ms, then up.\n    assert.equal(await control(socketPath, 'button down'), 'ok')\n    assert.match(await control(socketPath, 'button down'), /^err left button is already down$/)\n    await until('the press event', () => buttons().some(button => button.code === 0x110 && button.state === 1))\n    assert.equal(await control(socketPath, 'move 160 130'), 'ok')\n    await until('motion to 160,130 while held', () => motions().some(point => near(point.x, 160) && near(point.y, 130)))\n    await wait(600)\n    assert.equal(await control(socketPath, 'button up'), 'ok')\n    assert.match(await control(socketPath, 'button up'), /^err left button is not down$/)\n    await until('the release event', () => buttons().some(button => button.code === 0x110 && button.state === 0))\n    const press = buttons().find(button => button.state === 1)\n    const release = buttons().find(button => button.state === 0)\n    assert(release.time - press.time >= 550, 'release came ' + (release.time - press.time) + ' ms after the press')\n\n    // The protocol order is enter at the first point, the hover motion, the press, the held motion, and the release.\n    const order = pointerEvents().map(event => event.kind + (event.kind === 'button' ? event.args[3] : ''))\n    const expected = ['enter', 'motion', 'button1', 'motion', 'button0']\n    let cursor = 0\n    for (const kind of order) {\n      if (kind === expected[cursor]) cursor += 1\n    }\n    assert.equal(cursor, expected.length, 'pointer events out of order: ' + order.join(' '))\n    // Live title: the client changes its title on a timer after the first check above, and the answer follows the change.\n    await untilAsync('the client title to change', async () => await control(socketPath, 'title') === 'ok second title', 60000)\n    console.log('pointer: enter, hover motion, press at ' + press.time + ' ms, release at ' + release.time + ' ms; title follows the change')\n  } finally {\n    viewer.kill()\n    writeFileSync(join(evidence, 'client-protocol.log'), log())\n    if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n  }\n  console.log('Evidence: ' + evidence)\n}\nconst binary = './target/release/monochromatic-nested-wayland-session'\nconst evidence = mkdtempSync(join(tmpdir(), 'nested-pointer-title-'))\nconst socketPath = join(evidence, 'control.sock')\nconst session = spawn(binary, ['--headless', '--gpu', 'software', '--size', '640x360', '--socket', socketPath, '--', 'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--', socketPath, evidence], { stdio: 'inherit' })\nconst [code] = await once(session, 'exit')\nassert.equal(code, 0, 'pointer and title client failed')\nconsole.log('Pointer and title behaviour verified')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:accent-color
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.accent-color",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn, spawnSync } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { mkdtempSync, writeFileSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { setTimeout: wait } = await import('node:timers/promises')\nconst { default: assert } = await import('node:assert/strict')\nconst runInDecoy = async ({ prefix, sessionOptions, client, clientArguments = [] }) => {\n  const evidence = mkdtempSync(join(tmpdir(), prefix))\n  const socketPath = join(evidence, 'control.sock')\n  const decoyAddress = 'unix:path=' + join(evidence, 'decoy-bus')\n  const decoy = spawn('dbus-daemon', ['--session', '--nofork', '--nopidfile', '--nosyslog', '--print-address=1', '--address=' + decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })\n  let failure\n  try {\n    await once(decoy.stdout, 'data')\n    const watcher = spawn('dbus-monitor', ['--address', decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const watcherOutput = []\n    watcher.stdout.on('data', chunk => watcherOutput.push(chunk))\n    const watched = () => Buffer.concat(watcherOutput).toString()\n    const untilWatched = async text => {\n      const started = performance.now()\n      while (!watched().includes(text) && performance.now() - started < 3000) await wait(25)\n      assert(watched().includes(text), 'decoy session bus watcher did not report ' + text)\n    }\n    try {\n      await untilWatched('NameAcquired')\n      const session = spawn('./target/release/monochromatic-nested-wayland-session', [\n        '--headless', '--gpu', 'software', '--size', '640x240', '--socket', socketPath, ...sessionOptions, '--',\n        'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--',\n        socketPath, evidence, decoyAddress, ...clientArguments,\n      ], { stdio: 'inherit', env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress } })\n      const [code] = await once(session, 'exit')\n      assert.equal(code, 0, 'nested client failed')\n      // Positive control: the watcher must see a deliberate environment-addressed connection.\n      const sentinel = spawnSync('dbus-send', ['--session', '--type=signal', '/sentinel', 'org.example.Sentinel.Ping'], {\n        timeout: 3000, env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress },\n      })\n      assert.equal(sentinel.status, 0, sentinel.stderr.toString())\n      await untilWatched('member=Ping')\n      writeFileSync(join(evidence, 'decoy-session-bus.log'), watched())\n      // Every connection must call Hello first, so one Hello before the sentinel signal is the sentinel itself.\n      const beforeSentinel = watched().slice(0, watched().indexOf('member=Ping'))\n      assert.equal(beforeSentinel.split('member=Hello').length - 1, 1,\n        'something other than the sentinel connected to the decoy session bus')\n      assert(!/Notif|JobView|kuiserver|SettingChanged/.test(beforeSentinel), 'service traffic reached the decoy session bus')\n      console.log('Decoy session bus saw only the sentinel connection; no service traffic left the private bus')\n    } finally {\n      watcher.kill()\n    }\n  } catch (error) {\n    failure = error\n  } finally {\n    decoy.kill()\n  }\n  console.log('Evidence: ' + evidence)\n  if (failure) throw failure\n  return evidence\n}\n\n// Runs inside the nested session as the hosted command; its environment holds the private bus address.\nconst client = async () => {\n  const { spawn, spawnSync } = await import('node:child_process')\n  const { once } = await import('node:events')\n  const { createConnection } = await import('node:net')\n  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')\n  const { join } = await import('node:path')\n  const { createHash } = await import('node:crypto')\n  const { setTimeout: wait } = await import('node:timers/promises')\n  const { default: assert } = await import('node:assert/strict')\n  // Time for the client to draw and commit after it reports a value.\n  const settle = 400\n  const until = async (label, probe, limit = 10000) => {\n    const started = performance.now()\n    while (performance.now() - started < limit) {\n      const value = probe()\n      if (value) return value\n      await wait(25)\n    }\n    assert.fail('timed out waiting for ' + label)\n  }\n  const control = (socketPath, line) => new Promise((resolve, reject) => {\n    const socket = createConnection(socketPath)\n    let reply = ''\n    socket.on('error', reject)\n    socket.on('data', chunk => {\n      reply += chunk\n      if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n    })\n    socket.write(line + '\\n')\n  })\n  const startViewer = evidence => {\n    const scene = join(evidence, 'scene.slint')\n    writeFileSync(scene, [\n      'import { Palette } from \"std-widgets.slint\";',\n      'export component Scene inherits Window {',\n      '    callback scheme-seen(string);',\n      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? \"dark\"',\n      '        : Palette.color-scheme == ColorScheme.light ? \"light\" : \"unknown\";',\n      '    background: Palette.background;',\n      '    init => { root.scheme-seen(root.scheme); }',\n      '    changed scheme => { root.scheme-seen(root.scheme); }',\n      '    Text {',\n      '        text: \"Palette.color-scheme: \" + root.scheme;',\n      '        color: Palette.foreground;',\n      '        font-size: 28px;',\n      '    }',\n      '}',\n      '',\n    ].join('\\n'))\n    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const output = []\n    viewer.stdout.on('data', chunk => output.push(chunk))\n    const reported = () => Buffer.concat(output).toString()\n    const seen = () => reported().split('\\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))\n    const stop = async () => {\n      viewer.kill()\n      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n    }\n    return { reported, seen, stop }\n  }\n  const screenshot = async (socketPath, evidence, name) => {\n    const path = join(evidence, name + '.png')\n    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')\n    return createHash('sha256').update(readFileSync(path)).digest('hex')\n  }\n  // The toolkit reports its first value before its first frame is committed, so poll until\n  // the screenshot stops being the empty screen captured before the client started.\n  const firstFrame = async (socketPath, evidence, emptyHash) => {\n    const started = performance.now()\n    while (performance.now() - started < 10000) {\n      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return\n      await wait(50)\n    }\n    assert.fail('timed out waiting for the client to commit its first frame')\n  }\n\n  const [socketPath, evidence] = process.argv.slice(1)\n  const portal = ['--session', '--dest', 'org.freedesktop.portal.Desktop', '--object-path', '/org/freedesktop/portal/desktop']\n  const served = () => {\n    const result = spawnSync('gdbus', ['call', ...portal, '--method', 'org.freedesktop.portal.Settings.ReadOne', 'org.freedesktop.appearance', 'accent-color'], { timeout: 3000 })\n    assert.equal(result.status, 0, result.stderr.toString())\n    return result.stdout.toString().trim()\n  }\n  // The three doubles of the (ddd) setting, read back from gdbus's text form.\n  const servedColor = () => served().match(/[0-9.]+/g).map(Number)\n  const monitor = spawn('gdbus', ['monitor', ...portal], { stdio: ['ignore', 'pipe', 'inherit'] })\n  const monitorOutput = []\n  monitor.stdout.on('data', chunk => monitorOutput.push(chunk))\n  const monitored = () => Buffer.concat(monitorOutput).toString()\n  const signals = () => monitored().split('\\n').filter(line => line.includes('SettingChanged') && line.includes('accent-color'))\n  const scene = join(evidence, 'accent.slint')\n  writeFileSync(scene, [\n    'import { Palette } from \"std-widgets.slint\";',\n    'export component Scene inherits Window {',\n    '    callback accent-seen(string);',\n    '    property <string> accent: \"hue \\\\{Math.round(Palette.accent-background.to-oklch().hue)}\";',\n    '    background: Palette.background;',\n    '    // slint-viewer attaches its handler after the component is created, so a value applied before',\n    '    // then would never be reported by init; a timer reports the current value until the task ends.',\n    '    Timer { interval: 200ms; running: true; triggered => { root.accent-seen(root.accent); } }',\n    '    Rectangle { background: Palette.accent-background; }',\n    '}',\n    '',\n  ].join('\\n'))\n  const viewer = spawn('slint-viewer', ['--on', 'accent-seen', 'echo accent-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })\n  const output = []\n  viewer.stdout.on('data', chunk => output.push(chunk))\n  const seen = () => Buffer.concat(output).toString().split('\\n').filter(line => line.startsWith('accent-seen ')).map(line => line.slice(12))\n  const hue = text => Number(text.replace(/\\D/g, String()))\n  try {\n    await until('the bus monitor to attach', () => monitor.exitCode === null && monitored().includes('Monitoring signals'))\n    assert.deepEqual(servedColor(), [0x35 / 255, 0x84 / 255, 0xE4 / 255])\n    await until('Slint to report a hue', () => seen().length > 0)\n    const blue = hue(seen().at(-1))\n    // Negative control: the color already served changes nothing and emits nothing.\n    assert.equal(await control(socketPath, 'accent-color 3584E4'), 'ok unchanged')\n    // Positive control: a real change reaches the bus monitor, the setting, and the toolkit.\n    assert.equal(await control(socketPath, 'accent-color FF7800'), 'ok changed')\n    await until('the accent signal', () => signals().length === 1)\n    assert.deepEqual(servedColor(), [1, 0x78 / 255, 0])\n    await until('Slint to report another hue', () => hue(seen().at(-1)) !== blue)\n    const orange = hue(seen().at(-1))\n    assert(Math.abs(orange - blue) > 90, 'the reported hue barely moved: ' + blue + ' -> ' + orange)\n    assert.equal(await control(socketPath, 'accent-color FF7800'), 'ok unchanged')\n    assert.match(await control(socketPath, 'accent-color orange'), /^err accent-color must be six hexadecimal digits \\(RRGGBB\\), got: orange$/)\n    assert.equal(signals().length, 1)\n    // The color scheme was not requested, so it stays unserved and its verb says why.\n    assert.match(await control(socketPath, 'color-scheme dark'), /^err color-scheme needs the private appearance portal/)\n    writeFileSync(join(evidence, 'accent-seen.log'), seen().join('\\n'))\n    console.log('Slint accent hue: ' + seen().join(' -> ') + ' (blue ' + blue + ', orange ' + orange + ')')\n  } finally {\n    monitor.kill()\n    viewer.kill()\n    if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')\n  }\n}\nawait runInDecoy({ prefix: 'nested-accent-color-', sessionOptions: ['--accent-color', '3584E4'], client })\nconsole.log('Nested accent color verified')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:dbus-daemon", "//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:plasma-host-contract
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.plasma-host-contract",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn, spawnSync } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { mkdtempSync, writeFileSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { setTimeout: wait } = await import('node:timers/promises')\nconst { default: assert } = await import('node:assert/strict')\nconst runInDecoy = async ({ prefix, sessionOptions, client, clientArguments = [] }) => {\n  const evidence = mkdtempSync(join(tmpdir(), prefix))\n  const socketPath = join(evidence, 'control.sock')\n  const decoyAddress = 'unix:path=' + join(evidence, 'decoy-bus')\n  const decoy = spawn('dbus-daemon', ['--session', '--nofork', '--nopidfile', '--nosyslog', '--print-address=1', '--address=' + decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })\n  let failure\n  try {\n    await once(decoy.stdout, 'data')\n    const watcher = spawn('dbus-monitor', ['--address', decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const watcherOutput = []\n    watcher.stdout.on('data', chunk => watcherOutput.push(chunk))\n    const watched = () => Buffer.concat(watcherOutput).toString()\n    const untilWatched = async text => {\n      const started = performance.now()\n      while (!watched().includes(text) && performance.now() - started < 3000) await wait(25)\n      assert(watched().includes(text), 'decoy session bus watcher did not report ' + text)\n    }\n    try {\n      await untilWatched('NameAcquired')\n      const session = spawn('./target/release/monochromatic-nested-wayland-session', [\n        '--headless', '--gpu', 'software', '--size', '640x240', '--socket', socketPath, ...sessionOptions, '--',\n        'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--',\n        socketPath, evidence, decoyAddress, ...clientArguments,\n      ], { stdio: 'inherit', env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress } })\n      const [code] = await once(session, 'exit')\n      assert.equal(code, 0, 'nested client failed')\n      // Positive control: the watcher must see a deliberate environment-addressed connection.\n      const sentinel = spawnSync('dbus-send', ['--session', '--type=signal', '/sentinel', 'org.example.Sentinel.Ping'], {\n        timeout: 3000, env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress },\n      })\n      assert.equal(sentinel.status, 0, sentinel.stderr.toString())\n      await untilWatched('member=Ping')\n      writeFileSync(join(evidence, 'decoy-session-bus.log'), watched())\n      // Every connection must call Hello first, so one Hello before the sentinel signal is the sentinel itself.\n      const beforeSentinel = watched().slice(0, watched().indexOf('member=Ping'))\n      assert.equal(beforeSentinel.split('member=Hello').length - 1, 1,\n        'something other than the sentinel connected to the decoy session bus')\n      assert(!/Notif|JobView|kuiserver|SettingChanged/.test(beforeSentinel), 'service traffic reached the decoy session bus')\n      console.log('Decoy session bus saw only the sentinel connection; no service traffic left the private bus')\n    } finally {\n      watcher.kill()\n    }\n  } catch (error) {\n    failure = error\n  } finally {\n    decoy.kill()\n  }\n  console.log('Evidence: ' + evidence)\n  if (failure) throw failure\n  return evidence\n}\n\n// Members of the named interfaces from `busctl introspect` output, as \"kind name signature result\" lines.\nconst members = (text, interfaces) => {\n  const found = new Map()\n  let current\n  for (const line of text.split('\\n')) {\n    const columns = line.trim().split(/\\s+/)\n    if (columns[1] === 'interface') { current = columns[0]; if (interfaces.includes(current)) found.set(current, []); continue }\n    if (current && found.has(current) && columns[0].startsWith('.')) found.get(current).push(columns.slice(0, 4).join(' '))\n  }\n  return found\n}\nconst hostCheck = spawnSync('busctl', ['--user', 'call', 'org.freedesktop.DBus', '/org/freedesktop/DBus', 'org.freedesktop.DBus', 'NameHasOwner', 's', 'org.kde.kuiserver'], { timeout: 5000 })\nif (hostCheck.status !== 0 || hostCheck.stdout.toString().trim() !== 'b true') {\n  console.log('skipped: the host session bus has no org.kde.kuiserver owner, so there is nothing to compare with')\n} else {\n  // Read-only: introspection of the live server objects. requestView is never called on the host.\n  const host = {\n    server: members(spawnSync('busctl', ['--user', 'introspect', 'org.kde.kuiserver', '/JobViewServer'], { timeout: 5000 }).stdout.toString(),\n      ['org.kde.JobViewServer', 'org.kde.JobViewServerV2', 'org.kde.kuiserver']),\n    notifications: members(spawnSync('busctl', ['--user', 'introspect', 'org.freedesktop.Notifications', '/org/freedesktop/Notifications'], { timeout: 5000 }).stdout.toString(),\n      ['org.freedesktop.Notifications']),\n  }\n  const client = async () => {\n  const { spawn, spawnSync } = await import('node:child_process')\n  const { createConnection } = await import('node:net')\n  const { setTimeout: wait } = await import('node:timers/promises')\n  const { default: assert } = await import('node:assert/strict')\n  const until = async (label, probe, limit = 10000) => {\n    const started = performance.now()\n    while (performance.now() - started < limit) {\n      const value = await probe()\n      if (value) return value\n      await wait(25)\n    }\n    assert.fail('timed out waiting for ' + label)\n  }\n  const control = (socketPath, line) => new Promise((resolve, reject) => {\n    const socket = createConnection(socketPath)\n    let reply = ''\n    socket.on('error', reject)\n    socket.on('data', chunk => {\n      reply += chunk\n      if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n    })\n    socket.write(line + '\\n')\n  })\n  const address = process.env.DBUS_SESSION_BUS_ADDRESS ?? String()\n  assert.match(address, /monochromatic-nested-wayland-session-/)\n  const busctl = (...args) => {\n    const result = spawnSync('busctl', ['--address=' + address, ...args], { timeout: 5000 })\n    assert.equal(result.status, 0, 'busctl ' + args.join(' ') + ': ' + result.stderr.toString())\n    return result.stdout.toString().trim()\n  }\n  const monitor = destination => {\n    const child = spawn('gdbus', ['monitor', '--address', address, '--dest', destination], { stdio: ['ignore', 'pipe', 'inherit'] })\n    const chunks = []\n    child.stdout.on('data', chunk => chunks.push(chunk))\n    const text = () => Buffer.concat(chunks).toString()\n    const signals = member => text().split('\\n').filter(line => line.includes('.' + member + ' '))\n    return { text, signals, stop: () => child.kill() }\n  }\n\n    const [socketPath, evidence] = process.argv.slice(1)\n    const { writeFileSync } = await import('node:fs')\n    const { join } = await import('node:path')\n    const stdout = busctl('introspect', 'org.kde.kuiserver', '/JobViewServer')\n    const notifications = busctl('introspect', 'org.freedesktop.Notifications', '/org/freedesktop/Notifications')\n    writeFileSync(join(evidence, 'fake-server.txt'), stdout)\n    writeFileSync(join(evidence, 'fake-notifications.txt'), notifications)\n  }\n  // The fake's output is written by the hosted client; read it back after the session ends.\n  const evidenceDirectory = await runInDecoy({ prefix: 'nested-host-contract-', sessionOptions: ['--notifications', 'kde'], client })\n  const { readFileSync } = await import('node:fs')\n  const fake = {\n    server: members(readFileSync(join(evidenceDirectory, 'fake-server.txt'), 'utf8'), ['org.kde.JobViewServer', 'org.kde.JobViewServerV2', 'org.kde.kuiserver']),\n    notifications: members(readFileSync(join(evidenceDirectory, 'fake-notifications.txt'), 'utf8'), ['org.freedesktop.Notifications']),\n  }\n  for (const group of ['server', 'notifications']) {\n    for (const [name, lines] of fake[group]) {\n      const hostLines = host[group].get(name) ?? []\n      const missing = lines.filter(line => !hostLines.includes(line))\n      assert.deepEqual(missing, [], name + ' has members the live host does not have')\n      const hostOnly = hostLines.filter(line => !lines.includes(line))\n      console.log(name + ': ' + lines.length + ' fake members all present on the host' + (hostOnly.length ? '; host only: ' + hostOnly.join(', ') : '; no host-only members'))\n    }\n  }\n}\nconsole.log('Host contract comparison done')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:busctl", "//:dbus-daemon"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:input
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.input",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { createConnection } = await import('node:net')\nconst { mkdtempSync, mkdirSync, writeFileSync, readFileSync, existsSync, openSync, realpathSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { setTimeout: wait } = await import('node:timers/promises')\nconst { default: assert } = await import('node:assert/strict')\nconst binary = process.env.NWS_BINARY ?? './target/release/monochromatic-nested-wayland-session'\nconst evidence = mkdtempSync(join(tmpdir(), 'nested-input-'))\n// Every key, pointer, and size report of the scene is one line on the client's standard output, prefixed with the scene name.\nconst scene = name => [\n  'export component Scene inherits Window {',\n  '    callback ev(string);',\n  '    property <int> seq;',\n  '    function emit(text: string) { root.seq += 1; root.ev(root.seq + \"@\" + text); }',\n  '    background: #202020;',\n  '    pure function name(t: string) -> string {',\n  '        if (t == Key.F1) { return \"F1\"; } if (t == Key.F5) { return \"F5\"; } if (t == Key.F10) { return \"F10\"; }',\n  '        if (t == Key.F12) { return \"F12\"; } if (t == Key.F24) { return \"F24\"; } if (t == Key.Menu) { return \"Menu\"; }',\n  '        if (t == Key.Insert) { return \"Insert\"; } if (t == Key.Delete) { return \"Delete\"; } if (t == Key.Home) { return \"Home\"; }',\n  '        if (t == Key.End) { return \"End\"; } if (t == Key.PageUp) { return \"PageUp\"; } if (t == Key.PageDown) { return \"PageDown\"; }',\n  '        if (t == Key.SysReq) { return \"SysReq\"; } if (t == Key.Pause) { return \"Pause\"; } if (t == Key.ScrollLock) { return \"ScrollLock\"; }',\n  '        if (t == Key.Shift) { return \"Shift\"; } if (t == Key.Control) { return \"Control\"; } if (t == Key.Alt) { return \"Alt\"; }',\n  '        if (t == Key.Meta) { return \"Meta\"; } if (t == Key.RightArrow) { return \"Right\"; } if (t == Key.LeftArrow) { return \"Left\"; }',\n  '        if (t == Key.Escape) { return \"Escape\"; } if (t == Key.Return) { return \"Return\"; } if (t == \" \") { return \"Space\"; }',\n  '        return t;',\n  '    }',\n  '    function mods(m: KeyboardModifiers) -> string {',\n  '        return (m.control ? \"C\" : \"-\") + (m.shift ? \"S\" : \"-\") + (m.alt ? \"A\" : \"-\") + (m.meta ? \"M\" : \"-\");',\n  '    }',\n  '    FocusScope {',\n  '        capture-key-pressed(e) => { root.emit(\"kp:\" + root.name(e.text) + \":\" + (e.repeat ? \"R\" : \"n\") + \":\" + root.mods(e.modifiers)); reject }',\n  '        capture-key-released(e) => { root.emit(\"kr:\" + root.name(e.text)); reject }',\n  '        init => { self.focus(); }',\n  '        TextInput {',\n  '            x: 0px; y: 0px; width: 500px; height: 40px; color: white; font-size: 24px;',\n  '            edited => { root.emit(\"text:\" + self.text); }',\n  '            init => { self.focus(); }',\n  '        }',\n  '    }',\n  '    TouchArea {',\n  '        x: 0px; y: 60px; width: parent.width; height: parent.height - 60px; mouse-cursor: pointer;',\n  '        scroll-event(e) => { root.emit(\"scroll:\" + e.delta-x / 1px + \",\" + e.delta-y / 1px + \":\" + root.mods(e.modifiers)); return accept; }',\n  '        pointer-event(e) => { root.emit(\"ptr:\" + (e.kind == PointerEventKind.down ? \"down\" : e.kind == PointerEventKind.up ? \"up\" : \"other\")',\n  '            + \":\" + (e.button == PointerEventButton.left ? \"left\" : e.button == PointerEventButton.right ? \"right\" : \"other\")',\n  '            + \":\" + root.mods(e.modifiers) + \":\" + self.mouse-x / 1px + \",\" + self.mouse-y / 1px); }',\n  '        double-clicked => { root.emit(\"double\"); }',\n  '        moved => { root.emit(\"moved:\" + self.mouse-x / 1px + \",\" + self.mouse-y / 1px); }',\n  '    }',\n  '    changed width => { root.emit(\"size:\" + self.width / 1px + \"x\" + self.height / 1px); }',\n  '    changed height => { root.emit(\"size:\" + self.width / 1px + \"x\" + self.height / 1px); }',\n  '    Timer { interval: 700ms; running: true; triggered => { root.emit(\"ready\"); self.running = false; } }',\n  '}',\n  '',\n].join('\\n').replace('Scene', name)\nmkdirSync(evidence, { recursive: true })\nwriteFileSync(join(evidence, 'scene-a.slint'), scene('SceneA'))\nwriteFileSync(join(evidence, 'scene-b.slint'), scene('SceneB'))\n// A GTK 4 window that prints the file paths GTK itself decodes from a dropped text/uri-list.\nwriteFileSync(join(evidence, 'drop-target.py'), [\n  'import gi, json',\n  'gi.require_version(\"Gtk\", \"4.0\")',\n  'from gi.repository import Gtk, Gdk, GLib',\n  'loop = GLib.MainLoop()',\n  'win = Gtk.Window(title=\"drop target\")',\n  'win.set_default_size(400, 300)',\n  'target = Gtk.DropTarget.new(Gdk.FileList, Gdk.DragAction.COPY)',\n  'def on_drop(_target, value, x, y):',\n  '    print(\"DROP \" + json.dumps([f.get_path() for f in value.get_files()]), flush=True)',\n  '    return True',\n  'target.connect(\"drop\", on_drop)',\n  'win.add_controller(target)',\n  'win.present()',\n  'loop.run()',\n  '',\n].join('\\n'))\n// A scene with a button, a checked box, and a label, to read back through AT-SPI.\nwriteFileSync(join(evidence, 'accessible.slint'), [\n  'import { Button, CheckBox } from \"std-widgets.slint\";',\n  'export component Scene inherits Window {',\n  '    background: #202020;',\n  '    VerticalLayout {',\n  '        padding: 10px; spacing: 10px;',\n  '        Button { text: \"Play\"; }',\n  '        CheckBox { text: \"Shuffle\"; checked: true; }',\n  '        Text { text: \"Now playing: Bj\\u00f6rk\"; color: white; accessible-role: text; }',\n  '    }',\n  '}',\n  '',\n].join('\\n'))\nconst results = []\n// NWS_CHECKS is a regular expression that selects checks by name, for a quick run of a few.\nconst selected = process.env.NWS_CHECKS === undefined ? undefined : new RegExp(process.env.NWS_CHECKS)\nconst check = async (name, body) => {\n  if (selected !== undefined && !selected.test(name)) return\n  try {\n    await body()\n    results.push({ name, ok: true })\n    console.log('PASS ' + name)\n  } catch (error) {\n    results.push({ name, ok: false, message: String(error.message ?? error) })\n    console.log('FAIL ' + name + ': ' + String(error.message ?? error).split('\\n')[0])\n  }\n}\nconst control = (socketPath, line) => new Promise((resolve, reject) => {\n  const socket = createConnection(socketPath)\n  let reply = ''\n  socket.on('error', reject)\n  socket.on('data', chunk => {\n    reply += chunk\n    if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n  })\n  socket.write(line + '\\n')\n})\nconst untilTrue = async (label, probe, limit = 10000) => {\n  const started = performance.now()\n  while (performance.now() - started < limit) {\n    if (await probe()) return\n    await wait(25)\n  }\n  assert.fail('timed out waiting for ' + label)\n}\n// Starts a nested session that hosts `client`, and returns its control and the lines the client printed.\nconst startSession = async ({ name, options = [], client, env = {} }) => {\n  const socketPath = join(evidence, name + '.sock')\n  const output = []\n  const session = spawn(binary, ['--headless', '--gpu', 'software', '--socket', socketPath, ...options, '--', ...client], {\n    stdio: ['ignore', 'pipe', openSync(join(evidence, name + '-session.log'), 'w')], env: { ...process.env, ...env },\n  })\n  session.stdout.on('data', chunk => output.push(chunk))\n  const lines = () => Buffer.concat(output).toString().split('\\n').filter(Boolean)\n  const exited = once(session, 'exit')\n  await untilTrue('the control socket of ' + name, () => existsSync(socketPath), 30000)\n  const ctl = async line => {\n    for (let attempt = 0; ; attempt += 1) {\n      try { return await control(socketPath, line) } catch (error) {\n        if (attempt > 40) throw error\n        await wait(100)\n      }\n    }\n  }\n  // The viewer runs one process per report, so lines can arrive out of order; each carries its sequence number.\n  // Only the unbroken run from 1 is trusted, so a late straggler never reorders what a check sees.\n  const events = () => {\n    const bySequence = new Map(lines().filter(line => line.startsWith('EV ')).map(line => {\n      const [sequence, ...payload] = line.slice(3).split('@')\n      return [Number(sequence), payload.join('@')]\n    }))\n    // The first reports can be lost before the viewer installs its handler, so counting starts at the \"ready\" report.\n    const ready = [...bySequence].find(([, payload]) => payload === 'ready')\n    if (ready === undefined) return []\n    const ordered = []\n    while (bySequence.has(ready[0] + 1 + ordered.length)) ordered.push(bySequence.get(ready[0] + 1 + ordered.length))\n    return ordered\n  }\n  const stop = async () => {\n    try { await ctl('quit') } catch { session.kill() }\n    await exited\n  }\n  return { ctl, lines, events, stop, session, socketPath }\n}\n// Waits for a promise, failing after `limit` milliseconds so a feature that does not work cannot hang the task.\nconst within = async (promise, label, limit = 15000) => {\n  let timer\n  const timeout = new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('timed out waiting for ' + label)), limit) })\n  try { return await Promise.race([promise, timeout]) } finally { clearTimeout(timer) }\n}\nconst pngSize = path => { const buffer = readFileSync(path); return [buffer.readUInt32BE(16), buffer.readUInt32BE(20)] }\nconst viewer = file => ['slint-viewer', '--on', 'ev', 'echo EV $1', file]\n// Sends a command and returns the events the client reported until `done` accepts them, or 3 s pass.\nconst act = async (s, command, done = events => events.length > 0, limit = 3000) => {\n  const before = s.events().length\n  const reply = await s.ctl(command)\n  const started = performance.now()\n  while (performance.now() - started < limit && !done(s.events().slice(before))) await wait(25)\n  return { reply, events: s.events().slice(before) }\n}\nconst A = await startSession({\n  name: 'a', options: ['--size', '800x600', '--repeat-rate', '20', '--repeat-delay', '100'],\n  client: ['env', 'WAYLAND_DEBUG=client', ...viewer(join(evidence, 'scene-a.slint'))],\n})\ntry {\n  await untilTrue('the scene to report ready', () => A.lines().some(line => line.endsWith('@ready')), 60000)\n  await wait(500)\n\n  //#region keys: names, raw codes, chords\n  await check('key f10 by name', async () => {\n    const { reply, events } = await act(A, 'key f10', events => events.includes('kr:F10'))\n    assert.equal(reply, 'ok'); assert.deepEqual(events, ['kp:F10:n:----', 'kr:F10'])\n  })\n  await check('key code:68 is evdev F10', async () => {\n    const { reply, events } = await act(A, 'key code:68', events => events.includes('kr:F10'))\n    assert.equal(reply, 'ok'); assert.deepEqual(events, ['kp:F10:n:----', 'kr:F10'])\n  })\n  await check('key Menu opens the context-menu key', async () => {\n    const { events } = await act(A, 'key Menu', events => events.includes('kr:Menu'))\n    assert.deepEqual(events, ['kp:Menu:n:----', 'kr:Menu'])\n  })\n  await check('key shift+F10 presses the modifier first and releases it last', async () => {\n    const { events } = await act(A, 'key shift+F10', events => events.includes('kr:Shift'))\n    assert.deepEqual(events, ['kp:Shift:n:-S--', 'kp:F10:n:-S--', 'kr:F10', 'kr:Shift'])\n  })\n  await check('key ctrl+shift+f12 reaches F12 with both modifiers in order', async () => {\n    // F13 to F24 depend on the host's xkeyboard-config; 2.47 maps F24, older versions map it to an XF86 shortcut.\n    const { events } = await act(A, 'key Ctrl+Shift+F12', events => events.includes('kr:Control'))\n    assert.deepEqual(events, ['kp:Control:n:C---', 'kp:Shift:n:CS--', 'kp:F12:n:CS--', 'kr:F12', 'kr:Shift', 'kr:Control'])\n  })\n  await check('key names for the navigation and system cluster', async () => {\n    for (const [name, seen] of [['Insert', 'Insert'], ['Delete', 'Delete'], ['Home', 'Home'], ['End', 'End'], ['Page_Up', 'PageUp'],\n      ['PgDn', 'PageDown'], ['Print', 'SysReq'], ['Pause', 'Pause'], ['Scroll_Lock', 'ScrollLock'], ['F1', 'F1'], ['F12', 'F12']]) {\n      const { events } = await act(A, 'key ' + name, events => events.includes('kr:' + seen))\n      assert.deepEqual(events, ['kp:' + seen + ':n:----', 'kr:' + seen], name)\n    }\n  })\n  await check('key press and release of a chord keep the keys down between', async () => {\n    const pressed = await act(A, 'key ctrl+shift+f5 press', events => events.includes('kp:F5:n:CS--'))\n    assert.deepEqual(pressed.events, ['kp:Control:n:C---', 'kp:Shift:n:CS--', 'kp:F5:n:CS--'])\n    const released = await act(A, 'key ctrl+shift+f5 release', events => events.includes('kr:Control'))\n    assert.deepEqual(released.events, ['kr:F5', 'kr:Shift', 'kr:Control'])\n  })\n  await check('key refuses an unknown name and presses nothing for a chord with one', async () => {\n    const before = A.events().length\n    assert.equal(await A.ctl('key bogus'), 'err unknown key: bogus')\n    assert.equal(await A.ctl('key ctrl+nokey+f10'), 'err unknown key: nokey')\n    assert.equal(await A.ctl('key code:99999'), 'err unknown key: code:99999')\n    await wait(300)\n    assert.equal(A.events().length, before)\n  })\n  await check('repeat-info reads and sets the announced pair', async () => {\n    assert.equal(await A.ctl('repeat-info'), 'ok rate=20 delay=100')\n    assert.equal(await A.ctl('repeat-info 20 100'), 'ok unchanged')\n    assert.equal(await A.ctl('repeat-info 30 150'), 'ok changed')\n    assert.equal(await A.ctl('repeat-info'), 'ok rate=30 delay=150')\n    assert.equal(await A.ctl('repeat-info 20 100'), 'ok changed')\n  })\n  await check('key hold makes the client repeat a non-modifier key at the announced rate', async () => {\n    const { events } = await act(A, 'key Right hold 1000', events => events.includes('kr:Right'), 4000)\n    const repeats = events.filter(event => event === 'kp:Right:R:----').length\n    // 20 repeats a second after 100 ms leaves about 18 repeats in a second; the client's timer sets the exact count.\n    assert(repeats >= 12 && repeats <= 24, 'repeat events: ' + repeats)\n    assert.equal(events[0], 'kp:Right:n:----'); assert.equal(events.at(-1), 'kr:Right')\n  })\n  await check('key hold on a modifier produces no repeats', async () => {\n    const { events } = await act(A, 'key Shift hold 800', events => events.includes('kr:Shift'), 4000)\n    assert.deepEqual(events, ['kp:Shift:n:-S--', 'kr:Shift'])\n  })\n  await check('repeat-info with rate 0 turns client repeat off', async () => {\n    assert.equal(await A.ctl('repeat-info 0 100'), 'ok changed')\n    const { events } = await act(A, 'key Right hold 600', events => events.includes('kr:Right'), 4000)\n    assert.deepEqual(events, ['kp:Right:n:----', 'kr:Right'])\n    assert.equal(await A.ctl('repeat-info 20 100'), 'ok changed')\n  })\n  //#endregion\n\n  //#region type: Unicode text delivered as key text\n  const typed = async (text, expected) => {\n    // The text field accumulates; the last text event after the command is the whole text so far.\n    const { reply } = await act(A, 'type ' + text, events => events.some(event => event === 'text:' + expected), 6000)\n    assert.equal(reply, 'ok')\n    assert(A.events().some(event => event === 'text:' + expected), 'no text event ' + expected + '; last was ' + A.events().filter(event => event.startsWith('text:')).at(-1))\n  }\n  await check('type delivers US text with Shift', async () => { await typed('Hello!', 'Hello!') })\n  await check('type delivers accented Latin text (Björk)', async () => { await typed('Björk', 'Hello!Björk') })\n  await check('type delivers kana', async () => { await typed('かめりあ', 'Hello!Björkかめりあ') })\n  await check('type delivers Hangul, CJK, and an emoji outside the BMP', async () => {\n    await typed('한국어日本😀', 'Hello!Björkかめりあ한국어日本😀')\n  })\n  await check('type restores the keymap so later keys are ordinary', async () => {\n    // The last typed character's release can still be in flight.\n    await wait(500)\n    // The client's own protocol log shows every keymap it was sent, by size in bytes: the first is the session's,\n    // and typing off-layout text sends a larger one with the spare keys and then the first one again.\n    const sizes = [...readFileSync(join(evidence, 'a-session.log'), 'utf8').matchAll(/wl_keyboard[@#]\\d+\\.keymap\\(\\d+, fd \\d+, (\\d+)\\)/g)].map(match => Number(match[1]))\n    assert(sizes.length >= 3, 'keymap events seen: ' + sizes.join(','))\n    assert(Math.max(...sizes) > sizes[0], 'typing never sent a keymap with spare keys: ' + sizes.join(','))\n    assert.equal(sizes.at(-1), sizes[0], 'the last keymap is not the original one: ' + sizes.join(','))\n    const { events } = await act(A, 'key ctrl+a', events => events.includes('kr:Control'))\n    assert.deepEqual(events, ['kp:Control:n:C---', 'kp:a:n:C---', 'kr:a', 'kr:Control'])\n  })\n  await check('type refuses a control character before sending any key', async () => {\n    const before = A.events().length\n    assert.equal(await A.ctl('type a\\u0001b'), 'err type cannot send the control character U+0001 at position 1')\n    await wait(300)\n    assert.equal(A.events().length, before)\n  })\n  //#endregion\n\n  //#region resize: exact sizes\n  for (const [width, height] of [[599, 401], [600, 400], [601, 399], [443, 300]]) {\n    await check('resize ' + width + 'x' + height + ' is exact in the screenshot and in the client', async () => {\n      const { reply } = await act(A, 'resize ' + width + ' ' + height, events => events.includes('size:' + width + 'x' + height), 5000)\n      assert.equal(reply, 'ok')\n      assert(A.events().includes('size:' + width + 'x' + height), 'the client never reported ' + width + 'x' + height)\n      const path = join(evidence, 'resize-' + width + '.png')\n      assert.equal(await A.ctl('screenshot ' + path), 'ok')\n      assert.deepEqual(pngSize(path), [width, height])\n    })\n  }\n  await check('resize at a fractional scale rounds the capture, not the logical size', async () => {\n    assert.equal(await A.ctl('resize 599 400'), 'ok')\n    assert.equal(await A.ctl('scale 1.25'), 'ok changed')\n    const path = join(evidence, 'resize-scaled.png')\n    assert.equal(await A.ctl('screenshot ' + path), 'ok')\n    assert.deepEqual(pngSize(path), [749, 500])\n    assert.equal(await A.ctl('scale 1'), 'ok changed')\n    assert.equal(await A.ctl('resize 800 600'), 'ok')\n  })\n  //#endregion\n\n  //#region pointer\n  await wait(500)\n  await check('click count=2 is a double click', async () => {\n    const { events } = await act(A, 'click 100 200 left count=2 interval=60', events => events.filter(event => event.startsWith('ptr:up')).length >= 2)\n    assert(events.includes('double'), events.join(' '))\n    assert.equal(events.filter(event => event.startsWith('ptr:down:left')).length, 2)\n  })\n  await check('click with mods holds the modifiers during the press', async () => {\n    const { events } = await act(A, 'click 100 200 right mods=ctrl+shift', events => events.includes('kr:Control'))\n    assert(events.includes('ptr:down:right:CS--:100,140'), events.join(' '))\n    assert(events.indexOf('kp:Shift:n:CS--') < events.indexOf('ptr:down:right:CS--:100,140'))\n    assert(events.indexOf('ptr:up:right:CS--:100,140') < events.indexOf('kr:Shift'))\n  })\n  await check('wheel of one notch, a quarter notch, and with ctrl', async () => {\n    const whole = await act(A, 'wheel 100 200 0 1', events => events.some(event => event.startsWith('scroll:')))\n    assert(whole.events.includes('scroll:0,-60:----'), whole.events.join(' '))\n    const quarter = await act(A, 'wheel 100 200 0 0.25', events => events.some(event => event.startsWith('scroll:')))\n    assert(quarter.events.some(event => /^scroll:-?0,-2\\.5:----$/.test(event)), quarter.events.join(' '))\n    const held = await act(A, 'wheel 100 200 0 1 mods=ctrl', events => events.includes('kr:Control'))\n    assert(held.events.some(event => event.startsWith('scroll:') && event.endsWith(':C---')), held.events.join(' '))\n    assert.match(await A.ctl('wheel 100 200 0 0.001'), /^err wheel amounts are both smaller/)\n  })\n  await check('scroll delivers touchpad pixel deltas in steps', async () => {\n    const { events } = await act(A, 'scroll 100 200 0 30 steps=3 step-ms=20', events => events.filter(event => event.startsWith('scroll:')).length >= 4)\n    const deltas = events.filter(event => event.startsWith('scroll:')).map(event => Number(event.split(':')[1].split(',')[1]))\n    assert.equal(deltas.slice(0, 3).reduce((sum, value) => sum + value, 0), -30, events.join(' '))\n  })\n  await check('drag moves in steps between press and release', async () => {\n    const { events } = await act(A, 'drag 50 100 250 100 steps=4 step-ms=30', events => events.some(event => event.startsWith('ptr:up')), 4000)\n    const moved = events.filter(event => event.startsWith('moved:')).map(event => Number(event.slice(6).split(',')[0]))\n    assert.deepEqual(moved, [100, 150, 200, 250], events.join(' '))\n    assert(events.findIndex(event => event.startsWith('ptr:down')) < events.findIndex(event => event.startsWith('moved:')))\n    assert(events.findIndex(event => event.startsWith('moved:250')) < events.findIndex(event => event.startsWith('ptr:up')))\n  })\n  await check('cursor reports the shape the client asked for under the pointer', async () => {\n    await A.ctl('move 100 200'); await untilTrue('pointer cursor', async () => await A.ctl('cursor') === 'ok pointer')\n    await A.ctl('move 100 20'); await untilTrue('text cursor', async () => await A.ctl('cursor') === 'ok text')\n  })\n  //#endregion\n\n  //#region windows\n  await check('windows, focus, display, and close', async () => {\n    const windows = await A.ctl('windows')\n    assert.match(windows, /^ok 1 index=0 app-id=\\S* title=SceneA%20-%20scene-a\\.slint%20-%20Slint%20Viewer focused=true$/)\n    assert.match(await A.ctl('focus'), /^ok index=0 .* focused=true$/)\n    assert.match(await A.ctl('display'), /^ok wayland-\\d+$/)\n    assert.equal(await A.ctl('close 5'), 'err no window with index 5; there are 1')\n  })\n  await check('a11y without --accessibility names the option to add', async () => {\n    assert.equal(await A.ctl('a11y'), 'err no accessibility service (start with --accessibility)')\n  })\n  //#endregion\n\n  //#region focus return with a second client\n  const display = (await A.ctl('display')).slice(3)\n  const secondClient = async signal => {\n    const second = spawn('slint-viewer', ['--on', 'ev', 'echo EV $1', join(evidence, 'scene-b.slint')], {\n      env: { ...process.env, WAYLAND_DISPLAY: display }, stdio: ['ignore', 'pipe', openSync(join(evidence, 'second-client.log'), 'a')],\n    })\n    const secondOutput = []\n    second.stdout.on('data', chunk => secondOutput.push(chunk))\n    const secondExited = once(second, 'exit')\n    await untilTrue('a second window', async () => (await A.ctl('windows')).startsWith('ok 2 '), 30000)\n    await untilTrue('keyboard focus on the second window', async () => (await A.ctl('focus')).includes('title=SceneB'), 5000)\n    await A.ctl('key x')\n    await untilTrue('the key to reach the second window', () => Buffer.concat(secondOutput).toString().includes('kp:x:n'))\n    return { second, secondExited, signal }\n  }\n  await check('focus returns to the first window after the second one is terminated', async () => {\n    const { second, secondExited } = await secondClient('SIGTERM')\n    second.kill('SIGTERM'); await within(secondExited, 'the second client to exit')\n    await untilTrue('focus back on the first window', async () => (await A.ctl('focus')).includes('title=SceneA'), 5000)\n    const { events } = await act(A, 'key y', events => events.includes('kr:y'))\n    assert.deepEqual(events.filter(event => !event.startsWith('text:')), ['kp:y:n:----', 'kr:y'])\n  })\n  await check('focus returns to the first window after the second client is killed', async () => {\n    const { second, secondExited } = await secondClient('SIGKILL')\n    second.kill('SIGKILL'); await within(secondExited, 'the second client to exit')\n    await untilTrue('focus back on the first window', async () => (await A.ctl('focus')).includes('title=SceneA'), 5000)\n    const { events } = await act(A, 'key z', events => events.includes('kr:z'))\n    assert.deepEqual(events.filter(event => !event.startsWith('text:')), ['kp:z:n:----', 'kr:z'])\n  })\n  await check('close asks the focused window to close and focus returns', async () => {\n    const { second, secondExited } = await secondClient('close')\n    assert.equal(await A.ctl('close'), 'ok')\n    try { await within(secondExited, 'the second client to close after the close request') } catch (error) { second.kill('SIGKILL'); throw error }\n    await untilTrue('focus back on the first window', async () => (await A.ctl('focus')).includes('title=SceneA'), 5000)\n  })\n  //#endregion\n} finally {\n  await A.stop()\n}\n\n//#region drop-file: names with spaces, several files, GTK decodes them\nmkdirSync(join(evidence, 'drop work', 'my dir'), { recursive: true })\nconst dropFiles = ['my dir/a b.mp3', '100%.mp3', 'ö 日本 #1.mp3', \"q'uote.mp3\"]\nfor (const file of dropFiles) writeFileSync(join(evidence, 'drop work', file), '')\nconst D = await startSession({\n  name: 'd', options: ['--size', '800x600'],\n  client: ['python3', join(evidence, 'drop-target.py')],\n  env: { GSETTINGS_BACKEND: 'memory', GTK_USE_PORTAL: '0', NO_AT_BRIDGE: '1' },\n})\ntry {\n  await untilTrue('the drop target window', async () => (await D.ctl('windows')).startsWith('ok 1 '), 60000)\n  await wait(1500)\n  const drops = () => D.lines().filter(line => line.startsWith('DROP ')).map(line => JSON.parse(line.slice(5)))\n  // The compositor resolves each path with canonicalize, so the expected paths are resolved the same way.\n  const resolved = file => realpathSync(join(evidence, 'drop work', file))\n  await check('drop-file with a quoted path that has spaces drops the exact file', async () => {\n    assert.equal(await D.ctl('drop-file \"' + join(evidence, 'drop work', dropFiles[0]) + '\"'), 'ok')\n    await untilTrue('the drop', () => drops().length >= 1, 8000)\n    assert.deepEqual(drops()[0], [resolved(dropFiles[0])])\n  })\n  await check('drop-file takes several files and a position, with percent, non-ASCII, hash, and quote characters', async () => {\n    const quoted = dropFiles.slice(1).map(file => '\"' + join(evidence, 'drop work', file) + '\"').join(' ')\n    assert.equal(await D.ctl('drop-file ' + quoted + ' at 300 200'), 'ok')\n    await untilTrue('the second drop', () => drops().length >= 2, 8000)\n    assert.deepEqual(drops()[1], dropFiles.slice(1).map(resolved))\n  })\n  await check('drop-file fails whole for a file that does not exist', async () => {\n    const reply = await D.ctl('drop-file \"' + join(evidence, 'drop work', 'nope b.mp3') + '\"')\n    assert.match(reply, /^err resolving drop-file path .*nope b\\.mp3/)\n    await wait(500)\n    assert.equal(drops().length, 2)\n  })\n} finally {\n  await D.stop()\n}\n//#endregion\n\n//#region accessibility: the toolkit's tree over a private AT-SPI bus\nconst T = await startSession({\n  name: 't', options: ['--size', '400x300', '--accessibility'],\n  client: ['slint-viewer', join(evidence, 'accessible.slint')],\n})\ntry {\n  await check('a11y lists the button, the checked box, and the label the toolkit publishes', async () => {\n    let answer = ''\n    await untilTrue('the application tree', async () => {\n      answer = await T.ctl('a11y')\n      return answer.includes('role=push%20button name=Play')\n    }, 30000)\n    const records = answer.replace(/^ok \\d+ /, '').split('; ')\n    assert(records[0].startsWith('depth=0 role=application name=slint-viewer'), records[0])\n    assert(records.some(record => /^depth=1 role=frame .* states=\\S*focused\\S* bounds=0,0,400,300$/.test(record)), answer)\n    assert(records.some(record => /^depth=2 role=push%20button name=Play states=\\S*focusable\\S* bounds=10,10,380,\\d+$/.test(record)), answer)\n    assert(records.some(record => /^depth=2 role=check%20box name=Shuffle states=checked,\\S* bounds=/.test(record)), answer)\n    assert(records.some(record => record.startsWith('depth=2 role=label name=Now%20playing%3A%20Bj%C3%B6rk ')), answer)\n  })\n} finally {\n  await T.stop()\n}\n//#endregion\n\nconst failed = results.filter(result => !result.ok)\nconsole.log('Evidence: ' + evidence)\nconsole.log(results.length - failed.length + ' of ' + results.length + ' input checks passed')\nif (failed.length > 0) {\n  for (const result of failed) console.log('FAILED ' + result.name + ': ' + result.message)\n  process.exit(1)\n}",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CURRENT_DESKTOP",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_SESSION_TYPE",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:headless
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.headless",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { createServer, createConnection } = await import('node:net')\nconst { mkdtempSync, mkdirSync, readFileSync, readdirSync, writeFileSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { inflateSync } = await import('node:zlib')\nconst { setTimeout: wait } = await import('node:timers/promises')\nconst { default: assert } = await import('node:assert/strict')\nconst binary = process.env.NWS_BINARY ?? './target/release/monochromatic-nested-wayland-session'\nconst evidence = mkdtempSync(join(tmpdir(), 'nested-headless-'))\nconst parentVariables = ['WAYLAND_DISPLAY', 'WAYLAND_SOCKET', 'DISPLAY', 'XAUTHORITY']\nconst withoutParent = base => {\n  const copy = { ...base }\n  for (const name of parentVariables) delete copy[name]\n  return copy\n}\nconst until = async (label, probe, limit = 15000) => {\n  const started = performance.now()\n  while (performance.now() - started < limit) {\n    const value = await probe()\n    if (value) return value\n    await wait(25)\n  }\n  assert.fail('timed out waiting for ' + label)\n}\nconst control = (socketPath, line) => new Promise((resolve, reject) => {\n  const socket = createConnection(socketPath)\n  let reply = ''\n  socket.on('error', reject)\n  socket.on('data', chunk => {\n    reply += chunk\n    if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n  })\n  socket.write(line + '\\n')\n})\n// PNG decoding with zlib only: 8-bit RGB or RGBA, all five scanline filters.\nconst decodePng = path => {\n  const bytes = readFileSync(path)\n  assert.equal(bytes.subarray(0, 8).toString('hex'), '89504e470d0a1a0a', path + ' is not a PNG')\n  let offset = 8\n  let header\n  const parts = []\n  while (offset < bytes.length) {\n    const length = bytes.readUInt32BE(offset)\n    const type = bytes.subarray(offset + 4, offset + 8).toString('latin1')\n    const body = bytes.subarray(offset + 8, offset + 8 + length)\n    if (type === 'IHDR') header = { width: body.readUInt32BE(0), height: body.readUInt32BE(4), depth: body[8], color: body[9] }\n    if (type === 'IDAT') parts.push(body)\n    offset += 12 + length\n  }\n  assert.equal(header.depth, 8, 'PNG bit depth')\n  const channels = header.color === 6 ? 4 : header.color === 2 ? 3 : 0\n  assert(channels > 0, 'PNG color type ' + header.color)\n  const raw = inflateSync(Buffer.concat(parts))\n  const stride = header.width * channels\n  const data = Buffer.alloc(stride * header.height)\n  for (let row = 0; row < header.height; row++) {\n    const filter = raw[row * (stride + 1)]\n    for (let index = 0; index < stride; index++) {\n      const value = raw[row * (stride + 1) + 1 + index]\n      const left = index >= channels ? data[row * stride + index - channels] : 0\n      const up = row > 0 ? data[(row - 1) * stride + index] : 0\n      const upLeft = row > 0 && index >= channels ? data[(row - 1) * stride + index - channels] : 0\n      let predicted = 0\n      if (filter === 1) predicted = left\n      else if (filter === 2) predicted = up\n      else if (filter === 3) predicted = (left + up) >> 1\n      else if (filter === 4) {\n        const estimate = left + up - upLeft\n        const distances = [Math.abs(estimate - left), Math.abs(estimate - up), Math.abs(estimate - upLeft)]\n        predicted = [left, up, upLeft][distances.indexOf(Math.min(...distances))]\n      }\n      data[row * stride + index] = (value + predicted) & 255\n    }\n  }\n  const pixel = (x, y) => [...data.subarray(y * stride + x * channels, y * stride + x * channels + 3)]\n  const colors = new Set()\n  for (let index = 0; index < data.length; index += channels) colors.add(data[index] << 16 | data[index + 1] << 8 | data[index + 2])\n  return { width: header.width, height: header.height, pixel, distinctColors: colors.size, data }\n}\nconst near = (actual, expected, tolerance = 12) => actual.every((value, index) => Math.abs(value - expected[index]) <= tolerance)\nconst YELLOW = [0xe0, 0xc0, 0x40]\nconst BLUE = [0x20, 0x40, 0x60]\nconst GREEN = [0x40, 0xc0, 0x60]\n// A static scene: yellow top-left quadrant on blue; a click turns the bottom-right quadrant green and is reported on stdout.\nconst staticScene = [\n  'export component Scene inherits Window {',\n  '    callback clicked-at(float, float);',\n  '    property <bool> pressed: false;',\n  '    background: #204060;',\n  '    Rectangle { x: 0px; y: 0px; width: root.width / 2; height: root.height / 2; background: #e0c040; }',\n  '    Rectangle { x: root.width / 2; y: root.height / 2; width: root.width / 2; height: root.height / 2; background: root.pressed ? #40c060 : #204060; }',\n  '    TouchArea { clicked => { root.pressed = true; root.clicked-at(self.mouse-x / 1px, self.mouse-y / 1px); } }',\n  '}',\n  '',\n].join('\\n')\n// An endlessly animating scene: animation-tick() makes Slint draw a frame, and so ask for a frame callback, every refresh.\nconst animatedScene = [\n  'export component Scene inherits Window {',\n  '    background: #204060;',\n  '    Rectangle { x: mod(animation-tick() / 10ms, 300) * 1px; y: 100px; width: 80px; height: 80px; background: #e0c040; }',\n  '}',\n  '',\n].join('\\n')\n// Starts the compositor with slint-viewer as the hosted client. `lines` collects the client's stdout, `log` the compositor's stderr\n// (which also carries the client's WAYLAND_DEBUG=client protocol log, inherited through the compositor).\nconst start = ({ name, flags, size, scene, env }) => {\n  const directory = join(evidence, name)\n  mkdirSync(directory)\n  const socketPath = join(directory, 'control.sock')\n  const scenePath = join(directory, 'scene.slint')\n  writeFileSync(scenePath, scene)\n  const session = spawn(binary, [...flags, '--size', size, '--socket', socketPath, '--',\n    'slint-viewer', '--on', 'clicked-at', 'echo clicked-at $1 $2', scenePath,\n  ], { env, stdio: ['ignore', 'pipe', 'pipe'] })\n  const log = []\n  const lines = []\n  session.stderr.on('data', chunk => log.push(chunk))\n  session.stdout.on('data', chunk => lines.push(chunk))\n  const exited = once(session, 'exit').then(([code]) => code)\n  return {\n    directory, socketPath, session, exited,\n    stderr: () => Buffer.concat(log).toString().replace(/\\x1b\\[[0-9;]*m/g, ''),\n    stdout: () => Buffer.concat(lines).toString(),\n    shot: async label => {\n      const path = join(directory, label + '.png')\n      assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')\n      return decodePng(path)\n    },\n  }\n}\nconst finish = async host => {\n  assert.equal(await control(host.socketPath, 'quit'), 'ok')\n  const code = await Promise.race([host.exited, wait(10000).then(() => 'timeout')])\n  assert.equal(code, 0, 'the compositor exits 0 after quit (got ' + code + ')')\n}\nconst environment = pid => readFileSync('/proc/' + pid + '/environ', 'latin1').split('\\0').map(entry => entry.split('=')[0])\nconst baseEnvironment = { ...process.env, SLINT_BACKEND: 'winit-femtovg', WAYLAND_DEBUG: 'client' }\nconst results = []\nconst check = async (name, body) => {\n  try {\n    const detail = await body()\n    results.push({ name, ok: true })\n    console.log('PASS ' + name + (detail ? ': ' + detail : ''))\n  } catch (error) {\n    results.push({ name, ok: false, message: String(error.message ?? error) })\n    console.log('FAIL ' + name + ': ' + String(error.message ?? error))\n  }\n}\n\nawait check('static session: GPU dmabuf, two screenshots, input, a changed screenshot, resize, scale and recording', async () => {\n  const env = withoutParent(baseEnvironment)\n  const host = start({ name: 'static', flags: ['--headless'], size: '400x300', scene: staticScene, env })\n  try {\n    // The compositor itself runs without any parent display variable.\n    const present = environment(host.session.pid)\n    assert(parentVariables.every(variable => !present.includes(variable)), 'parent display variables in the environment: ' + present.filter(variable => parentVariables.includes(variable)))\n    await until('the control socket', async () => (await control(host.socketPath, 'ping').catch(() => '')) === 'ok')\n    const empty = await host.shot('empty')\n    assert(near(empty.pixel(200, 150), [0x1a, 0x1a, 0x1a], 2), 'before the client commits, the screen is the clear color: ' + empty.pixel(200, 150))\n    // The client has committed once the yellow quadrant shows.\n    await until('the first client frame', async () => near((await host.shot('first')).pixel(100, 75), YELLOW))\n    await wait(400)\n    const first = await host.shot('baseline-a')\n    const second = await host.shot('baseline-b')\n    assert.equal([first.width, first.height].join('x'), '400x300')\n    assert(first.distinctColors >= 2, 'screenshot looks blank: ' + first.distinctColors + ' colors')\n    assert(near(first.pixel(100, 75), YELLOW), 'top-left is yellow (upright image): ' + first.pixel(100, 75))\n    assert(near(first.pixel(300, 75), BLUE) && near(first.pixel(100, 225), BLUE), 'top-right and bottom-left are blue')\n    assert(near(first.pixel(300, 225), BLUE), 'bottom-right is blue before the click: ' + first.pixel(300, 225))\n    assert(first.data.equals(second.data), 'two screenshots of an idle client are identical')\n    // Input: the click reaches the client through the compositor's seat; the second screenshot differs from the baseline.\n    const clickedAt = performance.now()\n    assert.equal(await control(host.socketPath, 'click 300 225'), 'ok')\n    let changed\n    await until('the screenshot to show the click', async () => {\n      changed = await host.shot('after-click')\n      return near(changed.pixel(300, 225), GREEN)\n    })\n    const latency = Math.round(performance.now() - clickedAt)\n    assert(!changed.data.equals(first.data), 'the screenshot after the click differs from the baseline')\n    assert(near(changed.pixel(100, 75), YELLOW), 'the yellow quadrant stays where it was')\n    await until('the client to report the click', () => /clicked-at 300(\\.0+)? 225(\\.0+)?/.test(host.stdout()))\n    // Resize and scale reach the surfaceless output the same way as the nested one.\n    assert.equal(await control(host.socketPath, 'resize 320 240'), 'ok')\n    await until('the 320x240 capture', async () => { const image = await host.shot('resized'); return image.width === 320 && image.height === 240 && near(image.pixel(80, 60), YELLOW) && near(image.pixel(240, 180), GREEN) })\n    assert.equal(await control(host.socketPath, 'scale 2'), 'ok changed')\n    await until('the 640x480 capture at scale 2', async () => {\n      const image = await host.shot('scale-2')\n      return image.width === 640 && image.height === 480 && near(image.pixel(310, 230), YELLOW) && near(image.pixel(330, 250), GREEN)\n    })\n    // Recording renders and reads back off screen on its own timer, with no window.\n    const frames = join(host.directory, 'frames')\n    mkdirSync(frames)\n    assert.equal(await control(host.socketPath, 'record ' + frames + ' 20 bmp'), 'ok')\n    await wait(600)\n    const stopped = await control(host.socketPath, 'record stop')\n    assert.match(stopped, /^ok captured=/)\n    const captured = Number(/captured=(\\d+)/.exec(stopped)[1])\n    assert(captured >= 6 && readdirSync(frames).length >= 6, 'a 600 ms recording at 20 fps captured ' + captured + ' frames: ' + stopped)\n    // The log proves the path: the surfaceless EGL display, v4 feedback, and a client that really allocated dmabufs.\n    const log = host.stderr()\n    assert(/surfaceless EGL display opened/.test(log), 'no surfaceless EGL line in the log')\n    assert(/dmabuf: advertising v4 with modifier feedback/.test(log), 'no dmabuf v4 line in the log')\n    const dmabufBuffers = (log.match(/zwp_linux_buffer_params_v1[@#]\\d+\\.(create_immed|create)\\(/g) ?? []).length\n    assert(dmabufBuffers > 0, 'the client created no dmabuf buffers')\n    assert(!/winit backend init/.test(log), 'the nested window path ran')\n    writeFileSync(join(host.directory, 'compositor.log'), log)\n    const node = /render_node=Some\\(\"([^\"]+)\"\\)/.exec(log)?.[1] ?? 'unknown'\n    return 'render node ' + node + ', ' + dmabufBuffers + ' client dmabuf buffers, click to changed screenshot in ' + latency\n      + ' ms, recording captured ' + captured + ' frames'\n  } finally {\n    await finish(host).catch(() => host.session.kill())\n  }\n})\n\nawait check('windows lists a toplevel only once it takes pointer input: the wheel sent at the first listing is delivered', async () => {\n  // A client creates its toplevel, then needs tens to hundreds of milliseconds before its first buffer. Until that buffer no point\n  // of the screen belongs to the window, so a wheel there is refused. A driver that starts sending input when `windows` first lists\n  // a window must find the window ready; this polls fast enough to land in the gap if the list ever shows an unmapped toplevel.\n  const host = start({ name: 'listed', flags: ['--headless'], size: '400x300', scene: staticScene, env: withoutParent(baseEnvironment) })\n  try {\n    await until('the control socket', async () => (await control(host.socketPath, 'ping').catch(() => '')) === 'ok')\n    let listing = ''\n    const limit = performance.now() + 30000\n    while (!/^ok [1-9]/.test(listing)) {\n      assert(performance.now() < limit, 'no window was listed within 30 s: ' + listing)\n      listing = await control(host.socketPath, 'windows')\n      if (!/^ok [1-9]/.test(listing)) await wait(2)\n    }\n    const reply = await control(host.socketPath, 'wheel 200 150 0 1')\n    assert.equal(reply, 'ok', 'the first listing was \"' + listing + '\" and the wheel sent then was answered \"' + reply + '\"')\n    const refused = await control(host.socketPath, 'wheel 5000 5000 0 1')\n    assert(/^err no nested client surface at wheel position 5000,5000: /.test(refused) && refused.includes('nothing was sent to the client'), 'a wheel outside every window is refused with the reason: ' + refused)\n    return 'first listing \"' + listing.slice(0, 60) + '\", wheel answered ok'\n  } finally {\n    await finish(host).catch(() => host.session.kill())\n  }\n})\n\nawait check('frame pacing: the client gets frame callbacks at the output refresh rate and the screenshot is current', async () => {\n  const host = start({ name: 'pacing', flags: ['--headless'], size: '400x300', scene: animatedScene, env: withoutParent(baseEnvironment) })\n  try {\n    await until('the control socket', async () => (await control(host.socketPath, 'ping').catch(() => '')) === 'ok')\n    await until('the animated client', async () => near((await host.shot('first')).pixel(10, 10), BLUE) && /wl_callback[@#]\\d+\\.done\\(/.test(host.stderr()))\n    await wait(1000)\n    // Frame callbacks the client received, counted from its own protocol log over a timed window. winit asks for one callback\n    // per frame for its own redraw throttling beside the one Slint asks for, and the compositor answers both with the same\n    // timestamp, so ticks are the distinct timestamps.\n    const doneTimestamps = () => [...host.stderr().matchAll(/wl_callback[@#]\\d+\\.done\\((\\d+)\\)/g)].map(match => Number(match[1]))\n    const startedAt = performance.now()\n    const before = doneTimestamps().length\n    const beforeTicks = new Set(doneTimestamps()).size\n    // Screenshots inside the window: the moving square must be where the client last drew it.\n    const positions = []\n    for (let index = 0; index < 6; index++) {\n      const image = await host.shot('moving-' + index)\n      let column = -1\n      for (let x = 0; x < image.width; x++) if (near(image.pixel(x, 140), YELLOW)) { column = x; break }\n      positions.push(column)\n      await wait(300)\n    }\n    await wait(Math.max(0, 4000 - (performance.now() - startedAt)))\n    const seconds = (performance.now() - startedAt) / 1000\n    const timestamps = doneTimestamps()\n    const rate = (new Set(timestamps).size - beforeTicks) / seconds\n    const events = (timestamps.length - before) / seconds\n    assert(positions.every(column => column >= 0), 'the moving square was not found in every screenshot: ' + positions)\n    assert(new Set(positions).size >= 4, 'screenshots do not follow the client: square columns ' + positions)\n    assert(rate >= 55 && rate <= 62, 'frame callback rate ' + rate.toFixed(1) + ' per second; expected about 60')\n    return rate.toFixed(1) + ' frame ticks per second (' + events.toFixed(1) + ' wl_callback.done events per second) over ' + seconds.toFixed(1)\n      + ' s, square columns ' + positions.join(',')\n  } finally {\n    await finish(host).catch(() => host.session.kill())\n  }\n})\n\nawait check('no window reaches a parent: a decoy parent socket gets no connection', async () => {\n  const directory = join(evidence, 'decoy')\n  mkdirSync(directory)\n  const decoyPath = join(directory, 'wayland-decoy')\n  let connections = 0\n  const decoy = createServer(socket => { connections++; socket.destroy() })\n  await new Promise(resolve => decoy.listen(decoyPath, resolve))\n  const host = start({ name: 'decoy-session', flags: ['--headless'], size: '400x300', scene: staticScene, env: { ...baseEnvironment, WAYLAND_DISPLAY: decoyPath, DISPLAY: ':99' } })\n  try {\n    await until('the control socket', async () => (await control(host.socketPath, 'ping').catch(() => '')) === 'ok')\n    await until('the first client frame', async () => near((await host.shot('first')).pixel(100, 75), YELLOW))\n    await wait(500)\n    assert.equal(connections, 0, 'a client connected to the decoy parent socket')\n    assert(/stays unused/.test(host.stderr()), 'the log does not say the parent display stays unused')\n    return 'decoy parent accepted ' + connections + ' connections while the client drew'\n  } finally {\n    await finish(host).catch(() => host.session.kill())\n    decoy.close()\n  }\n})\n\nawait check('without the flag and without a display the start fails and names --headless', async () => {\n  const directory = join(evidence, 'no-flag')\n  mkdirSync(directory)\n  const session = spawn(binary, ['--size', '400x300', '--socket', join(directory, 'control.sock'), '--', 'slint-viewer', join(evidence, 'static', 'scene.slint')],\n    { env: withoutParent(baseEnvironment), stdio: ['ignore', 'pipe', 'pipe'] })\n  const errors = []\n  session.stderr.on('data', chunk => errors.push(chunk))\n  const code = await Promise.race([once(session, 'exit').then(([exitCode]) => exitCode), wait(15000).then(() => 'timeout')])\n  if (code === 'timeout') session.kill()\n  const text = Buffer.concat(errors).toString().replace(/\\x1b\\[[0-9;]*m/g, '')\n  writeFileSync(join(directory, 'compositor.log'), text)\n  assert.notEqual(code, 'timeout', 'the compositor kept running without a display')\n  assert.notEqual(code, 0, 'the compositor reported success without a display')\n  assert(text.includes('--headless'), 'the message does not name --headless: ' + text.slice(-400))\n  return 'exit ' + code + ', message names --headless'\n})\n\nconst failed = results.filter(result => !result.ok)\nconsole.log('Evidence: ' + evidence)\nif (failed.length > 0) {\n  for (const result of failed) console.log('FAILED ' + result.name + ': ' + result.message)\n  process.exit(1)\n}\nconsole.log('Headless mode verified: ' + results.length + ' checks passed')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "DISPLAY",
        "USER",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_CURRENT_DESKTOP",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_SESSION_TYPE",
        "XDG_STATE_HOME",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:inspect:headless-gpu
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="inspect.headless-gpu",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawn, spawnSync } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { mkdtempSync, mkdirSync, readFileSync, readdirSync, readlinkSync, writeFileSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\nconst { inflateSync } = await import('node:zlib')\nconst { createConnection } = await import('node:net')\nconst { setTimeout: wait } = await import('node:timers/promises')\nconst { default: assert } = await import('node:assert/strict')\nconst binary = process.env.NWS_BINARY ?? './target/release/monochromatic-nested-wayland-session'\nconst evidence = mkdtempSync(join(tmpdir(), 'nested-headless-gpu-'))\nconst parentVariables = ['WAYLAND_DISPLAY', 'WAYLAND_SOCKET', 'DISPLAY', 'XAUTHORITY']\nconst withoutParent = base => {\n  const copy = { ...base }\n  for (const name of parentVariables) delete copy[name]\n  return copy\n}\nconst until = async (label, probe, limit = 15000) => {\n  const started = performance.now()\n  while (performance.now() - started < limit) {\n    const value = await probe()\n    if (value) return value\n    await wait(25)\n  }\n  assert.fail('timed out waiting for ' + label)\n}\nconst control = (socketPath, line) => new Promise((resolve, reject) => {\n  const socket = createConnection(socketPath)\n  let reply = ''\n  socket.on('error', reject)\n  socket.on('data', chunk => {\n    reply += chunk\n    if (reply.includes('\\n')) { socket.end(); resolve(reply.trim()) }\n  })\n  socket.write(line + '\\n')\n})\n// PNG decoding with zlib only: 8-bit RGB or RGBA, all five scanline filters.\nconst decodePng = path => {\n  const bytes = readFileSync(path)\n  assert.equal(bytes.subarray(0, 8).toString('hex'), '89504e470d0a1a0a', path + ' is not a PNG')\n  let offset = 8\n  let header\n  const parts = []\n  while (offset < bytes.length) {\n    const length = bytes.readUInt32BE(offset)\n    const type = bytes.subarray(offset + 4, offset + 8).toString('latin1')\n    const body = bytes.subarray(offset + 8, offset + 8 + length)\n    if (type === 'IHDR') header = { width: body.readUInt32BE(0), height: body.readUInt32BE(4), depth: body[8], color: body[9] }\n    if (type === 'IDAT') parts.push(body)\n    offset += 12 + length\n  }\n  const channels = header.color === 6 ? 4 : 3\n  const raw = inflateSync(Buffer.concat(parts))\n  const stride = header.width * channels\n  const data = Buffer.alloc(stride * header.height)\n  for (let row = 0; row < header.height; row++) {\n    const filter = raw[row * (stride + 1)]\n    for (let index = 0; index < stride; index++) {\n      const value = raw[row * (stride + 1) + 1 + index]\n      const left = index >= channels ? data[row * stride + index - channels] : 0\n      const up = row > 0 ? data[(row - 1) * stride + index] : 0\n      const upLeft = row > 0 && index >= channels ? data[(row - 1) * stride + index - channels] : 0\n      let predicted = 0\n      if (filter === 1) predicted = left\n      else if (filter === 2) predicted = up\n      else if (filter === 3) predicted = (left + up) >> 1\n      else if (filter === 4) {\n        const estimate = left + up - upLeft\n        const distances = [Math.abs(estimate - left), Math.abs(estimate - up), Math.abs(estimate - upLeft)]\n        predicted = [left, up, upLeft][distances.indexOf(Math.min(...distances))]\n      }\n      data[row * stride + index] = (value + predicted) & 255\n    }\n  }\n  const pixel = (x, y) => [...data.subarray(y * stride + x * channels, y * stride + x * channels + 3)]\n  return { width: header.width, height: header.height, pixel, data }\n}\nconst near = (actual, expected, tolerance = 12) => actual.every((value, index) => Math.abs(value - expected[index]) <= tolerance)\nconst YELLOW = [0xe0, 0xc0, 0x40]\nconst BLUE = [0x20, 0x40, 0x60]\nconst GREEN = [0x40, 0xc0, 0x60]\n// A static scene: yellow top-left quadrant on blue; a click turns the bottom-right quadrant green.\nconst staticScene = [\n  'export component Scene inherits Window {',\n  '    property <bool> pressed: false;',\n  '    background: #204060;',\n  '    Rectangle { x: 0px; y: 0px; width: root.width / 2; height: root.height / 2; background: #e0c040; }',\n  '    Rectangle { x: root.width / 2; y: root.height / 2; width: root.width / 2; height: root.height / 2; background: root.pressed ? #40c060 : #204060; }',\n  '    TouchArea { clicked => { root.pressed = true; } }',\n  '}',\n  '',\n].join('\\n')\n// Isolation for the fallback cases: bwrap with an empty /dev/dri in a private mount view hides every render node from the\n// compositor and the hosted client, as on a machine with no GPU. The host's /dev/dri is not changed.\n// Every session also runs in a private network namespace (--unshare-net), so neither the compositor nor the hosted client can\n// reach any network; the Wayland, control and bus sockets are filesystem paths and keep working.\nconst isolated = ['bwrap', '--dev-bind', '/', '/', '--unshare-net']\nconst noGpu = [...isolated, '--tmpfs', '/dev/dri']\nconst children = pid => {\n  // Every process whose parent chain leads to pid, read from /proc (the stat parent field follows the closing parenthesis).\n  const parents = new Map()\n  for (const entry of readdirSync('/proc').filter(name => /^\\d+$/.test(name))) {\n    try { parents.set(Number(entry), Number(readFileSync('/proc/' + entry + '/stat', 'latin1').replace(/^.*\\) \\S+ /, '').split(' ')[0])) } catch {}\n  }\n  const found = []\n  let frontier = [pid]\n  while (frontier.length > 0) {\n    frontier = [...parents].filter(([, parent]) => frontier.includes(parent)).map(([child]) => child)\n    found.push(...frontier)\n  }\n  return found\n}\nconst viewerPid = pid => children(pid).find(child => {\n  try { return readFileSync('/proc/' + child + '/cmdline', 'latin1').startsWith('slint-viewer') } catch { return false }\n})\nconst driNodes = pid => readdirSync('/proc/' + pid + '/fd').flatMap(fd => {\n  try { const target = readlinkSync('/proc/' + pid + '/fd/' + fd); return target.startsWith('/dev/dri/') ? [target] : [] } catch { return [] }\n})\nconst clientVariable = (pid, name) => {\n  const entry = readFileSync('/proc/' + pid + '/environ', 'latin1').split('\\0').find(text => text.startsWith(name + '='))\n  return entry === undefined ? undefined : entry.slice(name.length + 1)\n}\nconst start = ({ name, flags, env, wrap = isolated }) => {\n  const directory = join(evidence, name)\n  mkdirSync(directory)\n  const socketPath = join(directory, 'control.sock')\n  const scenePath = join(directory, 'scene.slint')\n  writeFileSync(scenePath, staticScene)\n  const command = [...wrap, binary, ...flags, '--size', '400x300', '--socket', socketPath, '--', 'slint-viewer', scenePath]\n  const session = spawn(command[0], command.slice(1), { env, stdio: ['ignore', 'pipe', 'pipe'] })\n  const log = []\n  session.stderr.on('data', chunk => log.push(chunk))\n  const exited = once(session, 'exit').then(([code]) => code)\n  return {\n    directory, socketPath, session, exited,\n    stderr: () => Buffer.concat(log).toString().replace(/\\x1b\\[[0-9;]*m/g, ''),\n    shot: async label => {\n      const path = join(directory, label + '.png')\n      assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')\n      return decodePng(path)\n    },\n  }\n}\nconst finish = async host => {\n  assert.equal(await control(host.socketPath, 'quit'), 'ok')\n  const code = await Promise.race([host.exited, wait(10000).then(() => 'timeout')])\n  assert.equal(code, 0, 'the compositor exits 0 after quit (got ' + code + ')')\n}\n// Runs a start that must fail and returns its exit code and error text.\nconst failingStart = async ({ name, flags, env, wrap = isolated }) => {\n  const directory = join(evidence, name)\n  mkdirSync(directory)\n  const command = [...wrap, binary, ...flags, '--size', '400x300', '--socket', join(directory, 'control.sock'), '--', 'slint-viewer', join(evidence, 'static-scene.slint')]\n  const session = spawn(command[0], command.slice(1), { env, stdio: ['ignore', 'pipe', 'pipe'] })\n  const errors = []\n  session.stderr.on('data', chunk => errors.push(chunk))\n  const code = await Promise.race([once(session, 'exit').then(([exitCode]) => exitCode), wait(20000).then(() => 'timeout')])\n  if (code === 'timeout') session.kill()\n  const text = Buffer.concat(errors).toString().replace(/\\x1b\\[[0-9;]*m/g, '')\n  writeFileSync(join(directory, 'compositor.log'), text)\n  assert.notEqual(code, 'timeout', 'the compositor kept running')\n  assert.notEqual(code, 0, 'the compositor reported success')\n  return { code, text }\n}\nwriteFileSync(join(evidence, 'static-scene.slint'), staticScene)\nconst baseEnvironment = { ...process.env, SLINT_BACKEND: 'winit-femtovg', WAYLAND_DEBUG: 'client' }\ndelete baseEnvironment.DRI_PRIME\ndelete baseEnvironment.LIBGL_ALWAYS_SOFTWARE\nconst results = []\nconst check = async (name, body) => {\n  try {\n    const detail = await body()\n    results.push({ name, ok: true })\n    console.log('PASS ' + name + (detail ? ': ' + detail : ''))\n  } catch (error) {\n    results.push({ name, ok: false, message: String(error.message ?? error) })\n    console.log('FAIL ' + name + ': ' + String(error.message ?? error))\n  }\n}\nconst GPU_ANSWER = /^ok device=(\\S+) choice=(\\S+) fallback=(yes|no) renderer=(.*)$/\n\n// What this host offers, from the tool's own listing.\nconst listed = spawnSync(binary, ['--list-gpus'], { env: withoutParent(baseEnvironment), encoding: 'utf8' })\nwriteFileSync(join(evidence, 'list-gpus.txt'), listed.stdout + listed.stderr)\nconsole.log('--list-gpus (exit ' + listed.status + '):\\n' + listed.stdout)\nconst devices = listed.stdout.split('\\n').flatMap(line => {\n  const match = /^(\\/dev\\/dri\\/renderD\\d+|software) .*renderer=(.*)$/.exec(line)\n  return match ? [{ choice: match[1], renderer: match[2] }] : []\n})\nconst autoUses = /^auto uses: (\\S+) \\((.*)\\)$/m.exec(listed.stdout)\n\n// One hosted session on a chosen device: frames reach the screenshot, a click changes it, and the client renders on that device.\nconst exerciseSession = async ({ name, flags, env, wrap, expectDevice, expectChoice, expectFallback, expectRenderer, expectLogs }) => {\n  const host = start({ name, flags, env, wrap })\n  try {\n    await until('the control socket', async () => (await control(host.socketPath, 'ping').catch(() => '')) === 'ok')\n    const empty = await host.shot('empty')\n    assert(near(empty.pixel(200, 150), [0x1a, 0x1a, 0x1a], 2), 'before the client commits, the screen is the clear color: ' + empty.pixel(200, 150))\n    await until('the first client frame', async () => near((await host.shot('first')).pixel(100, 75), YELLOW))\n    await wait(400)\n    const first = await host.shot('baseline')\n    assert(near(first.pixel(100, 75), YELLOW) && near(first.pixel(300, 75), BLUE) && near(first.pixel(300, 225), BLUE), 'the client frame is in the screenshot')\n    assert.equal(await control(host.socketPath, 'click 300 225'), 'ok')\n    let changed\n    await until('the screenshot to show the click', async () => { changed = await host.shot('after-click'); return near(changed.pixel(300, 225), GREEN) })\n    assert(!changed.data.equals(first.data), 'the click changed the screenshot')\n    const answer = GPU_ANSWER.exec(await control(host.socketPath, 'gpu'))\n    assert(answer, 'the gpu answer has the documented shape')\n    assert.equal(answer[1], expectDevice, 'gpu answer device is ' + answer[1] + ', expected ' + expectDevice)\n    assert.equal(answer[2], expectChoice, 'gpu answer choice is ' + answer[2] + ', expected ' + expectChoice)\n    assert.equal(answer[3], expectFallback, 'gpu answer fallback is ' + answer[3] + ', expected ' + expectFallback)\n    if (expectRenderer) assert.equal(answer[4], expectRenderer, 'gpu answer renderer is \"' + answer[4] + '\", --list-gpus said \"' + expectRenderer + '\"')\n    const pid = await until('the hosted client process', () => viewerPid(host.session.pid))\n    const nodes = [...new Set(driNodes(pid))]\n    // The hosted client has no network: its namespace holds the loopback interface only.\n    const interfaces = readFileSync('/proc/' + pid + '/net/dev', 'latin1').split('\\n').slice(2).map(line => line.split(':')[0].trim()).filter(Boolean)\n    assert.deepEqual(interfaces, ['lo'], 'the client sees network interfaces besides loopback: ' + interfaces)\n    if (expectDevice === 'software') {\n      assert.deepEqual(nodes, [], 'the client opened no DRM node while rendering in software')\n      assert.equal(clientVariable(pid, 'LIBGL_ALWAYS_SOFTWARE'), '1', 'the client environment has LIBGL_ALWAYS_SOFTWARE=' + clientVariable(pid, 'LIBGL_ALWAYS_SOFTWARE') + ', expected 1')\n    } else {\n      assert(nodes.length > 0, 'the client opened a DRM node')\n      assert.deepEqual(nodes.filter(node => node !== expectDevice), [], 'the client opened a node other than ' + expectDevice + ': ' + nodes)\n    }\n    const log = host.stderr()\n    const dmabufBuffers = (log.match(/zwp_linux_buffer_params_v1[@#]\\d+\\.(create_immed|create)\\(/g) ?? []).length\n    const shmBuffers = (log.match(/wl_shm_pool[@#]\\d+\\.create_buffer\\(/g) ?? []).length\n    if (expectDevice === 'software') assert(dmabufBuffers === 0 && shmBuffers > 0, 'software client uses wl_shm buffers only: dmabuf ' + dmabufBuffers + ', shm ' + shmBuffers)\n    else assert(dmabufBuffers > 0, 'the client created dmabuf buffers on the GPU')\n    for (const pattern of expectLogs ?? []) assert(pattern.test(log), 'the compositor log lacks ' + pattern)\n    writeFileSync(join(host.directory, 'compositor.log'), log)\n    return 'device ' + answer[1] + ', renderer \"' + answer[4] + '\", client DRM nodes [' + nodes.join(' ') + '], dmabuf buffers ' + dmabufBuffers\n      + ', shm buffers ' + shmBuffers + ', first frame and the click reached the screenshots'\n  } finally {\n    await finish(host).catch(() => host.session.kill())\n  }\n}\n\nawait check('--list-gpus names a usable device and the one auto uses', async () => {\n  assert.equal(listed.status, 0, '--list-gpus exits 0')\n  assert(devices.length > 0, 'the listing has at least one usable device')\n  assert(autoUses, 'the listing names the device auto uses')\n  return devices.map(device => device.choice).join(', ') + '; auto uses ' + autoUses[1]\n})\n\nfor (const device of devices) {\n  // DRI_PRIME is set in the compositor's environment on purpose: it moves a client to another GPU unless the\n  // compositor removes it from the child's environment, and the client must still use the chosen device.\n  const env = withoutParent({ ...baseEnvironment, DRI_PRIME: '1' })\n  await check('--gpu ' + device.choice + ': client frames reach the screenshot, a click changes it, and the client renders on the same device', () => exerciseSession({\n    name: 'gpu-' + device.choice.replace(/\\W+/g, '-'),\n    flags: ['--headless', '--gpu', device.choice], env,\n    expectDevice: device.choice, expectChoice: device.choice, expectFallback: 'no', expectRenderer: device.renderer,\n  }))\n}\n\nif (autoUses) {\n  await check('auto (no --gpu) keeps the default device and reports it', () => exerciseSession({\n    name: 'auto', flags: ['--headless'], env: withoutParent(baseEnvironment),\n    expectDevice: autoUses[1], expectChoice: 'auto', expectFallback: 'no', expectRenderer: autoUses[2],\n    expectLogs: [/headless: rendering on this device/],\n  }))\n}\n\nawait check('auto with no GPU visible falls back to software, logs why, and the client renders in software', () => exerciseSession({\n  name: 'fallback-software', flags: ['--headless'], env: withoutParent(baseEnvironment), wrap: noGpu,\n  expectDevice: 'software', expectChoice: 'auto', expectFallback: 'yes',\n  expectLogs: [/headless: auto fell back because earlier devices could not be used/, /Mesa chose the software rasterizer/],\n}))\n\nawait check('--gpu software with no GPU visible works and does not count as a fallback', () => exerciseSession({\n  name: 'explicit-software-no-gpu', flags: ['--headless', '--gpu', 'software'], env: withoutParent(baseEnvironment), wrap: noGpu,\n  expectDevice: 'software', expectChoice: 'software', expectFallback: 'no',\n}))\n\nawait check('an explicit render node never falls back: with no GPU visible the start fails naming the node', async () => {\n  const { code, text } = await failingStart({ name: 'explicit-node-no-gpu', flags: ['--headless', '--gpu', '/dev/dri/renderD128'], env: withoutParent(baseEnvironment), wrap: noGpu })\n  assert(text.includes('--gpu /dev/dri/renderD128 cannot be used'), 'the message names the node: ' + text.slice(-500))\n  assert(text.includes('never falls back'), 'the message says an explicit choice never falls back')\n  assert(!/headless: rendering on this device/.test(text), 'no device was used')\n  return 'exit ' + code\n})\n\nawait check('auto with every device unusable fails and lists every attempt', async () => {\n  // GALLIUM_DRIVER names a driver that does not exist, which makes Mesa's software device fail to initialize as well.\n  const { code, text } = await failingStart({ name: 'nothing-usable', flags: ['--headless'], env: withoutParent({ ...baseEnvironment, GALLIUM_DRIVER: 'no-such-driver' }), wrap: noGpu })\n  // The error message itself starts at the last \"Error: \" line; the compositor's own log lines above it name the attempts too.\n  const message = text.slice(text.lastIndexOf('Error: '))\n  for (const expected of [\"Mesa's default render node: \", 'the software renderer (llvmpipe): ', 'never falls back', 'Choices: auto, software']) {\n    assert(message.includes(expected), 'the message lacks \"' + expected + '\": ' + message.slice(-700))\n  }\n  return 'exit ' + code\n})\n\nawait check('bad choices fail before any session starts, and the messages name the way forward', async () => {\n  const plain = withoutParent(baseEnvironment)\n  const nested = await failingStart({ name: 'gpu-without-headless', flags: ['--gpu', 'software'], env: plain })\n  assert(nested.text.includes('--gpu is only valid together with --headless') && nested.text.includes('parent'), 'without --headless: ' + nested.text.slice(-400))\n  assert.equal(nested.code, 1)\n  const word = await failingStart({ name: 'gpu-bad-word', flags: ['--headless', '--gpu', 'amd'], env: plain })\n  assert(word.text.includes('auto, software') && word.text.includes('--list-gpus'), 'bad word: ' + word.text.slice(-400))\n  const notDrm = await failingStart({ name: 'gpu-not-drm', flags: ['--headless', '--gpu', '/dev/null'], env: plain })\n  assert(notDrm.text.includes('/dev/null is not a DRM device node') && notDrm.text.includes('Choices: auto, software'), '/dev/null: ' + notDrm.text.slice(-500))\n  const card = readdirSync('/dev/dri').find(entry => /^card\\d+$/.test(entry))\n  if (card) {\n    const primary = await failingStart({ name: 'gpu-primary-node', flags: ['--headless', '--gpu', '/dev/dri/' + card], env: plain })\n    assert(primary.text.includes('not a render node') && primary.text.includes('use its render node'), 'primary node: ' + primary.text.slice(-500))\n  }\n  return 'four messages checked' + (card ? ' plus the primary node ' + card : '')\n})\n\nconst failed = results.filter(result => !result.ok)\nconsole.log('Evidence: ' + evidence)\nif (failed.length > 0) {\n  for (const result of failed) console.log('FAILED ' + result.name + ': ' + result.message)\n  process.exit(1)\n}\nconsole.log('Headless GPU choice verified: ' + results.length + ' checks passed')",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:slint-viewer"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "pants-tasks.json",
        "src/**",
        "tests/**",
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
        "../../speed-comparison-in-turns/core-rust/Cargo.lock",
        "../../speed-comparison-in-turns/core-rust/Cargo.toml",
        "../../speed-comparison-in-turns/core-rust/LICENSES/**",
        "../../speed-comparison-in-turns/core-rust/README.md",
        "../../speed-comparison-in-turns/core-rust/src/**",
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
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "DISPLAY",
        "USER",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_CURRENT_DESKTOP",
        "XDG_DATA_DIRS",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_SESSION_TYPE",
        "XDG_STATE_HOME",
    ],
    timeout=900,
    log_output=True,
)

# task //package/nested-wayland-session/cli:release
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release",
    command="exec node ../../crate-release/cli/bin/dispatch-release.ts --crate monochromatic-nested-wayland-session \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/nested-wayland-session/cli:release:wait
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release.wait",
    command="exec node ../../crate-release/cli/bin/await-release.ts --crate monochromatic-nested-wayland-session \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["open-file-kept-in-reserve/core-rust"], for_own_checks=["config/typescript", "speed-comparison-in-turns/core-rust", "terminal-recording/recorder", "test-harness/a-server-always-takes-connections-rust", "test-harness/empty-home-rust"])
check_script("check.clippy", """
const { execFileSync } = await import('node:child_process')
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && pkgConfigOk()
const IMAGE = 'localhost/monochromatic/nested-wayland-session'
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the
// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.
const cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')
const baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')
const rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')
const nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless
// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container
// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.
const { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
const { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)
const containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }
const containerCargo = (cargoArgs) => {
  const containerImageBuild = () => {
    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]
    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')
    // The shared image builder mounts the pacman wrapper that tries another mirror.
    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
  }
  containerImageBuild()
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }

runCargo(['clippy', '--release', '--all-targets', '--', '-D', 'warnings'])
""", sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"])
check_rustfmt()
check_script("check.test", """
const { execFileSync } = await import('node:child_process')
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && pkgConfigOk()
const IMAGE = 'localhost/monochromatic/nested-wayland-session'
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the
// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.
const cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')
const baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')
const rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')
const nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless
// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container
// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.
const { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
const { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)
const containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }
const containerCargo = (cargoArgs) => {
  const containerImageBuild = () => {
    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]
    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')
    // The shared image builder mounts the pacman wrapper that tries another mirror.
    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
  }
  containerImageBuild()
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }

runCargo(['nextest', 'run'])
""", sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"])
check_script("check.lint", """
const { execFileSync } = await import('node:child_process')
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && pkgConfigOk()
const IMAGE = 'localhost/monochromatic/nested-wayland-session'
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the
// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.
const cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')
const baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')
const rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')
const nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless
// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container
// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.
const { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
const { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)
const containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }
const containerCargo = (cargoArgs) => {
  const containerImageBuild = () => {
    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]
    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')
    // The shared image builder mounts the pacman wrapper that tries another mirror.
    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
  }
  containerImageBuild()
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }

runCargo(['check'])
""", sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"])
check_script("check.test.all", """
const { execFileSync } = await import('node:child_process')
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && pkgConfigOk()
const IMAGE = 'localhost/monochromatic/nested-wayland-session'
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the
// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.
const cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')
const baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')
const rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')
const nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless
// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container
// takes 2 GiB, 2 CPUs and 1024 processes (concurrent real-Orca tests peaked at 572 tasks on 2026-12-22; 512 starved Firefox), and the image build the same memory and CPUs.
const { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
const { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)
const containerBound = { memory: '2g', cpus: 2, pidsLimit: 1024 }
const containerCargo = (cargoArgs) => {
  const containerImageBuild = () => {
    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]
    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')
    // The shared image builder mounts the pacman wrapper that tries another mirror.
    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
  }
  containerImageBuild()
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }

runCargo(['nextest', 'run', '--no-fail-fast'])
""", sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"], at_night=True)
check_script("check.inspect.clipboard", """
const { execFileSync } = await import('node:child_process')
const client = async () => {
  const { spawn, spawnSync } = await import('node:child_process')
  const { once } = await import('node:events')
  const { setTimeout: wait } = await import('node:timers/promises')
  const { default: assert } = await import('node:assert/strict')
  assert(process.env.WAYLAND_DISPLAY)
  assert.notEqual(process.env.WAYLAND_DISPLAY, process.argv[1])
  assert.equal(process.env.WAYLAND_SOCKET, undefined)
  assert.equal(process.env.DISPLAY, undefined)
  assert.equal(process.env.XAUTHORITY, undefined)
  const primary = spawnSync('wl-paste', ['--primary', '--list-types'], { timeout: 1000 })
  assert.equal(primary.status, 1)
  assert.match(primary.stderr.toString(), /does not seem to support primary selection/)
  const fixtures = [
    { mime: 'text/plain;charset=utf-8', bytes: Buffer.from('Nested clipboard: 猫 é') },
    { mime: 'application/octet-stream', bytes: Buffer.from([0, 1, 127, 128, 255, 10]) },
    { mime: 'application/octet-stream', bytes: Buffer.alloc(2 * 1024 * 1024, 0xa5), abrupt: true },
  ]
  for (const fixture of fixtures) {
    const producer = spawn('wl-copy', ['--foreground', '--type', fixture.mime], { stdio: ['pipe', 'ignore', 'pipe'] })
    const exited = once(producer, 'exit')
    const errors = []
    producer.stderr.on('data', chunk => errors.push(chunk))
    const deadline = setTimeout(() => producer.kill(), 5000)
    producer.stdin.end(fixture.bytes)
    try {
      let transferred = false
      const started = performance.now()
      for (let attempt = 0; attempt < 30 && performance.now() - started < 3000; attempt++) {
        const result = spawnSync('wl-paste', ['--no-newline', '--type', fixture.mime], {
          env: { ...process.env, WAYLAND_DEBUG: 'client' }, timeout: 500, maxBuffer: 4 * 1024 * 1024,
        })
        if (result.status === 0) {
          assert.deepEqual(result.stdout, fixture.bytes)
          const protocol = result.stderr.toString()
          assert(protocol.includes('zwlr_data_control_manager_v1'))
          assert(protocol.includes('ext_data_control_manager_v1'))
          transferred = true
          break
        }
        await wait(20)
      }
      assert(transferred, 'nested clipboard did not serve ' + fixture.mime)
      if (fixture.abrupt) {
        producer.kill('SIGKILL')
      } else {
        const cleared = spawnSync('wl-copy', ['--clear'], { timeout: 1000 })
        assert.equal(cleared.status, 0)
      }
      const [code, signal] = await exited
      assert.equal(code, fixture.abrupt ? null : 0, 'clipboard source must reach the expected shutdown state')
      assert.equal(signal, fixture.abrupt ? 'SIGKILL' : null)
      const empty = spawnSync('wl-paste', ['--list-types'], { timeout: 1000 })
      assert.equal(empty.status, 1)
      assert.match(empty.stderr.toString(), /Nothing is copied/)
      assert.equal(Buffer.concat(errors).length, 0, 'clipboard source shutdown must not emit errors')
      console.log('Nested clipboard verified: ' + fixture.mime + ', ' + fixture.bytes.length + ' bytes, ' + (fixture.abrupt ? 'abrupt owner disconnect' : 'clear and clean source exit'))
    } finally {
      clearTimeout(deadline)
      if (producer.exitCode === null && producer.signalCode === null) producer.kill()
      await exited
    }
  }
}
execFileSync('./target/release/monochromatic-nested-wayland-session', [
  '--headless', '--gpu', 'software', '--size', '480x320', '--', 'node', '--input-type=module', '-e',
  'await (' + client.toString() + ')()', '--', process.env.WAYLAND_DISPLAY ?? '',
], { stdio: 'inherit' })
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CURRENT_DESKTOP", "XDG_DATA_DIRS", "XDG_DATA_HOME", "XDG_SESSION_TYPE"])
check_script("check.inspect.color-scheme", r"""
const { spawn, spawnSync } = await import('node:child_process')
const { once } = await import('node:events')
const { mkdtempSync, writeFileSync } = await import('node:fs')
const { tmpdir } = await import('node:os')
const { join } = await import('node:path')
const { setTimeout: wait } = await import('node:timers/promises')
const { default: assert } = await import('node:assert/strict')
// Runs inside the nested session as the hosted command.
const client = async () => {
  const { spawn, spawnSync } = await import('node:child_process')
  const { once } = await import('node:events')
  const { createConnection } = await import('node:net')
  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')
  const { join } = await import('node:path')
  const { createHash } = await import('node:crypto')
  const { setTimeout: wait } = await import('node:timers/promises')
  const { default: assert } = await import('node:assert/strict')
  // Time for the client to draw and commit after it reports a value.
  const settle = 400
  const until = async (label, probe, limit = 10000) => {
    const started = performance.now()
    while (performance.now() - started < limit) {
      const value = probe()
      if (value) return value
      await wait(25)
    }
    assert.fail('timed out waiting for ' + label)
  }
  const control = (socketPath, line) => new Promise((resolve, reject) => {
    const socket = createConnection(socketPath)
    let reply = ''
    socket.on('error', reject)
    socket.on('data', chunk => {
      reply += chunk
      if (reply.includes('\n')) { socket.end(); resolve(reply.trim()) }
    })
    socket.write(line + '\n')
  })
  const startViewer = evidence => {
    const scene = join(evidence, 'scene.slint')
    writeFileSync(scene, [
      'import { Palette } from "std-widgets.slint";',
      'export component Scene inherits Window {',
      '    callback scheme-seen(string);',
      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? "dark"',
      '        : Palette.color-scheme == ColorScheme.light ? "light" : "unknown";',
      '    background: Palette.background;',
      '    init => { root.scheme-seen(root.scheme); }',
      '    changed scheme => { root.scheme-seen(root.scheme); }',
      '    Text {',
      '        text: "Palette.color-scheme: " + root.scheme;',
      '        color: Palette.foreground;',
      '        font-size: 28px;',
      '    }',
      '}',
      '',
    ].join('\n'))
    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })
    const output = []
    viewer.stdout.on('data', chunk => output.push(chunk))
    const reported = () => Buffer.concat(output).toString()
    const seen = () => reported().split('\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))
    const stop = async () => {
      viewer.kill()
      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
    }
    return { reported, seen, stop }
  }
  const screenshot = async (socketPath, evidence, name) => {
    const path = join(evidence, name + '.png')
    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')
    return createHash('sha256').update(readFileSync(path)).digest('hex')
  }
  // The toolkit reports its first value before its first frame is committed, so poll until
  // the screenshot stops being the empty screen captured before the client started.
  const firstFrame = async (socketPath, evidence, emptyHash) => {
    const started = performance.now()
    while (performance.now() - started < 10000) {
      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return
      await wait(50)
    }
    assert.fail('timed out waiting for the client to commit its first frame')
  }

  const [hostDisplay, decoyAddress, socketPath, evidence] = process.argv.slice(1)
  const privateAddress = process.env.DBUS_SESSION_BUS_ADDRESS ?? String()
  assert(process.env.WAYLAND_DISPLAY)
  assert.notEqual(process.env.WAYLAND_DISPLAY, hostDisplay)
  assert.equal(process.env.DISPLAY, undefined)
  assert.match(privateAddress, /monochromatic-nested-wayland-session-/)
  assert.notEqual(privateAddress, decoyAddress)
  assert.equal(process.env.DBUS_STARTER_ADDRESS, undefined)
  const portal = ['--session', '--dest', 'org.freedesktop.portal.Desktop', '--object-path', '/org/freedesktop/portal/desktop']
  const served = () => {
    const result = spawnSync('gdbus', ['call', ...portal, '--method', 'org.freedesktop.portal.Settings.ReadOne', 'org.freedesktop.appearance', 'color-scheme'], { timeout: 3000 })
    assert.equal(result.status, 0, result.stderr.toString())
    return result.stdout.toString().trim()
  }
  // Bus-level observer: every signal the private portal emits, in order.
  const monitor = spawn('gdbus', ['monitor', ...portal], { stdio: ['ignore', 'pipe', 'inherit'] })
  const monitorOutput = []
  monitor.stdout.on('data', chunk => monitorOutput.push(chunk))
  const monitored = () => Buffer.concat(monitorOutput).toString()
  const signals = () => monitored().split('\n').filter(line => line.includes('SettingChanged'))
  // Mean luminance of one background pixel in the last frame of a short recording.
  const frame = async name => {
    const directory = join(evidence, 'frames-' + name)
    mkdirSync(directory)
    assert.equal(await control(socketPath, 'record ' + directory + ' 20 bmp'), 'ok')
    await wait(500)
    assert.match(await control(socketPath, 'record stop'), /^ok captured=/)
    const bytes = readFileSync(join(directory, readdirSync(directory).sort().at(-1)))
    const pixel = bytes.readUInt32LE(10) + 4 * 9
    return (bytes[pixel] + bytes[pixel + 1] + bytes[pixel + 2]) / 3
  }
  const empty = await screenshot(socketPath, evidence, 'empty')
  // Toolkit-level observer: Slint reports each Palette.color-scheme value it applies.
  const viewer = startViewer(evidence)
  const { seen } = viewer
  try {
    await until('the bus monitor to attach', () => monitored().includes('Monitoring signals'))
    await until('Slint to apply the startup scheme', () => seen().at(-1) === 'dark')
    assert.equal(served(), '(<uint32 1>,)')
    const startup = seen().length

    // Phase one never records, so each screenshot shows only what the client committed unprompted.
    await firstFrame(socketPath, evidence, empty)
    await wait(settle)
    const darkShot = await screenshot(socketPath, evidence, 'dark')
    // Negative control: the value already served changes nothing and emits nothing.
    assert.equal(await control(socketPath, 'color-scheme dark'), 'ok unchanged')
    // Positive control: a real change reaches the bus monitor and the toolkit.
    assert.equal(await control(socketPath, 'color-scheme light'), 'ok changed')
    await until('Slint to apply light', () => seen().at(-1) === 'light')
    await until('the light signal', () => signals().length >= 1)
    assert.equal(served(), '(<uint32 2>,)')
    await wait(settle)
    const lightShot = await screenshot(socketPath, evidence, 'light')
    assert.notEqual(lightShot, darkShot, 'screenshot did not change after the switch to light')

    assert.equal(await control(socketPath, 'color-scheme light'), 'ok unchanged')
    assert.equal(await control(socketPath, 'color-scheme dark'), 'ok changed')
    await until('Slint to apply dark again', () => seen().length === startup + 2 && seen().at(-1) === 'dark')
    await until('the dark signal', () => signals().length >= 2)
    assert.equal(served(), '(<uint32 1>,)')
    await wait(settle)
    const darkAgainShot = await screenshot(socketPath, evidence, 'dark-again')
    assert.notEqual(darkAgainShot, lightShot, 'screenshot did not change after the switch back to dark')
    assert.equal(darkAgainShot, darkShot, 'the first dark screenshot was not the frame the client shows for dark')

    // Signals arrive in order, so exactly these two prove both unchanged requests emitted nothing.
    assert.deepEqual(signals().map(line => line.replace(/^.*SettingChanged /, String())), [
      "('org.freedesktop.appearance', 'color-scheme', <uint32 2>)",
      "('org.freedesktop.appearance', 'color-scheme', <uint32 1>)",
    ])
    assert.deepEqual(seen().slice(startup), ['light', 'dark'])
    assert.match(await control(socketPath, 'color-scheme system'), /^err color-scheme value must be dark or light/)

    // Phase two reads pixels from recorded frames, an independent capture path.
    const darkLuminance = await frame('dark')
    assert(darkLuminance < 96, 'dark frame luminance ' + darkLuminance)
    assert.equal(await control(socketPath, 'color-scheme light'), 'ok changed')
    await until('Slint to apply light again', () => seen().at(-1) === 'light')
    const lightLuminance = await frame('light')
    assert(lightLuminance > 160, 'light frame luminance ' + lightLuminance)

    writeFileSync(join(evidence, 'private-bus-monitor.log'), monitored())
    writeFileSync(join(evidence, 'slint-seen.log'), viewer.reported())
    console.log('Slint observed: ' + seen().join(' -> '))
    console.log('Private bus signals: ' + signals().length + '; the two unchanged requests emitted none')
    console.log('Screenshots without recording: dark ' + darkShot.slice(0, 12) + ', light ' + lightShot.slice(0, 12) + ', dark ' + darkAgainShot.slice(0, 12))
    console.log('Recorded frame luminance: dark ' + darkLuminance + ', light ' + lightLuminance)
  } finally {
    monitor.kill()
    await viewer.stop()
  }
}
const evidence = mkdtempSync(join(tmpdir(), 'nested-color-scheme-'))
const socketPath = join(evidence, 'control.sock')
// A disposable decoy stands in for the host session bus in the compositor's own environment.
const decoyAddress = 'unix:path=' + join(evidence, 'decoy-bus')
const decoy = spawn('dbus-daemon', ['--session', '--nofork', '--nopidfile', '--nosyslog', '--print-address=1', '--address=' + decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })
let failure
try {
  await once(decoy.stdout, 'data')
  const watcher = spawn('dbus-monitor', ['--address', decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })
  const watcherOutput = []
  watcher.stdout.on('data', chunk => watcherOutput.push(chunk))
  const watched = () => Buffer.concat(watcherOutput).toString()
  const untilWatched = async text => {
    const started = performance.now()
    while (!watched().includes(text) && performance.now() - started < 3000) await wait(25)
    assert(watched().includes(text), 'decoy session bus watcher did not report ' + text)
  }
  try {
    await untilWatched('NameAcquired')
    const session = spawn('./target/release/monochromatic-nested-wayland-session', [
      '--headless', '--gpu', 'software', '--size', '640x240', '--socket', socketPath, '--color-scheme', 'dark', '--',
      'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--',
      process.env.WAYLAND_DISPLAY ?? String(), decoyAddress, socketPath, evidence,
    ], { stdio: 'inherit', env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress } })
    const [code] = await once(session, 'exit')
    assert.equal(code, 0, 'nested color-scheme client failed')
    // Positive control: the watcher must see a deliberate environment-addressed connection.
    const sentinel = spawnSync('dbus-send', ['--session', '--type=signal', '/sentinel', 'org.example.Sentinel.Ping'], {
      timeout: 3000, env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress },
    })
    assert.equal(sentinel.status, 0, sentinel.stderr.toString())
    await untilWatched('member=Ping')
    writeFileSync(join(evidence, 'decoy-session-bus.log'), watched())
    // Every connection must call Hello first, so one Hello before the sentinel signal is the sentinel itself.
    const beforeSentinel = watched().slice(0, watched().indexOf('member=Ping'))
    assert.equal(beforeSentinel.split('member=Hello').length - 1, 1,
      'something other than the sentinel connected to the decoy session bus')
    assert(!watched().includes('SettingChanged'), 'a SettingChanged signal reached the decoy session bus')
    console.log('Decoy session bus saw only the sentinel connection; no portal traffic left the private bus')
  } finally {
    watcher.kill()
  }
} catch (error) {
  failure = error
} finally {
  decoy.kill()
}
console.log('Evidence: ' + evidence)
if (failure) throw failure
console.log('Nested runtime color-scheme switch verified')
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CURRENT_DESKTOP", "XDG_DATA_DIRS", "XDG_DATA_HOME", "XDG_SESSION_TYPE"])
check_script("check.inspect.stalled-parent", r"""
const { spawn } = await import('node:child_process')
const { once } = await import('node:events')
const { mkdtempSync } = await import('node:fs')
const { tmpdir } = await import('node:os')
const { join } = await import('node:path')
const { default: assert } = await import('node:assert/strict')
// Runs inside the inner session as its hosted command.
const client = async () => {
  const { spawn, spawnSync } = await import('node:child_process')
  const { once } = await import('node:events')
  const { createConnection } = await import('node:net')
  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')
  const { join } = await import('node:path')
  const { createHash } = await import('node:crypto')
  const { setTimeout: wait } = await import('node:timers/promises')
  const { default: assert } = await import('node:assert/strict')
  // Time for the client to draw and commit after it reports a value.
  const settle = 400
  const until = async (label, probe, limit = 10000) => {
    const started = performance.now()
    while (performance.now() - started < limit) {
      const value = probe()
      if (value) return value
      await wait(25)
    }
    assert.fail('timed out waiting for ' + label)
  }
  const control = (socketPath, line) => new Promise((resolve, reject) => {
    const socket = createConnection(socketPath)
    let reply = ''
    socket.on('error', reject)
    socket.on('data', chunk => {
      reply += chunk
      if (reply.includes('\n')) { socket.end(); resolve(reply.trim()) }
    })
    socket.write(line + '\n')
  })
  const startViewer = evidence => {
    const scene = join(evidence, 'scene.slint')
    writeFileSync(scene, [
      'import { Palette } from "std-widgets.slint";',
      'export component Scene inherits Window {',
      '    callback scheme-seen(string);',
      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? "dark"',
      '        : Palette.color-scheme == ColorScheme.light ? "light" : "unknown";',
      '    background: Palette.background;',
      '    init => { root.scheme-seen(root.scheme); }',
      '    changed scheme => { root.scheme-seen(root.scheme); }',
      '    Text {',
      '        text: "Palette.color-scheme: " + root.scheme;',
      '        color: Palette.foreground;',
      '        font-size: 28px;',
      '    }',
      '}',
      '',
    ].join('\n'))
    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })
    const output = []
    viewer.stdout.on('data', chunk => output.push(chunk))
    const reported = () => Buffer.concat(output).toString()
    const seen = () => reported().split('\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))
    const stop = async () => {
      viewer.kill()
      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
    }
    return { reported, seen, stop }
  }
  const screenshot = async (socketPath, evidence, name) => {
    const path = join(evidence, name + '.png')
    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')
    return createHash('sha256').update(readFileSync(path)).digest('hex')
  }
  // The toolkit reports its first value before its first frame is committed, so poll until
  // the screenshot stops being the empty screen captured before the client started.
  const firstFrame = async (socketPath, evidence, emptyHash) => {
    const started = performance.now()
    while (performance.now() - started < 10000) {
      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return
      await wait(50)
    }
    assert.fail('timed out waiting for the client to commit its first frame')
  }

  const [outerSocket, innerSocket, evidence] = process.argv.slice(1)
  const empty = await screenshot(innerSocket, evidence, 'empty')
  const viewer = startViewer(evidence)
  const { seen } = viewer
  const switchTo = async (value, count) => {
    assert.equal(await control(innerSocket, 'color-scheme ' + value), 'ok changed')
    await until('Slint to apply ' + value, () => seen().length === count && seen().at(-1) === value)
    await wait(settle)
  }
  let recording = false
  try {
    await until('Slint to apply the startup scheme', () => seen().at(-1) === 'dark')
    const startup = seen().length
    await firstFrame(innerSocket, evidence, empty)
    await wait(settle)
    // One frame every ten seconds: the outer session now withholds frame callbacks from the
    // inner one, which is what a locked or hidden host window does to a single session.
    const frames = join(evidence, 'outer-frames')
    mkdirSync(frames)
    assert.equal(await control(outerSocket, 'record ' + frames + ' 0.1 bmp'), 'ok')
    recording = true
    const starved = performance.now()
    await wait(600)
    const dark = await screenshot(innerSocket, evidence, 'starved-dark')
    await switchTo('light', startup + 1)
    const light = await screenshot(innerSocket, evidence, 'starved-light')
    await switchTo('dark', startup + 2)
    const darkAgain = await screenshot(innerSocket, evidence, 'starved-dark-again')
    await switchTo('light', startup + 3)
    const lightAgain = await screenshot(innerSocket, evidence, 'starved-light-again')
    const elapsed = Math.round(performance.now() - starved)
    assert(elapsed < 8000, 'the starved phase outlived one outer recording period: ' + elapsed + ' ms')
    console.log('Starved screenshots: dark ' + dark.slice(0, 12) + ', light ' + light.slice(0, 12)
      + ', dark ' + darkAgain.slice(0, 12) + ', light ' + lightAgain.slice(0, 12) + ' in ' + elapsed + ' ms')
    // A client may still draw its first change unprompted; the later ones need frame callbacks.
    assert.notEqual(light, dark, 'inner screenshot did not change after the first switch')
    assert.equal(darkAgain, dark, 'inner screenshot is stale after the second switch')
    assert.equal(lightAgain, light, 'inner screenshot is stale after the third switch')
  } finally {
    if (recording) await control(outerSocket, 'record stop')
    await viewer.stop()
  }
}
const binary = './target/release/monochromatic-nested-wayland-session'
const evidence = mkdtempSync(join(tmpdir(), 'nested-stalled-parent-'))
const outerSocket = join(evidence, 'outer.sock')
const innerSocket = join(evidence, 'inner.sock')
const session = spawn(binary, [
  '--headless', '--gpu', 'software', '--size', '640x240', '--socket', outerSocket, '--',
  binary, '--size', '640x240', '--socket', innerSocket, '--color-scheme', 'dark', '--',
  'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--',
  outerSocket, innerSocket, evidence,
], { stdio: 'inherit' })
const [code] = await once(session, 'exit')
console.log('Evidence: ' + evidence)
assert.equal(code, 0, 'the inner session did not keep its client current while its parent withheld frames')
console.log('Hosted client stays current while the parent compositor withholds frame callbacks')
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"])
check_script("check.inspect.scale", r"""
const { spawn } = await import('node:child_process')
const { once } = await import('node:events')
const { mkdtempSync, mkdirSync } = await import('node:fs')
const { tmpdir } = await import('node:os')
const { join } = await import('node:path')
const { default: assert } = await import('node:assert/strict')
// Runs inside the nested session as the hosted command.
const client = async () => {
  const { spawn, spawnSync } = await import('node:child_process')
  const { once } = await import('node:events')
  const { createConnection } = await import('node:net')
  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')
  const { join } = await import('node:path')
  const { createHash } = await import('node:crypto')
  const { setTimeout: wait } = await import('node:timers/promises')
  const { default: assert } = await import('node:assert/strict')
  // Time for the client to draw and commit after it reports a value.
  const settle = 400
  const until = async (label, probe, limit = 10000) => {
    const started = performance.now()
    while (performance.now() - started < limit) {
      const value = probe()
      if (value) return value
      await wait(25)
    }
    assert.fail('timed out waiting for ' + label)
  }
  const control = (socketPath, line) => new Promise((resolve, reject) => {
    const socket = createConnection(socketPath)
    let reply = ''
    socket.on('error', reject)
    socket.on('data', chunk => {
      reply += chunk
      if (reply.includes('\n')) { socket.end(); resolve(reply.trim()) }
    })
    socket.write(line + '\n')
  })
  const startViewer = evidence => {
    const scene = join(evidence, 'scene.slint')
    writeFileSync(scene, [
      'import { Palette } from "std-widgets.slint";',
      'export component Scene inherits Window {',
      '    callback scheme-seen(string);',
      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? "dark"',
      '        : Palette.color-scheme == ColorScheme.light ? "light" : "unknown";',
      '    background: Palette.background;',
      '    init => { root.scheme-seen(root.scheme); }',
      '    changed scheme => { root.scheme-seen(root.scheme); }',
      '    Text {',
      '        text: "Palette.color-scheme: " + root.scheme;',
      '        color: Palette.foreground;',
      '        font-size: 28px;',
      '    }',
      '}',
      '',
    ].join('\n'))
    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })
    const output = []
    viewer.stdout.on('data', chunk => output.push(chunk))
    const reported = () => Buffer.concat(output).toString()
    const seen = () => reported().split('\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))
    const stop = async () => {
      viewer.kill()
      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
    }
    return { reported, seen, stop }
  }
  const screenshot = async (socketPath, evidence, name) => {
    const path = join(evidence, name + '.png')
    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')
    return createHash('sha256').update(readFileSync(path)).digest('hex')
  }
  // The toolkit reports its first value before its first frame is committed, so poll until
  // the screenshot stops being the empty screen captured before the client started.
  const firstFrame = async (socketPath, evidence, emptyHash) => {
    const started = performance.now()
    while (performance.now() - started < 10000) {
      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return
      await wait(50)
    }
    assert.fail('timed out waiting for the client to commit its first frame')
  }

  const [socketPath, evidence, phase] = process.argv.slice(1)
  const logical = phase === 'runtime' ? { width: 640, height: 360 } : { width: 400, height: 300 }
  // The scene reports the scale Slint applies (one logical pixel in physical pixels), its logical
  // size, and every click position in logical pixels. The top-left quadrant is yellow on blue.
  // slint-viewer attaches --on handlers after `init` runs, so a one-shot timer reports the start.
  const scene = join(evidence, 'scale-scene.slint')
  writeFileSync(scene, [
    'export component Scene inherits Window {',
    '    callback scale-seen(float);',
    '    callback size-seen(float, float);',
    '    callback clicked-at(float, float);',
    '    property <float> scale: 1px / 1phx;',
    '    Timer {',
    '        interval: 50ms;',
    '        triggered => { root.scale-seen(root.scale); root.size-seen(root.width / 1px, root.height / 1px); self.running = false; }',
    '    }',
    '    changed scale => { root.scale-seen(root.scale); }',
    '    changed width => { root.size-seen(root.width / 1px, root.height / 1px); }',
    '    changed height => { root.size-seen(root.width / 1px, root.height / 1px); }',
    '    background: #204060;',
    '    Rectangle { x: 0px; y: 0px; width: root.width / 2; height: root.height / 2; background: #e0c040; }',
    '    TouchArea { clicked => { root.clicked-at(self.mouse-x / 1px, self.mouse-y / 1px); } }',
    '}',
    '',
  ].join('\n'))
  // WAYLAND_DEBUG makes the client's Wayland library print every event it receives on stderr.
  const viewer = spawn('slint-viewer', [
    '--on', 'scale-seen', 'echo scale-seen $1',
    '--on', 'size-seen', 'echo size-seen $1 $2',
    '--on', 'clicked-at', 'echo clicked-at $1 $2',
    scene,
  ], { stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, WAYLAND_DEBUG: 'client' } })
  const output = []
  const protocol = []
  viewer.stdout.on('data', chunk => output.push(chunk))
  viewer.stderr.on('data', chunk => protocol.push(chunk))
  const reported = kind => Buffer.concat(output).toString().split('\n')
    .filter(line => line.startsWith(kind + ' ')).map(line => line.slice(kind.length + 1).split(' ').map(Number))
  const scales = () => reported('scale-seen').map(values => values[0])
  const clicks = () => reported('clicked-at')
  const events = pattern => [...Buffer.concat(protocol).toString().matchAll(pattern)].map(match => Number(match[1]))
  // Consecutive duplicates collapse, so the sequences read as changes.
  const changes = values => values.filter((value, index) => index === 0 || values[index - 1] !== value)
  const near = (actual, expected) => Math.abs(actual - expected) < 0.01
  // PNG stores width and height as big-endian words at bytes 16 and 20.
  const pngSize = name => {
    const bytes = readFileSync(join(evidence, name + '.png'))
    return [bytes.readUInt32BE(16), bytes.readUInt32BE(20)]
  }
  // The green channel of a few points in the last frame recorded into a directory.
  const lastFrameGreens = (directory, points) => {
    const bytes = readFileSync(join(directory, readdirSync(directory).sort().at(-1)))
    const offset = bytes.readUInt32LE(10)
    const width = bytes.readInt32LE(18)
    const height = bytes.readInt32LE(22)
    assert.equal(bytes.readUInt16LE(28), 32, 'recorded frames are 32-bit')
    // A positive height stores rows bottom-up; the green byte is second in either channel order.
    return points.map(([x, y]) => {
      const row = height > 0 ? Math.abs(height) - 1 - y : y
      return bytes[offset + (row * width + x) * 4 + 1]
    })
  }
  // The same points in the last frame of a short BMP recording made now.
  const greens = async (name, points) => {
    const directory = join(evidence, 'frames-' + name)
    mkdirSync(directory)
    assert.equal(await control(socketPath, 'record ' + directory + ' 20 bmp'), 'ok')
    await wait(400)
    assert.match(await control(socketPath, 'record stop'), /^ok captured=/)
    return lastFrameGreens(directory, points)
  }
  // Physical size the protocol prescribes: logical size times scale, rounded half away from zero.
  const physical = scale => [Math.round(logical.width * scale), Math.round(logical.height * scale)]
  // Checks one scale: client report, framebuffer size, client geometry, and click mapping.
  const check = async (scale, name) => {
    await until('Slint to apply scale ' + scale, () => near(scales().at(-1) ?? 0, scale))
    await wait(settle)
    await screenshot(socketPath, evidence, name)
    const [width, height] = pngSize(name)
    const [expectedWidth, expectedHeight] = physical(scale)
    // The parent may round the window up by less than its own scale, never down.
    assert(width >= expectedWidth && width <= expectedWidth + 3, name + ' width ' + width + ' for ' + expectedWidth)
    assert(height >= expectedHeight && height <= expectedHeight + 3, name + ' height ' + height + ' for ' + expectedHeight)
    // The yellow quadrant must end at half the physical size, and blue must reach the far corner.
    const halfX = Math.round(expectedWidth / 2)
    const halfY = Math.round(expectedHeight / 2)
    const [insideYellow, outsideYellow, farCorner] = await greens(name, [
      [halfX - 3, halfY - 3], [halfX + 3, halfY + 3], [expectedWidth - 3, expectedHeight - 3],
    ])
    assert(insideYellow > 150, name + ': yellow quadrant green ' + insideYellow)
    assert(outsideYellow > 50 && outsideYellow < 90, name + ': blue past the quadrant green ' + outsideYellow)
    assert(farCorner > 50 && farCorner < 90, name + ': blue at the far corner green ' + farCorner)
    // Logical clicks land on the same logical point at every scale.
    for (const [x, y] of [[500, 300], [100, 50]].filter(([x, y]) => x < logical.width && y < logical.height)) {
      const before = clicks().length
      assert.equal(await control(socketPath, 'click ' + x + ' ' + y), 'ok')
      await until('the click at ' + x + ',' + y, () => clicks().length === before + 1)
      const [seenX, seenY] = clicks().at(-1)
      assert(Math.abs(seenX - x) <= 0.5 && Math.abs(seenY - y) <= 0.5, name + ': click ' + x + ',' + y + ' seen at ' + seenX + ',' + seenY)
    }
    console.log('scale ' + scale + ': client reports ' + scales().at(-1) + ', screenshot ' + width + 'x' + height
      + ', quadrant greens ' + insideYellow + '/' + outsideYellow + '/' + farCorner)
  }
  const empty = await screenshot(socketPath, evidence, 'empty')
  try {
    await until('Slint to report its first scale', () => scales().length > 0)
    await firstFrame(socketPath, evidence, empty)
    if (phase === 'runtime') {
      await check(1, 'scale-1')
      // The scene's startup timer may report before the first configure, so only reports that
      // arrive after this point count; any of them would be a resize.
      const sizesBefore = reported('size-seen').length
      assert.deepEqual(reported('size-seen').at(-1), [logical.width, logical.height])
      // Negative control: the scale already applied changes nothing.
      assert.equal(await control(socketPath, 'scale 1'), 'ok unchanged')
      for (const [scale, name] of [[2, 'scale-2'], [1.25, 'scale-1.25'], [1.5, 'scale-1.5'], [1, 'scale-1-again']]) {
        assert.equal(await control(socketPath, 'scale ' + scale), 'ok changed')
        await check(scale, name)
      }
      assert.match(await control(socketPath, 'scale 1.333'), /^err scale must be a whole number of 120ths/)
      assert.match(await control(socketPath, 'scale'), /^err scale requires a value/)
      // A switch changes only the scale: the client reported no new logical size across four switches.
      assert.deepEqual(reported('size-seen').slice(sizesBefore), [], 'a scale switch resized the client')
      // A switch while recording: the frames after it must already have the new size, and the
      // last one the client's full drawing; nothing swaps the window while a recording runs.
      const during = join(evidence, 'frames-during-switch')
      mkdirSync(during)
      assert.equal(await control(socketPath, 'record ' + during + ' 20 bmp'), 'ok')
      // Let the recorder draw a few frames first: a window back buffer drawn into since its last
      // swap keeps its size, which is how a capture of the window itself went wrong.
      await wait(300)
      assert.equal(await control(socketPath, 'scale 2'), 'ok changed')
      await until('Slint to apply scale 2 while recording', () => near(scales().at(-1) ?? 0, 2))
      await wait(settle)
      assert.match(await control(socketPath, 'record stop'), /^ok captured=/)
      const lastDuring = readFileSync(join(during, readdirSync(during).sort().at(-1)))
      const [duringWidth, duringHeight] = physical(2)
      const recordedWidth = lastDuring.readInt32LE(18)
      const recordedHeight = Math.abs(lastDuring.readInt32LE(22))
      assert(recordedWidth >= duringWidth && recordedWidth <= duringWidth + 3, 'recorded width ' + recordedWidth + ' after a switch while recording')
      assert(recordedHeight >= duringHeight && recordedHeight <= duringHeight + 3, 'recorded height ' + recordedHeight + ' after a switch while recording')
      const [duringYellow, duringBlue, duringCorner] = lastFrameGreens(during, [
        [duringWidth / 2 - 3, duringHeight / 2 - 3], [duringWidth / 2 + 3, duringHeight / 2 + 3], [duringWidth - 3, duringHeight - 3],
      ])
      assert(duringYellow > 150 && duringBlue > 50 && duringBlue < 90 && duringCorner > 50 && duringCorner < 90,
        'frame recorded after a switch while recording: greens ' + [duringYellow, duringBlue, duringCorner])
      console.log('switch while recording: last frame ' + duringWidth + 'x' + duringHeight + ', greens '
        + [duringYellow, duringBlue, duringCorner].join('/'))
      await check(2, 'scale-2-again')
      // Positive control for that size detector, and resize at a scale other than 1: the logical
      // size changes at once and the framebuffer follows at the current scale.
      logical.width = 600
      logical.height = 340
      assert.equal(await control(socketPath, 'resize 600 340'), 'ok')
      await until('the client to report the new logical size', () => String(reported('size-seen').at(-1)) === '600,340')
      await check(2, 'resized-at-2')
      assert.deepEqual(changes(scales()), [1, 2, 1.25, 1.5, 1, 2])
    } else {
      // Started with --scale 1.5, the client never draws at scale 1.
      assert.deepEqual(changes(scales()), [1.5])
      await check(1.5, 'startup-1.5')
    }
  } finally {
    viewer.kill()
    if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
  }
  // What the client was told, from its own protocol log.
  const log = Buffer.concat(protocol).toString()
  writeFileSync(join(evidence, phase + '-client-protocol.log'), log)
  writeFileSync(join(evidence, phase + '-client-reports.log'), Buffer.concat(output).toString())
  const preferred = changes(events(/wp_fractional_scale_v1[@#]\d+\.preferred_scale\((\d+)\)/g))
  const outputScales = changes(events(/wl_output[@#]\d+\.scale\((-?\d+)\)/g))
  const destinations = events(/wp_viewport[@#]\d+\.set_destination\((\d+), \d+\)/g)
  console.log(phase + ': preferred_scale ' + preferred.join(' -> ') + '; wl_output.scale ' + outputScales.join(' -> ')
    + '; viewport widths ' + [...new Set(destinations)].join(', '))
  if (phase === 'runtime') {
    assert.deepEqual(preferred, [120, 240, 150, 180, 120, 240])
    assert.deepEqual(outputScales, [1, 2, 1, 2])
  } else {
    assert.deepEqual(preferred, [180])
    assert.deepEqual(outputScales, [2])
  }
  // The client sized its window in logical pixels through the viewport, never in physical pixels.
  // A cursor surface may set its own small viewport, so widths under 100 are not window widths.
  const windowWidths = phase === 'runtime' ? [640, 600] : [400]
  assert(windowWidths.every(width => destinations.includes(width)), 'viewport widths ' + destinations)
  assert(destinations.every(width => width < 100 || windowWidths.includes(width)),
    'a viewport was sized in physical pixels: ' + destinations)
  const other = log.split('\n').filter(line => line.trim() !== '' && !line.startsWith('['))
  console.log(phase + ': client stderr besides the protocol log: ' + (other.length === 0 ? 'none' : other.join(' | ')))
}
const binary = './target/release/monochromatic-nested-wayland-session'
const evidence = mkdtempSync(join(tmpdir(), 'nested-scale-'))
const host = async (phase, options) => {
  const directory = join(evidence, phase)
  mkdirSync(directory)
  const socketPath = join(directory, 'control.sock')
  const session = spawn(binary, [...options, '--headless', '--gpu', 'software', '--socket', socketPath, '--color-scheme', 'dark', '--',
    'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--', socketPath, directory, phase,
  ], { stdio: 'inherit' })
  const [code] = await once(session, 'exit')
  assert.equal(code, 0, phase + ' scale client failed')
}
try {
  await host('runtime', ['--size', '640x360'])
  await host('startup', ['--size', '400x300', '--scale', '1.5'])
} finally {
  console.log('Evidence: ' + evidence)
}
console.log('Nested output scale verified at startup and at runtime')
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"])
check_script("check.inspect.resize-callbacks", r"""
const { spawn } = await import('node:child_process')
const { once } = await import('node:events')
const { mkdtempSync, mkdirSync } = await import('node:fs')
const { tmpdir } = await import('node:os')
const { join } = await import('node:path')
const { default: assert } = await import('node:assert/strict')
// Runs inside the nested session as the hosted command.
const client = async () => {
  const { spawn, spawnSync } = await import('node:child_process')
  const { once } = await import('node:events')
  const { createConnection } = await import('node:net')
  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')
  const { join } = await import('node:path')
  const { createHash } = await import('node:crypto')
  const { setTimeout: wait } = await import('node:timers/promises')
  const { default: assert } = await import('node:assert/strict')
  // Time for the client to draw and commit after it reports a value.
  const settle = 400
  const until = async (label, probe, limit = 10000) => {
    const started = performance.now()
    while (performance.now() - started < limit) {
      const value = probe()
      if (value) return value
      await wait(25)
    }
    printClientProtocol(label)
    assert.fail('timed out waiting for ' + label)
  }
  const control = (socketPath, line) => new Promise((resolve, reject) => {
    const socket = createConnection(socketPath)
    let reply = ''
    socket.on('error', reject)
    socket.on('data', chunk => {
      reply += chunk
      if (reply.includes('\n')) { socket.end(); resolve(reply.trim()) }
    })
    socket.write(line + '\n')
  })
  const startViewer = evidence => {
    const scene = join(evidence, 'scene.slint')
    writeFileSync(scene, [
      'import { Palette } from "std-widgets.slint";',
      'export component Scene inherits Window {',
      '    callback scheme-seen(string);',
      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? "dark"',
      '        : Palette.color-scheme == ColorScheme.light ? "light" : "unknown";',
      '    background: Palette.background;',
      '    init => { root.scheme-seen(root.scheme); }',
      '    changed scheme => { root.scheme-seen(root.scheme); }',
      '    Text {',
      '        text: "Palette.color-scheme: " + root.scheme;',
      '        color: Palette.foreground;',
      '        font-size: 28px;',
      '    }',
      '}',
      '',
    ].join('\n'))
    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })
    const output = []
    viewer.stdout.on('data', chunk => output.push(chunk))
    const reported = () => Buffer.concat(output).toString()
    const seen = () => reported().split('\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))
    const stop = async () => {
      viewer.kill()
      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
    }
    return { reported, seen, stop }
  }
  const screenshot = async (socketPath, evidence, name) => {
    const path = join(evidence, name + '.png')
    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')
    return createHash('sha256').update(readFileSync(path)).digest('hex')
  }
  // The toolkit reports its first value before its first frame is committed, so poll until
  // the screenshot stops being the empty screen captured before the client started.
  const firstFrame = async (socketPath, evidence, emptyHash) => {
    const started = performance.now()
    while (performance.now() - started < 10000) {
      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return
      await wait(50)
    }
    assert.fail('timed out waiting for the client to commit its first frame')
  }

  const [socketPath, evidence] = process.argv.slice(1)
  // The scene animates all the time, so its renderer holds a frame request whenever the recorder is
  // the only sender of frame callbacks. The full-height strip at the right edge is yellow only in a
  // buffer drawn for the current width; a stale buffer shows blue there, or nothing past its edge.
  const scene = join(evidence, 'resize-scene.slint')
  writeFileSync(scene, [
    'export component Scene inherits Window {',
    '    property <int> step: 0;',
    '    background: #204060;',
    '    Timer { interval: 16ms; triggered => { root.step = Math.mod(root.step + 1, 200); } }',
    '    Rectangle { x: root.step * 1px; y: 10px; width: 40px; height: 40px; background: #e0c040; }',
    '    Rectangle { x: root.width - 30px; y: 0px; width: 30px; height: root.height; background: #e0c040; }',
    '}',
    '',
  ].join('\n'))
  // WAYLAND_DEBUG makes the client's Wayland library print every request and event with a
  // wall clock timestamp to the microsecond, so one clock orders the configure and the callbacks.
  const viewer = spawn('slint-viewer', [scene], {
    stdio: ['ignore', 'ignore', 'pipe'], env: { ...process.env, WAYLAND_DEBUG: 'client' },
  })
  const protocol = []
  viewer.stderr.on('data', chunk => protocol.push(chunk))
  // The client's own protocol log, bounded for a failure message: every line quoted so control characters show,
  // long lines cut, and both ends kept. The log says what the client printed when a wait for its events runs out.
  function printClientProtocol(label) {
    const raw = Buffer.concat(protocol).toString()
    const clientLines = raw.split('\n').filter(line => line !== '')
    const quoted = clientLines.map(line => {
      const text = JSON.stringify(line)
      return text.length > 400 ? text.slice(0, 400) + ' ... [line cut]' : text
    })
    const joined = quoted.join('\n')
    const limit = 12000
    const evidence = joined.length <= limit ? joined : joined.slice(0, limit / 2)
      + '\n... ' + (joined.length - limit) + ' characters omitted ...\n' + joined.slice(-limit / 2)
    console.error('--- the client protocol log on the timeout of "' + label + '" ---')
    console.error('viewer WAYLAND_DEBUG=client, FORCE_COLOR=' + JSON.stringify(process.env.FORCE_COLOR)
      + ', NO_COLOR=' + JSON.stringify(process.env.NO_COLOR) + ', chunks=' + protocol.length
      + ', bytes=' + Buffer.byteLength(raw) + ', lines=' + clientLines.length + ', parsed=' + lines().length
      + ', configures=' + configures().length)
    const configureLines = clientLines.filter(line => line.includes('.configure('))
    console.error('lines naming a configure (' + configureLines.length + '): ' + JSON.stringify(
      configureLines.slice(0, 4).map(line => line.length > 400 ? line.slice(0, 400) + ' ... [line cut]' : line)))
    console.error(evidence)
    console.error('--- end of the client protocol log ---')
  }
  // A line reads [HH:MM:SS.microseconds] or [seconds.milliseconds], an optional {queue name}, an arrow for requests,
  // then the call.
  const lines = () => Buffer.concat(protocol).toString().replace(/\x1b\[[0-9;]*m/g, '').split('\n').flatMap(line => {
    // libwayland 1.26 prints [HH:MM:SS.microseconds]; older libwayland prints [seconds.milliseconds] padded to seven
    // digits, which leaves a space after the opening bracket while the seconds part is shorter than seven digits.
    const match = /^\[\s*(?:(\d+):(\d+):)?(\d+(?:\.\d+)?)\]\s+(?:\{[^}]*\}\s+)?(->\s+)?(.*)$/.exec(line)
    const time = match ? (Number(match[1] ?? 0) * 3600 + Number(match[2] ?? 0) * 60 + Number(match[3])) * 1000 : 0
    return match ? [{ time, request: match[4] !== undefined, text: match[5] }] : []
  })
  // The done events of frame callbacks only: wl_display.sync callbacks answer in the same way.
  const dones = () => {
    const frameCallbacks = new Set()
    return lines().filter(line => {
      const request = /^wl_surface[@#]\d+\.frame\(new id wl_callback[@#](\d+)\)/.exec(line.text)
      const done = /^wl_callback[@#](\d+)\.done\(/.exec(line.text)
      if (line.request && request) frameCallbacks.add(request[1])
      return !line.request && done !== null && frameCallbacks.has(done[1])
    })
  }
  const configures = () => lines().flatMap(line => {
    const match = /^xdg_toplevel[@#]\d+\.configure\((\d+), (\d+),/.exec(line.text)
    return !line.request && match ? [{ time: line.time, size: [Number(match[1]), Number(match[2])] }] : []
  })
  // A BMP of 32-bit pixels: the header names the pixel data offset and the size, and a positive
  // height stores rows bottom-up. The green byte is second in either channel order.
  const frameGreen = (file, x, y) => {
    const bytes = readFileSync(file)
    const offset = bytes.readUInt32LE(10)
    const width = bytes.readInt32LE(18)
    const height = bytes.readInt32LE(22)
    assert.equal(bytes.readUInt16LE(28), 32, 'recorded frames are 32-bit')
    const row = height > 0 ? height - 1 - y : y
    return { width, height: Math.abs(height), green: bytes[offset + (row * width + x) * 4 + 1] }
  }
  // Every frame request is answered by exactly one done event, and a done event only ever answers a request.
  const callbackAccounting = () => {
    // Callback ids are reused, so each request decides whether its id is a frame callback or a sync.
    const pending = new Set()
    const frameIds = new Set()
    const problems = []
    for (const line of lines()) {
      const request = /^(\w+)[@#]\d+\.(\w+)\(new id wl_callback[@#](\d+)\)/.exec(line.text)
      const done = /^wl_callback[@#](\d+)\.done\(/.exec(line.text)
      if (line.request && request) {
        frameIds.delete(request[3])
        if (request[1] === 'wl_surface' && request[2] === 'frame') {
          if (pending.has(request[3])) problems.push('callback ' + request[3] + ' requested again before it was answered')
          pending.add(request[3])
          frameIds.add(request[3])
        }
      } else if (!line.request && done && frameIds.has(done[1])) {
        if (!pending.has(done[1])) problems.push('callback ' + done[1] + ' answered twice')
        pending.delete(done[1])
      }
    }
    return { problems, outstanding: pending.size }
  }
  const frames = join(evidence, 'frames')
  mkdirSync(frames)
  const rows = []
  try {
    await until('the first configure', () => configures().length > 0)
    assert.equal(await control(socketPath, 'record ' + frames + ' 2 bmp'), 'ok')
    // Two recorder ticks of 500 ms answer the client before the first resize is made.
    const started = dones().length
    await until('two recorder ticks', () => dones().length >= started + 2)
    for (const [width, height] of [[600, 340], [640, 360], [560, 300], [640, 360]]) {
      // Resize 150 ms after a tick: the client has drawn and holds a request that only a
      // callback sent now, or the next tick 350 ms later, can answer.
      const ticks = dones().length
      await until('a recorder tick', () => dones().length > ticks, 3000)
      await wait(150)
      const recorded = readdirSync(frames).length
      const configured = configures().length
      assert.equal(await control(socketPath, 'resize ' + width + ' ' + height), 'ok')
      await until('the configure for ' + width + 'x' + height, () => configures().length > configured)
      const configure = configures()[configured]
      assert.deepEqual(configure.size, [width, height])
      await until('the first frame recorded after the command', () => readdirSync(frames).length > recorded)
      // The encoder writes the file a moment after the capture; the callbacks of the window
      // after the configure are all in the log by then.
      await wait(100)
      const answered = dones().filter(line => line.time >= configure.time)
      const gap = answered[0].time - configure.time
      // Mesa's swap throttle and the toolkit's redraw gate each hold a request on the surface, so one
      // send answers two callbacks together; a second send would answer the requests made after them.
      const burst = answered.filter(line => line.time - answered[0].time < 20).length
      const later = answered.filter(line => line.time - answered[0].time >= 20 && line.time - configure.time < 100).length
      const file = join(frames, readdirSync(frames).sort()[recorded])
      const edge = frameGreen(file, width - 10, Math.floor(height / 2))
      console.log('resize ' + width + 'x' + height + ': first callback ' + gap.toFixed(1) + ' ms after the configure, '
        + burst + ' answered together, ' + later + ' more in the first 100 ms; first frame recorded after it is ' + edge.width + 'x' + edge.height
        + ', right edge green ' + edge.green)
      rows.push({ width, height, gap, burst, later, edge })
    }
    assert.match(await control(socketPath, 'record stop'), /^ok captured=/)
  } finally {
    viewer.kill()
    if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
    writeFileSync(join(evidence, 'client-protocol.log'), Buffer.concat(protocol).toString())
  }
  for (const { width, height, gap, burst, later, edge } of rows) {
    const name = width + 'x' + height
    // Recorder ticks are 500 ms apart and the command came 150 ms after one, so a callback that
    // waited for the next tick would arrive about 350 ms after the configure.
    assert(gap < 100, name + ': the frame callback came ' + gap.toFixed(1) + ' ms after the configure, not at once')
    assert(burst >= 1 && burst <= 2, name + ': ' + burst + ' frame callbacks answered together after the configure')
    assert.equal(later, 0, name + ': ' + later + ' more frame callbacks in the first 100 ms after the configure')
    assert.deepEqual([edge.width, edge.height], [width, height], name + ': first recorded frame size')
    assert(edge.green > 150, name + ': the first frame recorded after the resize is stale, green ' + edge.green + ' at the right edge')
  }
  const { problems, outstanding } = callbackAccounting()
  assert.deepEqual(problems, [], 'frame callback accounting')
  // At the end the swap throttle and the redraw gate each wait for the next tick.
  assert(outstanding <= 2, outstanding + ' frame callbacks still unanswered')
  console.log('Every frame request was answered once; the log is in ' + join(evidence, 'client-protocol.log'))
}
const binary = './target/release/monochromatic-nested-wayland-session'
const evidence = mkdtempSync(join(tmpdir(), 'nested-resize-callbacks-'))
try {
  const session = spawn(binary, ['--headless', '--gpu', 'software', '--size', '640x360', '--socket', join(evidence, 'control.sock'), '--',
    'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--', join(evidence, 'control.sock'), evidence,
  ], { stdio: 'inherit' })
  const [code] = await once(session, 'exit')
  assert.equal(code, 0, 'the resize callback client failed')
} finally {
  console.log('Evidence: ' + evidence)
}
console.log('A resize while recording reaches an animating client within the same recorder tick')
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"])
check_script("check.test.cli.container", """
const { execFileSync } = await import('node:child_process')
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && pkgConfigOk()
const IMAGE = 'localhost/monochromatic/nested-wayland-session'
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the
// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.
const cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')
const baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')
const rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')
const nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless
// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container
// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.
const { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
const { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)
const containerBound = { memory: '2g', cpus: 2, pidsLimit: 512 }
const containerCargo = (cargoArgs) => {
  const containerImageBuild = () => {
    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]
    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')
    // The shared image builder mounts the pacman wrapper that tries another mirror.
    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
  }
  containerImageBuild()
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }

containerCargo(['nextest', 'run', '--lib', 'cli::tests'])
containerCargo(['nextest', 'run', '--test', 'cli'])
""", sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"], at_night=True)
check_script("check.test.container", """
const { execFileSync } = await import('node:child_process')
const rootClippyConfig = (await import('node:path')).resolve(process.cwd(), '../../../clippy.toml')
const rootRustfmtConfig = (await import('node:path')).resolve(process.cwd(), '../../../rustfmt.toml')
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'wayland-server', 'xkbcommon', 'libdrm'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && pkgConfigOk()
const IMAGE = 'localhost/monochromatic/nested-wayland-session'
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the
// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.
const cachyosImageCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts')
const baseImageArgument = () => execFileSync('node', [cachyosImageCommand, '--image-name', 'nested-wayland-session', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts')
const rustToolchainArgument = () => execFileSync('node', [rustToolchainCommand, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const nextestVersionCommand = (await import('node:path')).resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts')
const nextestVersionArgument = () => execFileSync('node', [nextestVersionCommand, 'cargo-nextest'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless
// container sits in its own libpod scope outside this task's unit, so the launcher's IOWeight never reaches it. The container
// takes 2 GiB, 2 CPUs and 1024 processes (concurrent real-Orca tests peaked at 572 tasks on 2026-12-22; 512 starved Firefox), and the image build the same memory and CPUs.
const { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
const { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/crate-path-dependency-mounts.ts')).href)
const containerBound = { memory: '2g', cpus: 2, pidsLimit: 1024 }
const containerCargo = (cargoArgs) => {
  const containerImageBuild = () => {
    const buildArguments = ['--build-arg', baseImageArgument(), '--build-arg', rustToolchainArgument(), '--build-arg', nextestVersionArgument()]
    const helper = process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts')
    // The shared image builder mounts the pacman wrapper that tries another mirror.
    execFileSync('node', [helper, '--image', IMAGE, '--containerfile', 'Containerfile', ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
  }
  containerImageBuild()
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--ulimit', 'nofile=4096:4096', '--env', 'CARGO_BUILD_JOBS=2', '--security-opt', 'label=disable', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '/work', repositoryRoot: process.getBuiltinModule('node:path').resolve(process.cwd(), '../../..') }), '--volume', `${process.cwd()}:/work`, '--volume', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '--tmpfs', '/run/user/0:mode=0700', '--env', 'XDG_RUNTIME_DIR=/run/user/0', '--volume', 'nested-wayland-session-cargo:/cargo', '--workdir', '/work', IMAGE, 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit' }) } else { containerCargo(cargoArgs) } }

containerCargo(['nextest', 'run'])
""", sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"], at_night=True)
check("check.verify.container", "node --input-type=module-typescript -e '\nconst { execFileSync } = await import('\"'\"'node:child_process'\"'\"')\nconst rootClippyConfig = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../../clippy.toml'\"'\"')\nconst rootRustfmtConfig = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../../rustfmt.toml'\"'\"')\nconst onPath = (command) => { try { execFileSync('\"'\"'which'\"'\"', [command], { stdio: '\"'\"'ignore'\"'\"' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('\"'\"'pkg-config'\"'\"', ['\"'\"'--exists'\"'\"', '\"'\"'wayland-server'\"'\"', '\"'\"'xkbcommon'\"'\"', '\"'\"'libdrm'\"'\"'], { stdio: '\"'\"'ignore'\"'\"' }); return true } catch { return false } }\nconst hostOk = onPath('\"'\"'cargo'\"'\"') && pkgConfigOk()\nconst IMAGE = '\"'\"'localhost/monochromatic/nested-wayland-session'\"'\"'\n// CACHYOS_IMAGE is the CachyOS image this host'\"'\"'s CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository'\"'\"'s cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/cachyos-image.ts'\"'\"')\nconst baseImageArgument = () => execFileSync('\"'\"'node'\"'\"', [cachyosImageCommand, '\"'\"'--image-name'\"'\"', '\"'\"'nested-wayland-session'\"'\"', '\"'\"'--build-argument'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts'\"'\"')\nconst rustToolchainArgument = () => execFileSync('\"'\"'node'\"'\"', [rustToolchainCommand, '\"'\"'--build-argument'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'\"'\"')\nconst nextestVersionArgument = () => execFileSync('\"'\"'node'\"'\"', [nextestVersionCommand, '\"'\"'cargo-nextest'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task'\"'\"'s unit, so the launcher'\"'\"'s IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('\"'\"'node:url'\"'\"').pathToFileURL(process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../container-limit/core/src/index.ts'\"'\"')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('\"'\"'node:url'\"'\"').pathToFileURL(process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../container-limit/core/src/crate-path-dependency-mounts.ts'\"'\"')).href)\nconst containerBound = { memory: '\"'\"'2g'\"'\"', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['\"'\"'--build-arg'\"'\"', baseImageArgument(), '\"'\"'--build-arg'\"'\"', rustToolchainArgument(), '\"'\"'--build-arg'\"'\"', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'\"'\"')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('\"'\"'node'\"'\"', [helper, '\"'\"'--image'\"'\"', IMAGE, '\"'\"'--containerfile'\"'\"', '\"'\"'Containerfile'\"'\"', ...imageBuildLimitArguments(containerBound).map((flag) => '\"'\"'--bounding-flag='\"'\"' + flag), '\"'\"'--'\"'\"', ...buildArguments], { stdio: '\"'\"'inherit'\"'\"' })\n  }\n  containerImageBuild()\n  execFileSync('\"'\"'podman'\"'\"', ['\"'\"'run'\"'\"', '\"'\"'--rm'\"'\"', ...containerLimitArguments(containerBound), '\"'\"'--ulimit'\"'\"', '\"'\"'nofile=4096:4096'\"'\"', '\"'\"'--env'\"'\"', '\"'\"'CARGO_BUILD_JOBS=2'\"'\"', '\"'\"'--security-opt'\"'\"', '\"'\"'label=disable'\"'\"', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '\"'\"'/work'\"'\"', repositoryRoot: process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../..'\"'\"') }), '\"'\"'--volume'\"'\"', `${process.cwd()}:/work`, '\"'\"'--volume'\"'\"', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '\"'\"'--env'\"'\"', '\"'\"'CLIPPY_CONF_DIR=/clippy-conf'\"'\"', '\"'\"'--volume'\"'\"', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '\"'\"'--tmpfs'\"'\"', '\"'\"'/run/user/0:mode=0700'\"'\"', '\"'\"'--env'\"'\"', '\"'\"'XDG_RUNTIME_DIR=/run/user/0'\"'\"', '\"'\"'--volume'\"'\"', '\"'\"'nested-wayland-session-cargo:/cargo'\"'\"', '\"'\"'--workdir'\"'\"', '\"'\"'/work'\"'\"', IMAGE, '\"'\"'cargo'\"'\"', ...cargoArgs], { stdio: '\"'\"'inherit'\"'\"' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('\"'\"'cargo'\"'\"', cargoArgs, { stdio: '\"'\"'inherit'\"'\"' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['\"'\"'build'\"'\"', '\"'\"'--release'\"'\"'])' && node --input-type=module-typescript -e '\nconst { execFileSync } = await import('\"'\"'node:child_process'\"'\"')\nconst rootClippyConfig = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../../clippy.toml'\"'\"')\nconst rootRustfmtConfig = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../../rustfmt.toml'\"'\"')\nconst onPath = (command) => { try { execFileSync('\"'\"'which'\"'\"', [command], { stdio: '\"'\"'ignore'\"'\"' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('\"'\"'pkg-config'\"'\"', ['\"'\"'--exists'\"'\"', '\"'\"'wayland-server'\"'\"', '\"'\"'xkbcommon'\"'\"', '\"'\"'libdrm'\"'\"'], { stdio: '\"'\"'ignore'\"'\"' }); return true } catch { return false } }\nconst hostOk = onPath('\"'\"'cargo'\"'\"') && pkgConfigOk()\nconst IMAGE = '\"'\"'localhost/monochromatic/nested-wayland-session'\"'\"'\n// CACHYOS_IMAGE is the CachyOS image this host'\"'\"'s CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository'\"'\"'s cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/cachyos-image.ts'\"'\"')\nconst baseImageArgument = () => execFileSync('\"'\"'node'\"'\"', [cachyosImageCommand, '\"'\"'--image-name'\"'\"', '\"'\"'nested-wayland-session'\"'\"', '\"'\"'--build-argument'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts'\"'\"')\nconst rustToolchainArgument = () => execFileSync('\"'\"'node'\"'\"', [rustToolchainCommand, '\"'\"'--build-argument'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'\"'\"')\nconst nextestVersionArgument = () => execFileSync('\"'\"'node'\"'\"', [nextestVersionCommand, '\"'\"'cargo-nextest'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task'\"'\"'s unit, so the launcher'\"'\"'s IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('\"'\"'node:url'\"'\"').pathToFileURL(process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../container-limit/core/src/index.ts'\"'\"')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('\"'\"'node:url'\"'\"').pathToFileURL(process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../container-limit/core/src/crate-path-dependency-mounts.ts'\"'\"')).href)\nconst containerBound = { memory: '\"'\"'2g'\"'\"', cpus: 2, pidsLimit: 512 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['\"'\"'--build-arg'\"'\"', baseImageArgument(), '\"'\"'--build-arg'\"'\"', rustToolchainArgument(), '\"'\"'--build-arg'\"'\"', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'\"'\"')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('\"'\"'node'\"'\"', [helper, '\"'\"'--image'\"'\"', IMAGE, '\"'\"'--containerfile'\"'\"', '\"'\"'Containerfile'\"'\"', ...imageBuildLimitArguments(containerBound).map((flag) => '\"'\"'--bounding-flag='\"'\"' + flag), '\"'\"'--'\"'\"', ...buildArguments], { stdio: '\"'\"'inherit'\"'\"' })\n  }\n  containerImageBuild()\n  execFileSync('\"'\"'podman'\"'\"', ['\"'\"'run'\"'\"', '\"'\"'--rm'\"'\"', ...containerLimitArguments(containerBound), '\"'\"'--ulimit'\"'\"', '\"'\"'nofile=4096:4096'\"'\"', '\"'\"'--env'\"'\"', '\"'\"'CARGO_BUILD_JOBS=2'\"'\"', '\"'\"'--security-opt'\"'\"', '\"'\"'label=disable'\"'\"', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '\"'\"'/work'\"'\"', repositoryRoot: process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../..'\"'\"') }), '\"'\"'--volume'\"'\"', `${process.cwd()}:/work`, '\"'\"'--volume'\"'\"', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '\"'\"'--env'\"'\"', '\"'\"'CLIPPY_CONF_DIR=/clippy-conf'\"'\"', '\"'\"'--volume'\"'\"', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '\"'\"'--tmpfs'\"'\"', '\"'\"'/run/user/0:mode=0700'\"'\"', '\"'\"'--env'\"'\"', '\"'\"'XDG_RUNTIME_DIR=/run/user/0'\"'\"', '\"'\"'--volume'\"'\"', '\"'\"'nested-wayland-session-cargo:/cargo'\"'\"', '\"'\"'--workdir'\"'\"', '\"'\"'/work'\"'\"', IMAGE, '\"'\"'cargo'\"'\"', ...cargoArgs], { stdio: '\"'\"'inherit'\"'\"' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('\"'\"'cargo'\"'\"', cargoArgs, { stdio: '\"'\"'inherit'\"'\"' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['\"'\"'clippy'\"'\"', '\"'\"'--release'\"'\"', '\"'\"'--'\"'\"', '\"'\"'-D'\"'\"', '\"'\"'warnings'\"'\"'])' && node --input-type=module-typescript -e '\nconst { execFileSync } = await import('\"'\"'node:child_process'\"'\"')\nconst rootClippyConfig = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../../clippy.toml'\"'\"')\nconst rootRustfmtConfig = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../../rustfmt.toml'\"'\"')\nconst onPath = (command) => { try { execFileSync('\"'\"'which'\"'\"', [command], { stdio: '\"'\"'ignore'\"'\"' }); return true } catch { return false } }\nconst pkgConfigOk = () => { try { execFileSync('\"'\"'pkg-config'\"'\"', ['\"'\"'--exists'\"'\"', '\"'\"'wayland-server'\"'\"', '\"'\"'xkbcommon'\"'\"', '\"'\"'libdrm'\"'\"'], { stdio: '\"'\"'ignore'\"'\"' }); return true } catch { return false } }\nconst hostOk = onPath('\"'\"'cargo'\"'\"') && pkgConfigOk()\nconst IMAGE = '\"'\"'localhost/monochromatic/nested-wayland-session'\"'\"'\n// CACHYOS_IMAGE is the CachyOS image this host'\"'\"'s CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository'\"'\"'s cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst cachyosImageCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/cachyos-image.ts'\"'\"')\nconst baseImageArgument = () => execFileSync('\"'\"'node'\"'\"', [cachyosImageCommand, '\"'\"'--image-name'\"'\"', '\"'\"'nested-wayland-session'\"'\"', '\"'\"'--build-argument'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst rustToolchainCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts'\"'\"')\nconst rustToolchainArgument = () => execFileSync('\"'\"'node'\"'\"', [rustToolchainCommand, '\"'\"'--build-argument'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// NEXTEST_VERSION is the cargo-nextest version chromapm.lock.json records; the Containerfile has no default, so a build without it stops.\nconst nextestVersionCommand = (await import('\"'\"'node:path'\"'\"')).resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'\"'\"')\nconst nextestVersionArgument = () => execFileSync('\"'\"'node'\"'\"', [nextestVersionCommand, '\"'\"'cargo-nextest'\"'\"'], { encoding: '\"'\"'utf8'\"'\"', stdio: ['\"'\"'ignore'\"'\"', '\"'\"'pipe'\"'\"', '\"'\"'inherit'\"'\"'] }).trim()\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR): a rootless\n// container sits in its own libpod scope outside this task'\"'\"'s unit, so the launcher'\"'\"'s IOWeight never reaches it. The container\n// takes 2 GiB, 2 CPUs and 512 processes (the cargo-mutants defaultPidsLimit), and the image build the same memory and CPUs.\nconst { containerLimitArguments, imageBuildLimitArguments } = await import(process.getBuiltinModule('\"'\"'node:url'\"'\"').pathToFileURL(process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../container-limit/core/src/index.ts'\"'\"')).href)\nconst { pathDependencyVolumeArguments } = await import(process.getBuiltinModule('\"'\"'node:url'\"'\"').pathToFileURL(process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../container-limit/core/src/crate-path-dependency-mounts.ts'\"'\"')).href)\n// 8g and 1024 processes: the real-Orca browser tests run two at a time on 2 CPUs; 2g starved Firefox and Chromium and concurrent real-Orca tests peaked at 572 tasks, so 512 starved Firefox thread creation (2026-12-22).\nconst containerBound = { memory: '\"'\"'8g'\"'\"', cpus: 2, pidsLimit: 1024 }\nconst containerCargo = (cargoArgs) => {\n  const containerImageBuild = () => {\n    const buildArguments = ['\"'\"'--build-arg'\"'\"', baseImageArgument(), '\"'\"'--build-arg'\"'\"', rustToolchainArgument(), '\"'\"'--build-arg'\"'\"', nextestVersionArgument()]\n    const helper = process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'\"'\"')\n    // The shared image builder mounts the pacman wrapper that tries another mirror.\n    execFileSync('\"'\"'node'\"'\"', [helper, '\"'\"'--image'\"'\"', IMAGE, '\"'\"'--containerfile'\"'\"', '\"'\"'Containerfile'\"'\"', ...imageBuildLimitArguments(containerBound).map((flag) => '\"'\"'--bounding-flag='\"'\"' + flag), '\"'\"'--'\"'\"', ...buildArguments], { stdio: '\"'\"'inherit'\"'\"' })\n  }\n  containerImageBuild()\n  execFileSync('\"'\"'podman'\"'\"', ['\"'\"'run'\"'\"', '\"'\"'--rm'\"'\"', ...containerLimitArguments(containerBound), '\"'\"'--ulimit'\"'\"', '\"'\"'nofile=4096:4096'\"'\"', '\"'\"'--env'\"'\"', '\"'\"'CARGO_BUILD_JOBS=2'\"'\"', '\"'\"'--security-opt'\"'\"', '\"'\"'label=disable'\"'\"', ...pathDependencyVolumeArguments({ crateFolder: process.cwd(), containerCrateFolder: '\"'\"'/work'\"'\"', repositoryRoot: process.getBuiltinModule('\"'\"'node:path'\"'\"').resolve(process.cwd(), '\"'\"'../../..'\"'\"') }), '\"'\"'--volume'\"'\"', `${process.cwd()}:/work`, '\"'\"'--volume'\"'\"', `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`, '\"'\"'--env'\"'\"', '\"'\"'CLIPPY_CONF_DIR=/clippy-conf'\"'\"', '\"'\"'--volume'\"'\"', `${rootRustfmtConfig}:/rustfmt.toml:ro`, '\"'\"'--tmpfs'\"'\"', '\"'\"'/run/user/0:mode=0700'\"'\"', '\"'\"'--env'\"'\"', '\"'\"'XDG_RUNTIME_DIR=/run/user/0'\"'\"', '\"'\"'--volume'\"'\"', '\"'\"'nested-wayland-session-cargo:/cargo'\"'\"', '\"'\"'--workdir'\"'\"', '\"'\"'/work'\"'\"', IMAGE, '\"'\"'cargo'\"'\"', ...cargoArgs], { stdio: '\"'\"'inherit'\"'\"' })\n}\nconst runCargo = (cargoArgs) => { if (hostOk) { execFileSync('\"'\"'cargo'\"'\"', cargoArgs, { stdio: '\"'\"'inherit'\"'\"' }) } else { containerCargo(cargoArgs) } }\n\ncontainerCargo(['\"'\"'nextest'\"'\"', '\"'\"'run'\"'\"', '\"'\"'--run-ignored'\"'\"', '\"'\"'all'\"'\"'])'", needs=[":image"], sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"], at_night=True)
check_script("check.inspect.pointer-title", r"""
const { spawn } = await import('node:child_process')
const { once } = await import('node:events')
const { mkdtempSync, mkdirSync, writeFileSync } = await import('node:fs')
const { tmpdir } = await import('node:os')
const { join } = await import('node:path')
const { default: assert } = await import('node:assert/strict')
// Runs inside the nested session as the hosted command.
const client = async () => {
  const { spawn, spawnSync } = await import('node:child_process')
  const { once } = await import('node:events')
  const { createConnection } = await import('node:net')
  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')
  const { join } = await import('node:path')
  const { createHash } = await import('node:crypto')
  const { setTimeout: wait } = await import('node:timers/promises')
  const { default: assert } = await import('node:assert/strict')
  // Time for the client to draw and commit after it reports a value.
  const settle = 400
  const until = async (label, probe, limit = 10000) => {
    const started = performance.now()
    while (performance.now() - started < limit) {
      const value = probe()
      if (value) return value
      await wait(25)
    }
    assert.fail('timed out waiting for ' + label)
  }
  const control = (socketPath, line) => new Promise((resolve, reject) => {
    const socket = createConnection(socketPath)
    let reply = ''
    socket.on('error', reject)
    socket.on('data', chunk => {
      reply += chunk
      if (reply.includes('\n')) { socket.end(); resolve(reply.trim()) }
    })
    socket.write(line + '\n')
  })
  const startViewer = evidence => {
    const scene = join(evidence, 'scene.slint')
    writeFileSync(scene, [
      'import { Palette } from "std-widgets.slint";',
      'export component Scene inherits Window {',
      '    callback scheme-seen(string);',
      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? "dark"',
      '        : Palette.color-scheme == ColorScheme.light ? "light" : "unknown";',
      '    background: Palette.background;',
      '    init => { root.scheme-seen(root.scheme); }',
      '    changed scheme => { root.scheme-seen(root.scheme); }',
      '    Text {',
      '        text: "Palette.color-scheme: " + root.scheme;',
      '        color: Palette.foreground;',
      '        font-size: 28px;',
      '    }',
      '}',
      '',
    ].join('\n'))
    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })
    const output = []
    viewer.stdout.on('data', chunk => output.push(chunk))
    const reported = () => Buffer.concat(output).toString()
    const seen = () => reported().split('\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))
    const stop = async () => {
      viewer.kill()
      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
    }
    return { reported, seen, stop }
  }
  const screenshot = async (socketPath, evidence, name) => {
    const path = join(evidence, name + '.png')
    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')
    return createHash('sha256').update(readFileSync(path)).digest('hex')
  }
  // The toolkit reports its first value before its first frame is committed, so poll until
  // the screenshot stops being the empty screen captured before the client started.
  const firstFrame = async (socketPath, evidence, emptyHash) => {
    const started = performance.now()
    while (performance.now() - started < 10000) {
      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return
      await wait(50)
    }
    assert.fail('timed out waiting for the client to commit its first frame')
  }

  const [socketPath, evidence] = process.argv.slice(1)
  // The scene starts with one title; a click on it changes the title at runtime.
  const scene = join(evidence, 'pointer-scene.slint')
  writeFileSync(scene, [
    'export component Scene inherits Window {',
    '    title: "first title";',
    '    background: #204060;',
    '    TouchArea { }',
    '    Timer { interval: 6000ms; running: true; triggered => { root.title = "second title"; self.running = false; } }',
    '}',
    '',
  ].join('\n'))
  // WAYLAND_DEBUG makes the client's Wayland library print every event it receives on stderr.
  // The empty screen is captured before the window exists, so the first committed frame is recognised.
  const empty = await screenshot(socketPath, evidence, 'empty')
  const viewer = spawn('slint-viewer', [scene], { stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, WAYLAND_DEBUG: 'client' } })
  const protocol = []
  viewer.stderr.on('data', chunk => protocol.push(chunk))
  const log = () => Buffer.concat(protocol).toString()
  // Polls an asynchronous probe, such as a control answer, until it is truthy or the limit in milliseconds passes.
  const untilAsync = async (label, probe, limit = 10000) => {
    const started = performance.now()
    while (performance.now() - started < limit) {
      if (await probe()) return
      await wait(25)
    }
    assert.fail("timed out waiting for " + label)
  }
  // Pointer events in the order the client received them, as kind plus its arguments.
  const pointerEvents = () => [...log().matchAll(/wl_pointer[@#]\d+\.(enter|leave|motion|button)\(([^)]*)\)/g)]
    .map(match => ({ kind: match[1], args: match[2].split(', ') }))
  const near = (actual, expected) => Math.abs(Number(actual) - expected) < 0.01
  // Every motion reported so far, as numbers in surface coordinates.
  // Every pointer position reported so far: enter carries it as (serial, surface, x, y), motion as (time, x, y).
  const motions = () => pointerEvents().filter(event => event.kind === 'motion' || event.kind === 'enter')
    .map(event => event.kind === 'enter'
      ? { x: Number(event.args[2]), y: Number(event.args[3]) }
      : { x: Number(event.args[1]), y: Number(event.args[2]) })
  // Button events carry (serial, time, button, state); state 1 is pressed and 0 is released.
  const buttons = () => pointerEvents().filter(event => event.kind === 'button')
    .map(event => ({ time: Number(event.args[1]), code: Number(event.args[2]), state: Number(event.args[3]) }))
  try {
    await until('the client to set its first title', () => log().includes('set_title("first title")'), 60000)
    assert.equal(await control(socketPath, 'title'), 'ok first title')
    // A pointer event needs a surface under it, and the window has none until its first frame is committed.
    await untilAsync('the client to commit its first frame', async () => await screenshot(socketPath, evidence, 'first-frame') !== empty, 60000)
    // The app ID is whatever the client's toolkit sent, so the answer must match the protocol log.
    const sent = [...log().matchAll(/xdg_toplevel[@#]\d+\.set_app_id\("([^"]*)"\)/g)].map(match => match[1])
    const expectedAppId = sent.at(-1) ?? ''
    assert.equal(await control(socketPath, 'app-id'), expectedAppId === '' ? 'ok' : 'ok ' + expectedAppId)

    // Hover: enter, then motion at the requested point, with no button event.
    assert.equal(await control(socketPath, 'move 100 100'), 'ok')
    await until('a pointer enter event', () => pointerEvents().some(event => event.kind === 'enter'))
    await until('motion to 100,100', () => motions().some(point => near(point.x, 100) && near(point.y, 100)))
    assert.equal(await control(socketPath, 'move 150 120'), 'ok')
    await until('motion to 150,120', () => motions().some(point => near(point.x, 150) && near(point.y, 120)))
    assert.equal(buttons().length, 0, 'a move pressed a button')

    // Long press: down, a movement while held, a pause of 600 ms, then up.
    assert.equal(await control(socketPath, 'button down'), 'ok')
    assert.match(await control(socketPath, 'button down'), /^err left button is already down$/)
    await until('the press event', () => buttons().some(button => button.code === 0x110 && button.state === 1))
    assert.equal(await control(socketPath, 'move 160 130'), 'ok')
    await until('motion to 160,130 while held', () => motions().some(point => near(point.x, 160) && near(point.y, 130)))
    await wait(600)
    assert.equal(await control(socketPath, 'button up'), 'ok')
    assert.match(await control(socketPath, 'button up'), /^err left button is not down$/)
    await until('the release event', () => buttons().some(button => button.code === 0x110 && button.state === 0))
    const press = buttons().find(button => button.state === 1)
    const release = buttons().find(button => button.state === 0)
    assert(release.time - press.time >= 550, 'release came ' + (release.time - press.time) + ' ms after the press')

    // The protocol order is enter at the first point, the hover motion, the press, the held motion, and the release.
    const order = pointerEvents().map(event => event.kind + (event.kind === 'button' ? event.args[3] : ''))
    const expected = ['enter', 'motion', 'button1', 'motion', 'button0']
    let cursor = 0
    for (const kind of order) {
      if (kind === expected[cursor]) cursor += 1
    }
    assert.equal(cursor, expected.length, 'pointer events out of order: ' + order.join(' '))
    // Live title: the client changes its title on a timer after the first check above, and the answer follows the change.
    await untilAsync('the client title to change', async () => await control(socketPath, 'title') === 'ok second title', 60000)
    console.log('pointer: enter, hover motion, press at ' + press.time + ' ms, release at ' + release.time + ' ms; title follows the change')
  } finally {
    viewer.kill()
    writeFileSync(join(evidence, 'client-protocol.log'), log())
    if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
  }
  console.log('Evidence: ' + evidence)
}
const binary = './target/release/monochromatic-nested-wayland-session'
const evidence = mkdtempSync(join(tmpdir(), 'nested-pointer-title-'))
const socketPath = join(evidence, 'control.sock')
const session = spawn(binary, ['--headless', '--gpu', 'software', '--size', '640x360', '--socket', socketPath, '--', 'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--', socketPath, evidence], { stdio: 'inherit' })
const [code] = await once(session, 'exit')
assert.equal(code, 0, 'pointer and title client failed')
console.log('Pointer and title behaviour verified')
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"])
check_script("check.inspect.accent-color", r"""
const { spawn, spawnSync } = await import('node:child_process')
const { once } = await import('node:events')
const { mkdtempSync, writeFileSync } = await import('node:fs')
const { tmpdir } = await import('node:os')
const { join } = await import('node:path')
const { setTimeout: wait } = await import('node:timers/promises')
const { default: assert } = await import('node:assert/strict')
const runInDecoy = async ({ prefix, sessionOptions, client, clientArguments = [] }) => {
  const evidence = mkdtempSync(join(tmpdir(), prefix))
  const socketPath = join(evidence, 'control.sock')
  const decoyAddress = 'unix:path=' + join(evidence, 'decoy-bus')
  const decoy = spawn('dbus-daemon', ['--session', '--nofork', '--nopidfile', '--nosyslog', '--print-address=1', '--address=' + decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })
  let failure
  try {
    await once(decoy.stdout, 'data')
    const watcher = spawn('dbus-monitor', ['--address', decoyAddress], { stdio: ['ignore', 'pipe', 'inherit'] })
    const watcherOutput = []
    watcher.stdout.on('data', chunk => watcherOutput.push(chunk))
    const watched = () => Buffer.concat(watcherOutput).toString()
    const untilWatched = async text => {
      const started = performance.now()
      while (!watched().includes(text) && performance.now() - started < 3000) await wait(25)
      assert(watched().includes(text), 'decoy session bus watcher did not report ' + text)
    }
    try {
      await untilWatched('NameAcquired')
      const session = spawn('./target/release/monochromatic-nested-wayland-session', [
        '--headless', '--gpu', 'software', '--size', '640x240', '--socket', socketPath, ...sessionOptions, '--',
        'node', '--input-type=module', '-e', 'await (' + client.toString() + ')()', '--',
        socketPath, evidence, decoyAddress, ...clientArguments,
      ], { stdio: 'inherit', env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress } })
      const [code] = await once(session, 'exit')
      assert.equal(code, 0, 'nested client failed')
      // Positive control: the watcher must see a deliberate environment-addressed connection.
      const sentinel = spawnSync('dbus-send', ['--session', '--type=signal', '/sentinel', 'org.example.Sentinel.Ping'], {
        timeout: 3000, env: { ...process.env, DBUS_SESSION_BUS_ADDRESS: decoyAddress },
      })
      assert.equal(sentinel.status, 0, sentinel.stderr.toString())
      await untilWatched('member=Ping')
      writeFileSync(join(evidence, 'decoy-session-bus.log'), watched())
      // Every connection must call Hello first, so one Hello before the sentinel signal is the sentinel itself.
      const beforeSentinel = watched().slice(0, watched().indexOf('member=Ping'))
      assert.equal(beforeSentinel.split('member=Hello').length - 1, 1,
        'something other than the sentinel connected to the decoy session bus')
      assert(!/Notif|JobView|kuiserver|SettingChanged/.test(beforeSentinel), 'service traffic reached the decoy session bus')
      console.log('Decoy session bus saw only the sentinel connection; no service traffic left the private bus')
    } finally {
      watcher.kill()
    }
  } catch (error) {
    failure = error
  } finally {
    decoy.kill()
  }
  console.log('Evidence: ' + evidence)
  if (failure) throw failure
  return evidence
}

// Runs inside the nested session as the hosted command; its environment holds the private bus address.
const client = async () => {
  const { spawn, spawnSync } = await import('node:child_process')
  const { once } = await import('node:events')
  const { createConnection } = await import('node:net')
  const { readFileSync, readdirSync, writeFileSync, mkdirSync } = await import('node:fs')
  const { join } = await import('node:path')
  const { createHash } = await import('node:crypto')
  const { setTimeout: wait } = await import('node:timers/promises')
  const { default: assert } = await import('node:assert/strict')
  // Time for the client to draw and commit after it reports a value.
  const settle = 400
  const until = async (label, probe, limit = 10000) => {
    const started = performance.now()
    while (performance.now() - started < limit) {
      const value = probe()
      if (value) return value
      await wait(25)
    }
    assert.fail('timed out waiting for ' + label)
  }
  const control = (socketPath, line) => new Promise((resolve, reject) => {
    const socket = createConnection(socketPath)
    let reply = ''
    socket.on('error', reject)
    socket.on('data', chunk => {
      reply += chunk
      if (reply.includes('\n')) { socket.end(); resolve(reply.trim()) }
    })
    socket.write(line + '\n')
  })
  const startViewer = evidence => {
    const scene = join(evidence, 'scene.slint')
    writeFileSync(scene, [
      'import { Palette } from "std-widgets.slint";',
      'export component Scene inherits Window {',
      '    callback scheme-seen(string);',
      '    property <string> scheme: Palette.color-scheme == ColorScheme.dark ? "dark"',
      '        : Palette.color-scheme == ColorScheme.light ? "light" : "unknown";',
      '    background: Palette.background;',
      '    init => { root.scheme-seen(root.scheme); }',
      '    changed scheme => { root.scheme-seen(root.scheme); }',
      '    Text {',
      '        text: "Palette.color-scheme: " + root.scheme;',
      '        color: Palette.foreground;',
      '        font-size: 28px;',
      '    }',
      '}',
      '',
    ].join('\n'))
    const viewer = spawn('slint-viewer', ['--on', 'scheme-seen', 'echo scheme-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })
    const output = []
    viewer.stdout.on('data', chunk => output.push(chunk))
    const reported = () => Buffer.concat(output).toString()
    const seen = () => reported().split('\n').filter(line => line.startsWith('scheme-seen ')).map(line => line.slice(12))
    const stop = async () => {
      viewer.kill()
      if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
    }
    return { reported, seen, stop }
  }
  const screenshot = async (socketPath, evidence, name) => {
    const path = join(evidence, name + '.png')
    assert.equal(await control(socketPath, 'screenshot ' + path), 'ok')
    return createHash('sha256').update(readFileSync(path)).digest('hex')
  }
  // The toolkit reports its first value before its first frame is committed, so poll until
  // the screenshot stops being the empty screen captured before the client started.
  const firstFrame = async (socketPath, evidence, emptyHash) => {
    const started = performance.now()
    while (performance.now() - started < 10000) {
      if (await screenshot(socketPath, evidence, 'first-frame') !== emptyHash) return
      await wait(50)
    }
    assert.fail('timed out waiting for the client to commit its first frame')
  }

  const [socketPath, evidence] = process.argv.slice(1)
  const portal = ['--session', '--dest', 'org.freedesktop.portal.Desktop', '--object-path', '/org/freedesktop/portal/desktop']
  const served = () => {
    const result = spawnSync('gdbus', ['call', ...portal, '--method', 'org.freedesktop.portal.Settings.ReadOne', 'org.freedesktop.appearance', 'accent-color'], { timeout: 3000 })
    assert.equal(result.status, 0, result.stderr.toString())
    return result.stdout.toString().trim()
  }
  // The three doubles of the (ddd) setting, read back from gdbus's text form.
  const servedColor = () => served().match(/[0-9.]+/g).map(Number)
  const monitor = spawn('gdbus', ['monitor', ...portal], { stdio: ['ignore', 'pipe', 'inherit'] })
  const monitorOutput = []
  monitor.stdout.on('data', chunk => monitorOutput.push(chunk))
  const monitored = () => Buffer.concat(monitorOutput).toString()
  const signals = () => monitored().split('\n').filter(line => line.includes('SettingChanged') && line.includes('accent-color'))
  const scene = join(evidence, 'accent.slint')
  writeFileSync(scene, [
    'import { Palette } from "std-widgets.slint";',
    'export component Scene inherits Window {',
    '    callback accent-seen(string);',
    '    property <string> accent: "hue \\{Math.round(Palette.accent-background.to-oklch().hue)}";',
    '    background: Palette.background;',
    '    // slint-viewer attaches its handler after the component is created, so a value applied before',
    '    // then would never be reported by init; a timer reports the current value until the task ends.',
    '    Timer { interval: 200ms; running: true; triggered => { root.accent-seen(root.accent); } }',
    '    Rectangle { background: Palette.accent-background; }',
    '}',
    '',
  ].join('\n'))
  const viewer = spawn('slint-viewer', ['--on', 'accent-seen', 'echo accent-seen $1', scene], { stdio: ['ignore', 'pipe', 'inherit'] })
  const output = []
  viewer.stdout.on('data', chunk => output.push(chunk))
  const seen = () => Buffer.concat(output).toString().split('\n').filter(line => line.startsWith('accent-seen ')).map(line => line.slice(12))
  const hue = text => Number(text.replace(/\D/g, String()))
  try {
    await until('the bus monitor to attach', () => monitor.exitCode === null && monitored().includes('Monitoring signals'))
    assert.deepEqual(servedColor(), [0x35 / 255, 0x84 / 255, 0xE4 / 255])
    await until('Slint to report a hue', () => seen().length > 0)
    const blue = hue(seen().at(-1))
    // Negative control: the color already served changes nothing and emits nothing.
    assert.equal(await control(socketPath, 'accent-color 3584E4'), 'ok unchanged')
    // Positive control: a real change reaches the bus monitor, the setting, and the toolkit.
    assert.equal(await control(socketPath, 'accent-color FF7800'), 'ok changed')
    await until('the accent signal', () => signals().length === 1)
    assert.deepEqual(servedColor(), [1, 0x78 / 255, 0])
    await until('Slint to report another hue', () => hue(seen().at(-1)) !== blue)
    const orange = hue(seen().at(-1))
    assert(Math.abs(orange - blue) > 90, 'the reported hue barely moved: ' + blue + ' -> ' + orange)
    assert.equal(await control(socketPath, 'accent-color FF7800'), 'ok unchanged')
    assert.match(await control(socketPath, 'accent-color orange'), /^err accent-color must be six hexadecimal digits \(RRGGBB\), got: orange$/)
    assert.equal(signals().length, 1)
    // The color scheme was not requested, so it stays unserved and its verb says why.
    assert.match(await control(socketPath, 'color-scheme dark'), /^err color-scheme needs the private appearance portal/)
    writeFileSync(join(evidence, 'accent-seen.log'), seen().join('\n'))
    console.log('Slint accent hue: ' + seen().join(' -> ') + ' (blue ' + blue + ', orange ' + orange + ')')
  } finally {
    monitor.kill()
    viewer.kill()
    if (viewer.exitCode === null && viewer.signalCode === null) await once(viewer, 'exit')
  }
}
await runInDecoy({ prefix: 'nested-accent-color-', sessionOptions: ['--accent-color', '3584E4'], client })
console.log('Nested accent color verified')
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_DATA_DIRS", "XDG_DATA_HOME"])
check_script("check.inspect.input", r"""
const { spawn } = await import('node:child_process')
const { once } = await import('node:events')
const { createConnection } = await import('node:net')
const { mkdtempSync, mkdirSync, writeFileSync, readFileSync, existsSync, openSync, realpathSync } = await import('node:fs')
const { tmpdir } = await import('node:os')
const { join } = await import('node:path')
const { setTimeout: wait } = await import('node:timers/promises')
const { default: assert } = await import('node:assert/strict')
const binary = process.env.NWS_BINARY ?? './target/release/monochromatic-nested-wayland-session'
const evidence = mkdtempSync(join(tmpdir(), 'nested-input-'))
// Every key, pointer, and size report of the scene is one line on the client's standard output, prefixed with the scene name.
const scene = name => [
  'export component Scene inherits Window {',
  '    callback ev(string);',
  '    property <int> seq;',
  '    function emit(text: string) { root.seq += 1; root.ev(root.seq + "@" + text); }',
  '    background: #202020;',
  '    pure function name(t: string) -> string {',
  '        if (t == Key.F1) { return "F1"; } if (t == Key.F5) { return "F5"; } if (t == Key.F10) { return "F10"; }',
  '        if (t == Key.F12) { return "F12"; } if (t == Key.F24) { return "F24"; } if (t == Key.Menu) { return "Menu"; }',
  '        if (t == Key.Insert) { return "Insert"; } if (t == Key.Delete) { return "Delete"; } if (t == Key.Home) { return "Home"; }',
  '        if (t == Key.End) { return "End"; } if (t == Key.PageUp) { return "PageUp"; } if (t == Key.PageDown) { return "PageDown"; }',
  '        if (t == Key.SysReq) { return "SysReq"; } if (t == Key.Pause) { return "Pause"; } if (t == Key.ScrollLock) { return "ScrollLock"; }',
  '        if (t == Key.Shift) { return "Shift"; } if (t == Key.Control) { return "Control"; } if (t == Key.Alt) { return "Alt"; }',
  '        if (t == Key.Meta) { return "Meta"; } if (t == Key.RightArrow) { return "Right"; } if (t == Key.LeftArrow) { return "Left"; }',
  '        if (t == Key.Escape) { return "Escape"; } if (t == Key.Return) { return "Return"; } if (t == " ") { return "Space"; }',
  '        return t;',
  '    }',
  '    function mods(m: KeyboardModifiers) -> string {',
  '        return (m.control ? "C" : "-") + (m.shift ? "S" : "-") + (m.alt ? "A" : "-") + (m.meta ? "M" : "-");',
  '    }',
  '    FocusScope {',
  '        capture-key-pressed(e) => { root.emit("kp:" + root.name(e.text) + ":" + (e.repeat ? "R" : "n") + ":" + root.mods(e.modifiers)); reject }',
  '        capture-key-released(e) => { root.emit("kr:" + root.name(e.text)); reject }',
  '        init => { self.focus(); }',
  '        TextInput {',
  '            x: 0px; y: 0px; width: 500px; height: 40px; color: white; font-size: 24px;',
  '            edited => { root.emit("text:" + self.text); }',
  '            init => { self.focus(); }',
  '        }',
  '    }',
  '    TouchArea {',
  '        x: 0px; y: 60px; width: parent.width; height: parent.height - 60px; mouse-cursor: pointer;',
  '        scroll-event(e) => { root.emit("scroll:" + e.delta-x / 1px + "," + e.delta-y / 1px + ":" + root.mods(e.modifiers)); return accept; }',
  '        pointer-event(e) => { root.emit("ptr:" + (e.kind == PointerEventKind.down ? "down" : e.kind == PointerEventKind.up ? "up" : "other")',
  '            + ":" + (e.button == PointerEventButton.left ? "left" : e.button == PointerEventButton.right ? "right" : "other")',
  '            + ":" + root.mods(e.modifiers) + ":" + self.mouse-x / 1px + "," + self.mouse-y / 1px); }',
  '        double-clicked => { root.emit("double"); }',
  '        moved => { root.emit("moved:" + self.mouse-x / 1px + "," + self.mouse-y / 1px); }',
  '    }',
  '    changed width => { root.emit("size:" + self.width / 1px + "x" + self.height / 1px); }',
  '    changed height => { root.emit("size:" + self.width / 1px + "x" + self.height / 1px); }',
  '    Timer { interval: 700ms; running: true; triggered => { root.emit("ready"); self.running = false; } }',
  '}',
  '',
].join('\n').replace('Scene', name)
mkdirSync(evidence, { recursive: true })
writeFileSync(join(evidence, 'scene-a.slint'), scene('SceneA'))
writeFileSync(join(evidence, 'scene-b.slint'), scene('SceneB'))
// A GTK 4 window that prints the file paths GTK itself decodes from a dropped text/uri-list.
writeFileSync(join(evidence, 'drop-target.py'), [
  'import gi, json',
  'gi.require_version("Gtk", "4.0")',
  'from gi.repository import Gtk, Gdk, GLib',
  'loop = GLib.MainLoop()',
  'win = Gtk.Window(title="drop target")',
  'win.set_default_size(400, 300)',
  'target = Gtk.DropTarget.new(Gdk.FileList, Gdk.DragAction.COPY)',
  'def on_drop(_target, value, x, y):',
  '    print("DROP " + json.dumps([f.get_path() for f in value.get_files()]), flush=True)',
  '    return True',
  'target.connect("drop", on_drop)',
  'win.add_controller(target)',
  'win.present()',
  'loop.run()',
  '',
].join('\n'))
// A scene with a button, a checked box, and a label, to read back through AT-SPI.
writeFileSync(join(evidence, 'accessible.slint'), [
  'import { Button, CheckBox } from "std-widgets.slint";',
  'export component Scene inherits Window {',
  '    background: #202020;',
  '    VerticalLayout {',
  '        padding: 10px; spacing: 10px;',
  '        Button { text: "Play"; }',
  '        CheckBox { text: "Shuffle"; checked: true; }',
  '        Text { text: "Now playing: Bj\u00f6rk"; color: white; accessible-role: text; }',
  '    }',
  '}',
  '',
].join('\n'))
const results = []
// NWS_CHECKS is a regular expression that selects checks by name, for a quick run of a few.
const selected = process.env.NWS_CHECKS === undefined ? undefined : new RegExp(process.env.NWS_CHECKS)
const check = async (name, body) => {
  if (selected !== undefined && !selected.test(name)) return
  try {
    await body()
    results.push({ name, ok: true })
    console.log('PASS ' + name)
  } catch (error) {
    results.push({ name, ok: false, message: String(error.message ?? error) })
    console.log('FAIL ' + name + ': ' + String(error.message ?? error).split('\n')[0])
  }
}
const control = (socketPath, line) => new Promise((resolve, reject) => {
  const socket = createConnection(socketPath)
  let reply = ''
  socket.on('error', reject)
  socket.on('data', chunk => {
    reply += chunk
    if (reply.includes('\n')) { socket.end(); resolve(reply.trim()) }
  })
  socket.write(line + '\n')
})
const untilTrue = async (label, probe, limit = 10000) => {
  const started = performance.now()
  while (performance.now() - started < limit) {
    if (await probe()) return
    await wait(25)
  }
  assert.fail('timed out waiting for ' + label)
}
// Starts a nested session that hosts `client`, and returns its control and the lines the client printed.
const startSession = async ({ name, options = [], client, env = {} }) => {
  const socketPath = join(evidence, name + '.sock')
  const output = []
  const session = spawn(binary, ['--headless', '--gpu', 'software', '--socket', socketPath, ...options, '--', ...client], {
    stdio: ['ignore', 'pipe', openSync(join(evidence, name + '-session.log'), 'w')], env: { ...process.env, ...env },
  })
  session.stdout.on('data', chunk => output.push(chunk))
  const lines = () => Buffer.concat(output).toString().split('\n').filter(Boolean)
  const exited = once(session, 'exit')
  await untilTrue('the control socket of ' + name, () => existsSync(socketPath), 30000)
  const ctl = async line => {
    for (let attempt = 0; ; attempt += 1) {
      try { return await control(socketPath, line) } catch (error) {
        if (attempt > 40) throw error
        await wait(100)
      }
    }
  }
  // The viewer runs one process per report, so lines can arrive out of order; each carries its sequence number.
  // Only the unbroken run from 1 is trusted, so a late straggler never reorders what a check sees.
  const events = () => {
    const bySequence = new Map(lines().filter(line => line.startsWith('EV ')).map(line => {
      const [sequence, ...payload] = line.slice(3).split('@')
      return [Number(sequence), payload.join('@')]
    }))
    // The first reports can be lost before the viewer installs its handler, so counting starts at the "ready" report.
    const ready = [...bySequence].find(([, payload]) => payload === 'ready')
    if (ready === undefined) return []
    const ordered = []
    while (bySequence.has(ready[0] + 1 + ordered.length)) ordered.push(bySequence.get(ready[0] + 1 + ordered.length))
    return ordered
  }
  const stop = async () => {
    try { await ctl('quit') } catch { session.kill() }
    await exited
  }
  return { ctl, lines, events, stop, session, socketPath }
}
// Waits for a promise, failing after `limit` milliseconds so a feature that does not work cannot hang the task.
const within = async (promise, label, limit = 15000) => {
  let timer
  const timeout = new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('timed out waiting for ' + label)), limit) })
  try { return await Promise.race([promise, timeout]) } finally { clearTimeout(timer) }
}
const pngSize = path => { const buffer = readFileSync(path); return [buffer.readUInt32BE(16), buffer.readUInt32BE(20)] }
const viewer = file => ['slint-viewer', '--on', 'ev', 'echo EV $1', file]
// Sends a command and returns the events the client reported until `done` accepts them, or 3 s pass.
const act = async (s, command, done = events => events.length > 0, limit = 3000) => {
  const before = s.events().length
  const reply = await s.ctl(command)
  const started = performance.now()
  while (performance.now() - started < limit && !done(s.events().slice(before))) await wait(25)
  return { reply, events: s.events().slice(before) }
}
const A = await startSession({
  name: 'a', options: ['--size', '800x600', '--repeat-rate', '20', '--repeat-delay', '100'],
  client: ['env', 'WAYLAND_DEBUG=client', ...viewer(join(evidence, 'scene-a.slint'))],
})
try {
  await untilTrue('the scene to report ready', () => A.lines().some(line => line.endsWith('@ready')), 60000)
  await wait(500)

  //#region keys: names, raw codes, chords
  await check('key f10 by name', async () => {
    const { reply, events } = await act(A, 'key f10', events => events.includes('kr:F10'))
    assert.equal(reply, 'ok'); assert.deepEqual(events, ['kp:F10:n:----', 'kr:F10'])
  })
  await check('key code:68 is evdev F10', async () => {
    const { reply, events } = await act(A, 'key code:68', events => events.includes('kr:F10'))
    assert.equal(reply, 'ok'); assert.deepEqual(events, ['kp:F10:n:----', 'kr:F10'])
  })
  await check('key Menu opens the context-menu key', async () => {
    const { events } = await act(A, 'key Menu', events => events.includes('kr:Menu'))
    assert.deepEqual(events, ['kp:Menu:n:----', 'kr:Menu'])
  })
  await check('key shift+F10 presses the modifier first and releases it last', async () => {
    const { events } = await act(A, 'key shift+F10', events => events.includes('kr:Shift'))
    assert.deepEqual(events, ['kp:Shift:n:-S--', 'kp:F10:n:-S--', 'kr:F10', 'kr:Shift'])
  })
  await check('key ctrl+shift+f12 reaches F12 with both modifiers in order', async () => {
    // F13 to F24 depend on the host's xkeyboard-config; 2.47 maps F24, older versions map it to an XF86 shortcut.
    const { events } = await act(A, 'key Ctrl+Shift+F12', events => events.includes('kr:Control'))
    assert.deepEqual(events, ['kp:Control:n:C---', 'kp:Shift:n:CS--', 'kp:F12:n:CS--', 'kr:F12', 'kr:Shift', 'kr:Control'])
  })
  await check('key names for the navigation and system cluster', async () => {
    for (const [name, seen] of [['Insert', 'Insert'], ['Delete', 'Delete'], ['Home', 'Home'], ['End', 'End'], ['Page_Up', 'PageUp'],
      ['PgDn', 'PageDown'], ['Print', 'SysReq'], ['Pause', 'Pause'], ['Scroll_Lock', 'ScrollLock'], ['F1', 'F1'], ['F12', 'F12']]) {
      const { events } = await act(A, 'key ' + name, events => events.includes('kr:' + seen))
      assert.deepEqual(events, ['kp:' + seen + ':n:----', 'kr:' + seen], name)
    }
  })
  await check('key press and release of a chord keep the keys down between', async () => {
    const pressed = await act(A, 'key ctrl+shift+f5 press', events => events.includes('kp:F5:n:CS--'))
    assert.deepEqual(pressed.events, ['kp:Control:n:C---', 'kp:Shift:n:CS--', 'kp:F5:n:CS--'])
    const released = await act(A, 'key ctrl+shift+f5 release', events => events.includes('kr:Control'))
    assert.deepEqual(released.events, ['kr:F5', 'kr:Shift', 'kr:Control'])
  })
  await check('key refuses an unknown name and presses nothing for a chord with one', async () => {
    const before = A.events().length
    assert.equal(await A.ctl('key bogus'), 'err unknown key: bogus')
    assert.equal(await A.ctl('key ctrl+nokey+f10'), 'err unknown key: nokey')
    assert.equal(await A.ctl('key code:99999'), 'err unknown key: code:99999')
    await wait(300)
    assert.equal(A.events().length, before)
  })
  await check('repeat-info reads and sets the announced pair', async () => {
    assert.equal(await A.ctl('repeat-info'), 'ok rate=20 delay=100')
    assert.equal(await A.ctl('repeat-info 20 100'), 'ok unchanged')
    assert.equal(await A.ctl('repeat-info 30 150'), 'ok changed')
    assert.equal(await A.ctl('repeat-info'), 'ok rate=30 delay=150')
    assert.equal(await A.ctl('repeat-info 20 100'), 'ok changed')
  })
  await check('key hold makes the client repeat a non-modifier key at the announced rate', async () => {
    const { events } = await act(A, 'key Right hold 1000', events => events.includes('kr:Right'), 4000)
    const repeats = events.filter(event => event === 'kp:Right:R:----').length
    // 20 repeats a second after 100 ms leaves about 18 repeats in a second; the client's timer sets the exact count.
    assert(repeats >= 12 && repeats <= 24, 'repeat events: ' + repeats)
    assert.equal(events[0], 'kp:Right:n:----'); assert.equal(events.at(-1), 'kr:Right')
  })
  await check('key hold on a modifier produces no repeats', async () => {
    const { events } = await act(A, 'key Shift hold 800', events => events.includes('kr:Shift'), 4000)
    assert.deepEqual(events, ['kp:Shift:n:-S--', 'kr:Shift'])
  })
  await check('repeat-info with rate 0 turns client repeat off', async () => {
    assert.equal(await A.ctl('repeat-info 0 100'), 'ok changed')
    const { events } = await act(A, 'key Right hold 600', events => events.includes('kr:Right'), 4000)
    assert.deepEqual(events, ['kp:Right:n:----', 'kr:Right'])
    assert.equal(await A.ctl('repeat-info 20 100'), 'ok changed')
  })
  //#endregion

  //#region type: Unicode text delivered as key text
  const typed = async (text, expected) => {
    // The text field accumulates; the last text event after the command is the whole text so far.
    const { reply } = await act(A, 'type ' + text, events => events.some(event => event === 'text:' + expected), 6000)
    assert.equal(reply, 'ok')
    assert(A.events().some(event => event === 'text:' + expected), 'no text event ' + expected + '; last was ' + A.events().filter(event => event.startsWith('text:')).at(-1))
  }
  await check('type delivers US text with Shift', async () => { await typed('Hello!', 'Hello!') })
  await check('type delivers accented Latin text (Björk)', async () => { await typed('Björk', 'Hello!Björk') })
  await check('type delivers kana', async () => { await typed('かめりあ', 'Hello!Björkかめりあ') })
  await check('type delivers Hangul, CJK, and an emoji outside the BMP', async () => {
    await typed('한국어日本😀', 'Hello!Björkかめりあ한국어日本😀')
  })
  await check('type restores the keymap so later keys are ordinary', async () => {
    // The last typed character's release can still be in flight.
    await wait(500)
    // The client's own protocol log shows every keymap it was sent, by size in bytes: the first is the session's,
    // and typing off-layout text sends a larger one with the spare keys and then the first one again.
    const sizes = [...readFileSync(join(evidence, 'a-session.log'), 'utf8').matchAll(/wl_keyboard[@#]\d+\.keymap\(\d+, fd \d+, (\d+)\)/g)].map(match => Number(match[1]))
    assert(sizes.length >= 3, 'keymap events seen: ' + sizes.join(','))
    assert(Math.max(...sizes) > sizes[0], 'typing never sent a keymap with spare keys: ' + sizes.join(','))
    assert.equal(sizes.at(-1), sizes[0], 'the last keymap is not the original one: ' + sizes.join(','))
    const { events } = await act(A, 'key ctrl+a', events => events.includes('kr:Control'))
    assert.deepEqual(events, ['kp:Control:n:C---', 'kp:a:n:C---', 'kr:a', 'kr:Control'])
  })
  await check('type refuses a control character before sending any key', async () => {
    const before = A.events().length
    assert.equal(await A.ctl('type a\u0001b'), 'err type cannot send the control character U+0001 at position 1')
    await wait(300)
    assert.equal(A.events().length, before)
  })
  //#endregion

  //#region resize: exact sizes
  for (const [width, height] of [[599, 401], [600, 400], [601, 399], [443, 300]]) {
    await check('resize ' + width + 'x' + height + ' is exact in the screenshot and in the client', async () => {
      const { reply } = await act(A, 'resize ' + width + ' ' + height, events => events.includes('size:' + width + 'x' + height), 5000)
      assert.equal(reply, 'ok')
      assert(A.events().includes('size:' + width + 'x' + height), 'the client never reported ' + width + 'x' + height)
      const path = join(evidence, 'resize-' + width + '.png')
      assert.equal(await A.ctl('screenshot ' + path), 'ok')
      assert.deepEqual(pngSize(path), [width, height])
    })
  }
  await check('resize at a fractional scale rounds the capture, not the logical size', async () => {
    assert.equal(await A.ctl('resize 599 400'), 'ok')
    assert.equal(await A.ctl('scale 1.25'), 'ok changed')
    const path = join(evidence, 'resize-scaled.png')
    assert.equal(await A.ctl('screenshot ' + path), 'ok')
    assert.deepEqual(pngSize(path), [749, 500])
    assert.equal(await A.ctl('scale 1'), 'ok changed')
    assert.equal(await A.ctl('resize 800 600'), 'ok')
  })
  //#endregion

  //#region pointer
  await wait(500)
  await check('click count=2 is a double click', async () => {
    const { events } = await act(A, 'click 100 200 left count=2 interval=60', events => events.filter(event => event.startsWith('ptr:up')).length >= 2)
    assert(events.includes('double'), events.join(' '))
    assert.equal(events.filter(event => event.startsWith('ptr:down:left')).length, 2)
  })
  await check('click with mods holds the modifiers during the press', async () => {
    const { events } = await act(A, 'click 100 200 right mods=ctrl+shift', events => events.includes('kr:Control'))
    assert(events.includes('ptr:down:right:CS--:100,140'), events.join(' '))
    assert(events.indexOf('kp:Shift:n:CS--') < events.indexOf('ptr:down:right:CS--:100,140'))
    assert(events.indexOf('ptr:up:right:CS--:100,140') < events.indexOf('kr:Shift'))
  })
  await check('wheel of one notch, a quarter notch, and with ctrl', async () => {
    const whole = await act(A, 'wheel 100 200 0 1', events => events.some(event => event.startsWith('scroll:')))
    assert(whole.events.includes('scroll:0,-60:----'), whole.events.join(' '))
    const quarter = await act(A, 'wheel 100 200 0 0.25', events => events.some(event => event.startsWith('scroll:')))
    assert(quarter.events.some(event => /^scroll:-?0,-2\.5:----$/.test(event)), quarter.events.join(' '))
    const held = await act(A, 'wheel 100 200 0 1 mods=ctrl', events => events.includes('kr:Control'))
    assert(held.events.some(event => event.startsWith('scroll:') && event.endsWith(':C---')), held.events.join(' '))
    assert.match(await A.ctl('wheel 100 200 0 0.001'), /^err wheel amounts are both smaller/)
  })
  await check('scroll delivers touchpad pixel deltas in steps', async () => {
    const { events } = await act(A, 'scroll 100 200 0 30 steps=3 step-ms=20', events => events.filter(event => event.startsWith('scroll:')).length >= 4)
    const deltas = events.filter(event => event.startsWith('scroll:')).map(event => Number(event.split(':')[1].split(',')[1]))
    assert.equal(deltas.slice(0, 3).reduce((sum, value) => sum + value, 0), -30, events.join(' '))
  })
  await check('drag moves in steps between press and release', async () => {
    const { events } = await act(A, 'drag 50 100 250 100 steps=4 step-ms=30', events => events.some(event => event.startsWith('ptr:up')), 4000)
    const moved = events.filter(event => event.startsWith('moved:')).map(event => Number(event.slice(6).split(',')[0]))
    assert.deepEqual(moved, [100, 150, 200, 250], events.join(' '))
    assert(events.findIndex(event => event.startsWith('ptr:down')) < events.findIndex(event => event.startsWith('moved:')))
    assert(events.findIndex(event => event.startsWith('moved:250')) < events.findIndex(event => event.startsWith('ptr:up')))
  })
  await check('cursor reports the shape the client asked for under the pointer', async () => {
    await A.ctl('move 100 200'); await untilTrue('pointer cursor', async () => await A.ctl('cursor') === 'ok pointer')
    await A.ctl('move 100 20'); await untilTrue('text cursor', async () => await A.ctl('cursor') === 'ok text')
  })
  //#endregion

  //#region windows
  await check('windows, focus, display, and close', async () => {
    const windows = await A.ctl('windows')
    assert.match(windows, /^ok 1 index=0 app-id=\S* title=SceneA%20-%20scene-a\.slint%20-%20Slint%20Viewer focused=true$/)
    assert.match(await A.ctl('focus'), /^ok index=0 .* focused=true$/)
    assert.match(await A.ctl('display'), /^ok wayland-\d+$/)
    assert.equal(await A.ctl('close 5'), 'err no window with index 5; there are 1')
  })
  await check('a11y without --accessibility names the option to add', async () => {
    assert.equal(await A.ctl('a11y'), 'err no accessibility service (start with --accessibility)')
  })
  //#endregion

  //#region focus return with a second client
  const display = (await A.ctl('display')).slice(3)
  const secondClient = async signal => {
    const second = spawn('slint-viewer', ['--on', 'ev', 'echo EV $1', join(evidence, 'scene-b.slint')], {
      env: { ...process.env, WAYLAND_DISPLAY: display }, stdio: ['ignore', 'pipe', openSync(join(evidence, 'second-client.log'), 'a')],
    })
    const secondOutput = []
    second.stdout.on('data', chunk => secondOutput.push(chunk))
    const secondExited = once(second, 'exit')
    await untilTrue('a second window', async () => (await A.ctl('windows')).startsWith('ok 2 '), 30000)
    await untilTrue('keyboard focus on the second window', async () => (await A.ctl('focus')).includes('title=SceneB'), 5000)
    await A.ctl('key x')
    await untilTrue('the key to reach the second window', () => Buffer.concat(secondOutput).toString().includes('kp:x:n'))
    return { second, secondExited, signal }
  }
  await check('focus returns to the first window after the second one is terminated', async () => {
    const { second, secondExited } = await secondClient('SIGTERM')
    second.kill('SIGTERM'); await within(secondExited, 'the second client to exit')
    await untilTrue('focus back on the first window', async () => (await A.ctl('focus')).includes('title=SceneA'), 5000)
    const { events } = await act(A, 'key y', events => events.includes('kr:y'))
    assert.deepEqual(events.filter(event => !event.startsWith('text:')), ['kp:y:n:----', 'kr:y'])
  })
  await check('focus returns to the first window after the second client is killed', async () => {
    const { second, secondExited } = await secondClient('SIGKILL')
    second.kill('SIGKILL'); await within(secondExited, 'the second client to exit')
    await untilTrue('focus back on the first window', async () => (await A.ctl('focus')).includes('title=SceneA'), 5000)
    const { events } = await act(A, 'key z', events => events.includes('kr:z'))
    assert.deepEqual(events.filter(event => !event.startsWith('text:')), ['kp:z:n:----', 'kr:z'])
  })
  await check('close asks the focused window to close and focus returns', async () => {
    const { second, secondExited } = await secondClient('close')
    assert.equal(await A.ctl('close'), 'ok')
    try { await within(secondExited, 'the second client to close after the close request') } catch (error) { second.kill('SIGKILL'); throw error }
    await untilTrue('focus back on the first window', async () => (await A.ctl('focus')).includes('title=SceneA'), 5000)
  })
  //#endregion
} finally {
  await A.stop()
}

//#region drop-file: names with spaces, several files, GTK decodes them
mkdirSync(join(evidence, 'drop work', 'my dir'), { recursive: true })
const dropFiles = ['my dir/a b.mp3', '100%.mp3', 'ö 日本 #1.mp3', "q'uote.mp3"]
for (const file of dropFiles) writeFileSync(join(evidence, 'drop work', file), '')
const D = await startSession({
  name: 'd', options: ['--size', '800x600'],
  client: ['python3', join(evidence, 'drop-target.py')],
  env: { GSETTINGS_BACKEND: 'memory', GTK_USE_PORTAL: '0', NO_AT_BRIDGE: '1' },
})
try {
  await untilTrue('the drop target window', async () => (await D.ctl('windows')).startsWith('ok 1 '), 60000)
  await wait(1500)
  const drops = () => D.lines().filter(line => line.startsWith('DROP ')).map(line => JSON.parse(line.slice(5)))
  // The compositor resolves each path with canonicalize, so the expected paths are resolved the same way.
  const resolved = file => realpathSync(join(evidence, 'drop work', file))
  await check('drop-file with a quoted path that has spaces drops the exact file', async () => {
    assert.equal(await D.ctl('drop-file "' + join(evidence, 'drop work', dropFiles[0]) + '"'), 'ok')
    await untilTrue('the drop', () => drops().length >= 1, 8000)
    assert.deepEqual(drops()[0], [resolved(dropFiles[0])])
  })
  await check('drop-file takes several files and a position, with percent, non-ASCII, hash, and quote characters', async () => {
    const quoted = dropFiles.slice(1).map(file => '"' + join(evidence, 'drop work', file) + '"').join(' ')
    assert.equal(await D.ctl('drop-file ' + quoted + ' at 300 200'), 'ok')
    await untilTrue('the second drop', () => drops().length >= 2, 8000)
    assert.deepEqual(drops()[1], dropFiles.slice(1).map(resolved))
  })
  await check('drop-file fails whole for a file that does not exist', async () => {
    const reply = await D.ctl('drop-file "' + join(evidence, 'drop work', 'nope b.mp3') + '"')
    assert.match(reply, /^err resolving drop-file path .*nope b\.mp3/)
    await wait(500)
    assert.equal(drops().length, 2)
  })
} finally {
  await D.stop()
}
//#endregion

//#region accessibility: the toolkit's tree over a private AT-SPI bus
const T = await startSession({
  name: 't', options: ['--size', '400x300', '--accessibility'],
  client: ['slint-viewer', join(evidence, 'accessible.slint')],
})
try {
  await check('a11y lists the button, the checked box, and the label the toolkit publishes', async () => {
    let answer = ''
    await untilTrue('the application tree', async () => {
      answer = await T.ctl('a11y')
      return answer.includes('role=push%20button name=Play')
    }, 30000)
    const records = answer.replace(/^ok \d+ /, '').split('; ')
    assert(records[0].startsWith('depth=0 role=application name=slint-viewer'), records[0])
    assert(records.some(record => /^depth=1 role=frame .* states=\S*focused\S* bounds=0,0,400,300$/.test(record)), answer)
    assert(records.some(record => /^depth=2 role=push%20button name=Play states=\S*focusable\S* bounds=10,10,380,\d+$/.test(record)), answer)
    assert(records.some(record => /^depth=2 role=check%20box name=Shuffle states=checked,\S* bounds=/.test(record)), answer)
    assert(records.some(record => record.startsWith('depth=2 role=label name=Now%20playing%3A%20Bj%C3%B6rk ')), answer)
  })
} finally {
  await T.stop()
}
//#endregion

const failed = results.filter(result => !result.ok)
console.log('Evidence: ' + evidence)
console.log(results.length - failed.length + ' of ' + results.length + ' input checks passed')
if (failed.length > 0) {
  for (const result of failed) console.log('FAILED ' + result.name + ': ' + result.message)
  process.exit(1)
}
""", needs=[":build"], sees=["DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CURRENT_DESKTOP", "XDG_DATA_DIRS", "XDG_DATA_HOME", "XDG_SESSION_TYPE"])
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
