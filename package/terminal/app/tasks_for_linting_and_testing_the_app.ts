/**
 Package lint, clippy and test tasks translated from the matching mise.toml for monorepo-task-cli.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

/**
 Task declarations this module contributes to the package task file.
 */
const tasks: PackageTaskFile = {
  "lint": {
    description: "cargo check (host if Zig + dev libs present, else container)",
    env: {
      "SLINT_ENABLE_EXPERIMENTAL_FEATURES":"",
      "LIBCLANG_PATH":"/usr/lib64"
    },
    run: {
      shell: "node --input-type=module-typescript -e",
      run: `const { execFileSync } = await import('node:child_process')
const { globSync } = await import('node:fs')
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR).
// The repository-root clippy.toml, mounted read-only outside /work and named by CLIPPY_CONF_DIR, is the only home of
// the fleet-wide disallowed-methods ban that [lints.clippy] only activates; clippy reads the nearest clippy.toml up
// from the crate directory, and the container mounts only the package directory at /work.
const { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
// 4 GiB and 4 CPUs bound the Ghostty plus Slint compile (this package's own bound before the weight); 1024 processes is the IDE's
// bound for 4 CPUs (package/ide/app/bin/container-bounds.ts). Measured 2026-11-08T19:53:09-05:00 on a build that\n// reused a warm target directory: peak 3,188,219,904 bytes (2.97 GiB) of 4 GiB, 235 threads of 1024, 207 throttled\n// CPU periods of 2260, no kill. 4 GiB is 74 percent used, so it is not loose (doc/handover/container-limits-everywhere.md).
const containerBound = { memory: '4g', cpus: 4, pidsLimit: 1024 }
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'fontconfig', 'freetype2'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && onPath('zig') && pkgConfigOk()
const { clangResourceEnvironment } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), 'bin/clang-resource-directory.ts')).href)
const hostEnv = () => ({ ...process.env, ...clangResourceEnvironment(), ZIG_GLOBAL_CACHE_DIR: \`\${process.cwd()}/target/zig-global-cache\` })
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (cachyos-v4, -v3 or plain), resolved by the repository's
// cachyos-image command; it throws on a host that is not x86-64, because these images have no Alpine variant.
const cachyosBuildArguments = (imageName) => ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts'), '--image-name', imageName, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()]
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainBuildArguments = () => ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts'), '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()]
// ZIG_ARCHIVE_URL and ZIG_ARCHIVE_SHA256 are the Zig archive chromapm.lock.json records for this host; the Containerfile has no default, so a build without them stops.
const zigArchiveBuildArguments = () => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'zig'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim().split(String.fromCharCode(10)).flatMap((line) => ['--build-arg', line])
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
const containerCargo = (cargoArgs) => {
  containerImageBuild({ image: 'localhost/monochromatic/terminal', containerfile: 'Containerfile', buildArguments: [...cachyosBuildArguments('terminal'), ...rustToolchainBuildArguments(), ...zigArchiveBuildArguments()] })
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--security-opt', 'label=disable', '--volume', \`\${process.cwd()}:/work\`, '--volume', \`\${process.cwd()}/../../../clippy.toml:/clippy-conf/clippy.toml:ro\`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', 'terminal-cargo:/cargo', '--workdir', '/work', 'localhost/monochromatic/terminal', 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit', env: hostEnv() }) } else { containerCargo(cargoArgs) } }

runCargo(['check'])
`
    },
  },
  "lint:clippy": {
    description: "Run clippy with warnings denied (host if Zig + dev libs present, else container)",
    env: {
      "SLINT_ENABLE_EXPERIMENTAL_FEATURES":"",
      "LIBCLANG_PATH":"/usr/lib64"
    },
    run: {
      shell: "node --input-type=module-typescript -e",
      run: `const { execFileSync } = await import('node:child_process')
const { globSync } = await import('node:fs')
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR).
// The repository-root clippy.toml, mounted read-only outside /work and named by CLIPPY_CONF_DIR, is the only home of
// the fleet-wide disallowed-methods ban that [lints.clippy] only activates; clippy reads the nearest clippy.toml up
// from the crate directory, and the container mounts only the package directory at /work.
const { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
// 4 GiB and 4 CPUs bound the Ghostty plus Slint compile (this package's own bound before the weight); 1024 processes is the IDE's
// bound for 4 CPUs (package/ide/app/bin/container-bounds.ts). Measured 2026-11-08T19:53:09-05:00 on a build that\n// reused a warm target directory: peak 3,188,219,904 bytes (2.97 GiB) of 4 GiB, 235 threads of 1024, 207 throttled\n// CPU periods of 2260, no kill. 4 GiB is 74 percent used, so it is not loose (doc/handover/container-limits-everywhere.md).
const containerBound = { memory: '4g', cpus: 4, pidsLimit: 1024 }
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'fontconfig', 'freetype2'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && onPath('zig') && pkgConfigOk()
const { clangResourceEnvironment } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), 'bin/clang-resource-directory.ts')).href)
const hostEnv = () => ({ ...process.env, ...clangResourceEnvironment(), ZIG_GLOBAL_CACHE_DIR: \`\${process.cwd()}/target/zig-global-cache\` })
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (cachyos-v4, -v3 or plain), resolved by the repository's
// cachyos-image command; it throws on a host that is not x86-64, because these images have no Alpine variant.
const cachyosBuildArguments = (imageName) => ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts'), '--image-name', imageName, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()]
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainBuildArguments = () => ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts'), '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()]
// ZIG_ARCHIVE_URL and ZIG_ARCHIVE_SHA256 are the Zig archive chromapm.lock.json records for this host; the Containerfile has no default, so a build without them stops.
const zigArchiveBuildArguments = () => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'zig'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim().split(String.fromCharCode(10)).flatMap((line) => ['--build-arg', line])
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
const containerCargo = (cargoArgs) => {
  containerImageBuild({ image: 'localhost/monochromatic/terminal', containerfile: 'Containerfile', buildArguments: [...cachyosBuildArguments('terminal'), ...rustToolchainBuildArguments(), ...zigArchiveBuildArguments()] })
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--security-opt', 'label=disable', '--volume', \`\${process.cwd()}:/work\`, '--volume', \`\${process.cwd()}/../../../clippy.toml:/clippy-conf/clippy.toml:ro\`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', 'terminal-cargo:/cargo', '--workdir', '/work', 'localhost/monochromatic/terminal', 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit', env: hostEnv() }) } else { containerCargo(cargoArgs) } }

runCargo(['clippy', '--release', '--all-targets', '--', '--deny', 'warnings'])
`
    },
  },
  "format:clippy": {
    description: "Apply clippy's machine-applicable suggestions in place (host if Zig + dev libs present, else container)",
    env: {
      "SLINT_ENABLE_EXPERIMENTAL_FEATURES":"",
      "LIBCLANG_PATH":"/usr/lib64"
    },
    run: {
      shell: "node --input-type=module-typescript -e",
      run: `const { execFileSync } = await import('node:child_process')
const { globSync } = await import('node:fs')
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR).
// The repository-root clippy.toml, mounted read-only outside /work and named by CLIPPY_CONF_DIR, is the only home of
// the fleet-wide disallowed-methods ban that [lints.clippy] only activates; clippy reads the nearest clippy.toml up
// from the crate directory, and the container mounts only the package directory at /work.
const { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
// 4 GiB and 4 CPUs bound the Ghostty plus Slint compile (this package's own bound before the weight); 1024 processes is the IDE's
// bound for 4 CPUs (package/ide/app/bin/container-bounds.ts). Measured 2026-11-08T19:53:09-05:00 on a build that\n// reused a warm target directory: peak 3,188,219,904 bytes (2.97 GiB) of 4 GiB, 235 threads of 1024, 207 throttled\n// CPU periods of 2260, no kill. 4 GiB is 74 percent used, so it is not loose (doc/handover/container-limits-everywhere.md).
const containerBound = { memory: '4g', cpus: 4, pidsLimit: 1024 }
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'fontconfig', 'freetype2'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && onPath('zig') && pkgConfigOk()
const { clangResourceEnvironment } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), 'bin/clang-resource-directory.ts')).href)
const hostEnv = () => ({ ...process.env, ...clangResourceEnvironment(), ZIG_GLOBAL_CACHE_DIR: \`\${process.cwd()}/target/zig-global-cache\` })
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (cachyos-v4, -v3 or plain), resolved by the repository's
// cachyos-image command; it throws on a host that is not x86-64, because these images have no Alpine variant.
const cachyosBuildArguments = (imageName) => ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts'), '--image-name', imageName, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()]
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainBuildArguments = () => ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts'), '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()]
// ZIG_ARCHIVE_URL and ZIG_ARCHIVE_SHA256 are the Zig archive chromapm.lock.json records for this host; the Containerfile has no default, so a build without them stops.
const zigArchiveBuildArguments = () => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'zig'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim().split(String.fromCharCode(10)).flatMap((line) => ['--build-arg', line])
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
const containerCargo = (cargoArgs) => {
  containerImageBuild({ image: 'localhost/monochromatic/terminal', containerfile: 'Containerfile', buildArguments: [...cachyosBuildArguments('terminal'), ...rustToolchainBuildArguments(), ...zigArchiveBuildArguments()] })
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--security-opt', 'label=disable', '--volume', \`\${process.cwd()}:/work\`, '--volume', \`\${process.cwd()}/../../../clippy.toml:/clippy-conf/clippy.toml:ro\`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', 'terminal-cargo:/cargo', '--workdir', '/work', 'localhost/monochromatic/terminal', 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit', env: hostEnv() }) } else { containerCargo(cargoArgs) } }

runCargo(['clippy', '--fix', '--allow-dirty', '--allow-staged', '--allow-no-vcs', '--all-targets'])
`
    },
  },
  "test": {
    description: "cargo nextest run (host if Zig + dev libs present, else container)",
    env: {
      "SLINT_ENABLE_EXPERIMENTAL_FEATURES":"",
      "LIBCLANG_PATH":"/usr/lib64"
    },
    run: {
      shell: "node --input-type=module-typescript -e",
      run: `const { execFileSync } = await import('node:child_process')
const { globSync } = await import('node:fs')
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR).
// The repository-root clippy.toml, mounted read-only outside /work and named by CLIPPY_CONF_DIR, is the only home of
// the fleet-wide disallowed-methods ban that [lints.clippy] only activates; clippy reads the nearest clippy.toml up
// from the crate directory, and the container mounts only the package directory at /work.
const { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
// 4 GiB and 4 CPUs bound the Ghostty plus Slint compile (this package's own bound before the weight); 1024 processes is the IDE's
// bound for 4 CPUs (package/ide/app/bin/container-bounds.ts). Measured 2026-11-08T19:53:09-05:00 on a build that\n// reused a warm target directory: peak 3,188,219,904 bytes (2.97 GiB) of 4 GiB, 235 threads of 1024, 207 throttled\n// CPU periods of 2260, no kill. 4 GiB is 74 percent used, so it is not loose (doc/handover/container-limits-everywhere.md).
const containerBound = { memory: '4g', cpus: 4, pidsLimit: 1024 }
const onPath = (command) => { try { execFileSync('which', [command], { stdio: 'ignore' }); return true } catch { return false } }
const pkgConfigOk = () => { try { execFileSync('pkg-config', ['--exists', 'fontconfig', 'freetype2'], { stdio: 'ignore' }); return true } catch { return false } }
const hostOk = onPath('cargo') && onPath('zig') && pkgConfigOk()
const { clangResourceEnvironment } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), 'bin/clang-resource-directory.ts')).href)
const hostEnv = () => ({ ...process.env, ...clangResourceEnvironment(), ZIG_GLOBAL_CACHE_DIR: \`\${process.cwd()}/target/zig-global-cache\` })
// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (cachyos-v4, -v3 or plain), resolved by the repository's
// cachyos-image command; it throws on a host that is not x86-64, because these images have no Alpine variant.
const cachyosBuildArguments = (imageName) => ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/cachyos-image.ts'), '--image-name', imageName, '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()]
// RUST_TOOLCHAIN is the nightly chromapm.lock.json records; the Containerfile has no default, so a build without it stops.
const rustToolchainBuildArguments = () => ['--build-arg', execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-rust-toolchain.ts'), '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()]
// ZIG_ARCHIVE_URL and ZIG_ARCHIVE_SHA256 are the Zig archive chromapm.lock.json records for this host; the Containerfile has no default, so a build without them stops.
const zigArchiveBuildArguments = () => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts'), 'zig'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim().split(String.fromCharCode(10)).flatMap((line) => ['--build-arg', line])
// containerImageBuild builds the image when it is missing or was built from other build arguments than these (the digest rides on the image as a label and also covers the local images in baseImages), so an image never outlives the lock row it was built from; force builds regardless, boundingFlags limit the build without entering the digest.
const containerImageBuild = ({ image, containerfile, buildArguments, force = false, baseImages = [], boundingFlags = [] }) => execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts'), '--image', image, '--containerfile', containerfile, ...(force ? ['--force'] : []), ...baseImages.flatMap((baseImage) => ['--base-image', baseImage]), ...boundingFlags.map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit' })
const containerCargo = (cargoArgs) => {
  containerImageBuild({ image: 'localhost/monochromatic/terminal', containerfile: 'Containerfile', buildArguments: [...cachyosBuildArguments('terminal'), ...rustToolchainBuildArguments(), ...zigArchiveBuildArguments()] })
  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(containerBound), '--security-opt', 'label=disable', '--volume', \`\${process.cwd()}:/work\`, '--volume', \`\${process.cwd()}/../../../clippy.toml:/clippy-conf/clippy.toml:ro\`, '--env', 'CLIPPY_CONF_DIR=/clippy-conf', '--volume', 'terminal-cargo:/cargo', '--workdir', '/work', 'localhost/monochromatic/terminal', 'cargo', ...cargoArgs], { stdio: 'inherit' })
}
const runCargo = (cargoArgs) => { if (hostOk) { execFileSync('cargo', cargoArgs, { stdio: 'inherit', env: hostEnv() }) } else { containerCargo(cargoArgs) } }

runCargo(['nextest', 'run', '--release'])
`
    },
  },
};

export default tasks;
