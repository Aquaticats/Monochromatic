# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**", "!build/**", "!**/build/**"])

# Keep RUSTUP_TOOLCHAIN with RUSTUP_HOME for Cargo and Gradle. The Android targets are installed
# on the compiler in chromapm.lock.json and can be missing from the runner's default compiler.
# task //package/music-player/android-app:build:native
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="build.native",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync, readdirSync, readFileSync, rmSync } = await import(\"node:fs\");\nconst { join } = await import(\"node:path\");\nconst sdk = process.env.ANDROID_HOME;\nif (!sdk) {\n  throw new Error(\"ANDROID_HOME is unset; the android-sdk tool exports it. Run `pants --no-pantsd run //:chromapm.install` at the repo root and start the run with the repository environment.\");\n}\nconst ndkDir = join(sdk, \"ndk\");\n// An NDK install is a version dir carrying the CMake toolchain file; ignore anything else.\nconst ndks = existsSync(ndkDir)\n  ? readdirSync(ndkDir).filter((e) => existsSync(join(ndkDir, e, \"build\", \"cmake\", \"android.toolchain.cmake\")))\n  : [];\nif (ndks.length === 0) {\n  throw new Error(`No NDK under ${ndkDir}; run \\`pants --no-pantsd export-codegen //:prepare.android\\` once to install it.`);\n}\n// Pick the highest version, matching cargo-ndk's own autodetect choice.\nconst ndkHome = join(ndkDir, ndks.sort((a, b) => a.localeCompare(b, undefined, { numeric: true })).at(-1));\nconst toolchainFile = join(ndkHome, \"build\", \"cmake\", \"android.toolchain.cmake\");\n// Self-heal against poisoned opusic-sys CMake caches for both ABIs. A configure\n// without the Android toolchain, against another NDK, or before this checkout was\n// moved leaves compiler checks and absolute CMAKE_CACHEFILE_DIR paths that CMake\n// never re-evaluates. Purge only caches whose toolchain, target path, or x86 SSE\n// marker is wrong; healthy caches stay incremental.\nconst buildRoots = [\"target/aarch64-linux-android\", \"target/x86_64-linux-android\"];\nfor (const buildRoot of buildRoots) {\n  if (!existsSync(buildRoot)) {\n    continue;\n  }\n  for (const profile of readdirSync(buildRoot)) {\n    const profBuild = join(buildRoot, profile, \"build\");\n    if (!existsSync(profBuild)) {\n      continue;\n    }\n    for (const entry of readdirSync(profBuild)) {\n      // Cargo stores build scripts either as opusic-sys-<hash> or opusic-sys/<hash>.\n      const cacheRoots = entry === \"opusic-sys\"\n        ? readdirSync(join(profBuild, entry)).map((hash) => join(entry, hash))\n        : entry.startsWith(\"opusic-sys-\")\n          ? [entry]\n          : [];\n      for (const cacheRoot of cacheRoots) {\n        const cacheDir = join(process.cwd(), profBuild, cacheRoot, \"out\", \"build\");\n        const cachePath = join(cacheDir, \"CMakeCache.txt\");\n        if (!existsSync(cachePath)) {\n          continue;\n        }\n        const cache = readFileSync(cachePath, \"utf8\");\n        const currentDirectory = `CMAKE_CACHEFILE_DIR:INTERNAL=${cacheDir}`;\n        const healthy = cache.includes(toolchainFile)\n          && cache.includes(currentDirectory)\n          && !cache.includes(\"SSE1_SUPPORTED:INTERNAL=1\");\n        if (!healthy) {\n          console.log(`Purging poisoned opusic-sys CMake cache (forces clean reconfigure): ${join(profBuild, cacheRoot)}`);\n          rmSync(join(profBuild, cacheRoot), { recursive: true, force: true });\n        }\n      }\n    }\n  }\n}\n// cargo-ndk autodetects the NDK for its own Rust cross-toolchain, but it does NOT\n// export ANDROID_NDK_HOME to child build scripts. opusic-sys (bundled libopus)\n// reads ANDROID_NDK_HOME to apply the CMake android toolchain; without it that\n// build silently falls back to a HOST compile (and a /usr/local install). So set\n// it explicitly, derived from the checkout's SDK environment, keeping the build self-contained.\nconst { execFileSync } = await import(\"node:child_process\");\n// Build both 64-bit ABIs in one invocation: arm64-v8a for physical devices and\n// x86_64 for emulators (which run the x86_64 system image on an x86_64 host). A\n// repeated -t makes cargo-ndk cross-compile each and drop libmusicplayer_native.so\n// into the matching jniLibs/<abi>/ dir (jniLibs/arm64-v8a, jniLibs/x86_64). Without\n// the x86_64 .so the app dies on an x86_64 emulator with UnsatisfiedLinkError\n// (\"library libmusicplayer_native.so not found\") the instant PlaybackService loads\n// the engine. Both ABIs inherit the NDK 29 linker's 16KB max-page-size default, so\n// neither trips the emulator's non-16KB-alignment warning. The 32-bit ABIs\n// (armeabi-v7a, x86) are intentionally omitted: no current target needs them.\nexecFileSync(\n  \"cargo\",\n  [\"ndk\", \"-t\", \"arm64-v8a\", \"-t\", \"x86_64\", \"--platform\", \"26\", \"-o\", \"../app/src/main/jniLibs\", \"build\", \"--release\"],\n  { stdio: \"inherit\", env: { ...process.env, ANDROID_NDK_HOME: ndkHome } },\n);"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/package/music-player/android-app/rust",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../sound-output-recovery/Cargo.toml", "../sound-output-recovery/src/**", "../../file-read-ahead/core-rust/Cargo.toml", "../../file-read-ahead/core-rust/src/**", "../search-core/Cargo.toml", "../search-core/src/**", "../search-core/uniffi.toml", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:build
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="build",
    runnable="//:sh",
    args=["-c", "./gradlew :app:assembleDebug --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore", ":build.native"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:build:release
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="build.release",
    runnable="//:sh",
    args=["-c", "./gradlew :app:assembleRelease --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore", ":build.native"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "MUSIC_PLAYER_KEYSTORE_FILE", "MUSIC_PLAYER_KEYSTORE_PASSWORD", "MUSIC_PLAYER_KEY_ALIAS", "MUSIC_PLAYER_KEY_PASSWORD", "MUSIC_PLAYER_REQUIRE_RELEASE_SIGNING", "MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/music-player/android-app:build:test-tool:invented-library
# A test app of its own that serves a library of invented songs to the system's folder picker
# (tools/invented-library-provider/README.md). javac with every warning an error is its lint.
adhoc_tool(
    name="build.test-tool.invented-library",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const { execFileSync } = await import(\"node:child_process\");\nconst { mkdirSync, readdirSync, rmSync, existsSync } = await import(\"node:fs\");\nconst { join } = await import(\"node:path\");\nconst sdk = process.env.ANDROID_HOME;\nif (!sdk) { throw new Error(\"ANDROID_HOME is unset; the android-sdk tool exports it.\"); }\nconst byVersion = (dir) => join(sdk, dir, readdirSync(join(sdk, dir)).sort((a, b) => a.localeCompare(b, undefined, { numeric: true })).at(-1));\nconst tools = byVersion(\"build-tools\");\nconst platform = join(byVersion(\"platforms\"), \"android.jar\");\nconst run = (command, ...args) => execFileSync(command, args, { stdio: \"inherit\" });\nrmSync(\"dist\", { recursive: true, force: true });\nmkdirSync(\"dist/classes\", { recursive: true });\nmkdirSync(\"dist/dex\", { recursive: true });\nconst sources = readdirSync(\"src/dev/probe/library\").map((name) => join(\"src/dev/probe/library\", name));\nrun(join(tools, \"aapt2\"), \"link\", \"-o\", \"dist/base.apk\", \"--manifest\", \"AndroidManifest.xml\", \"-I\", platform);\nrun(\"javac\", \"-Xlint:all\", \"-Xlint:-options\", \"-Werror\", \"-source\", \"8\", \"-target\", \"8\", \"-classpath\", platform, \"-d\", \"dist/classes\", ...sources);\nconst classes = readdirSync(\"dist/classes/dev/probe/library\").map((name) => join(\"dist/classes/dev/probe/library\", name));\nrun(join(tools, \"d8\"), \"--lib\", platform, \"--min-api\", \"26\", \"--output\", \"dist/dex\", ...classes);\nrun(\"zip\", \"-q\", \"-j\", \"dist/base.apk\", \"dist/dex/classes.dex\");\nrun(join(tools, \"zipalign\"), \"-f\", \"4\", \"dist/base.apk\", \"dist/aligned.apk\");\nrun(\"keytool\", \"-genkeypair\", \"-keystore\", \"dist/throwaway.keystore\", \"-storepass\", \"throwaway\", \"-keypass\", \"throwaway\", \"-alias\", \"throwaway\", \"-keyalg\", \"RSA\", \"-dname\", \"CN=throwaway\", \"-validity\", \"30\");\nrun(join(tools, \"apksigner\"), \"sign\", \"--ks\", \"dist/throwaway.keystore\", \"--ks-pass\", \"pass:throwaway\", \"--out\", \"dist/invented-library.apk\", \"dist/aligned.apk\");\n"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/package/music-player/android-app/tools/invented-library-provider",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["tools/invented-library-provider/AndroidManifest.xml", "tools/invented-library-provider/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/music-player/android-app:notices
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_notices_step_0",
    runnable="//:sh",
    args=["-c", "./gradlew :app:licenseeAndroidRelease :app:collectAndroidLibraryNotices --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_notices_step_1",
    runnable="//:node",
    args=["../desktop-app/bin/third-party-notices.mjs", "--product", "android", "--crate", "rust", "--output", "app/build/third-party-licenses/THIRD-PARTY-LICENSES.txt", "--android-libraries", "app/build/reports/licensee/androidRelease/artifacts.json", "--android-library-notices", "app/build/third-party-licenses/android-library-notices.txt"],
    execution_dependencies=[":sources", "//:gitignore", ":_notices_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="notices",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_notices_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:install
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="install",
    runnable="//:sh",
    args=["-c", "./gradlew :app:installDebug --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore", ":build.native"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "DBUS_SESSION_BUS_ADDRESS", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES", "USER", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/music-player/android-app:run:release
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="run.release",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import(\"node:child_process\");\nconst { join } = await import(\"node:path\");\nconst sdk = process.env.ANDROID_HOME;\nif (!sdk) {\n  throw new Error(\"ANDROID_HOME is unset; the android-sdk tool exports it. Run `pants --no-pantsd run //:chromapm.install` at the repo root and start the run with the repository environment.\");\n}\nconst adb = join(sdk, \"platform-tools\", \"adb\");\n// Install the optimized release APK. Gradle's installRelease already targets every\n// attached device, so no per-device loop is needed for the install itself.\nexecFileSync(\"./gradlew\", [\":app:installRelease\", \"--no-daemon\", \"--console=plain\"], { stdio: \"inherit\" });\n// Enumerate attached devices. `adb devices` prints a header line, then one\n// \"<serial>\\t<state>\" line per device. Keep only the entries whose state is\n// exactly `device` (drop the header and any `offline` / `unauthorized` entries).\nconst serials = execFileSync(adb, [\"devices\"], { encoding: \"utf8\" })\n  .split(\"\\n\")\n  .slice(1)\n  .map((line) => line.trim())\n  .filter((line) => line.length > 0)\n  .map((line) => line.split(\"\\t\"))\n  .filter((parts) => parts[1] === \"device\")\n  .map((parts) => parts[0]);\nif (serials.length === 0) {\n  throw new Error(\"No attached device in `device` state; connect or boot one, then re-run.\");\n}\n// Launch MainActivity on each device, pinning -s <serial> so a multi-device attach\n// no longer fails with \"more than one device/emulator\".\nfor (const serial of serials) {\n  console.log(`Launching on ${serial}`);\n  execFileSync(adb, [\"-s\", serial, \"shell\", \"am\", \"start\", \"-n\", \"dev.monochromatic.musicplayer/.MainActivity\"], { stdio: \"inherit\" });\n}"],
    execution_dependencies=[":sources", "//:gitignore", ":build.release"],
    workdir=".",
    runnable_dependencies=["//:adb"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/music-player/android-app:test:unit
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:test:native
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.native",
    runnable="//:sh",
    args=["-c", "cargo nextest run --locked --no-fail-fast"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/package/music-player/android-app/rust",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:test:unit:app
# The app's own suite: every host unit test under app/src/test, the Compose wiring tests included, with no --tests
# filter. test.unit runs the TypeScript tests of bin/ and test.native the Rust tests, so neither of them starts these.
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.unit.app",
    runnable="//:sh",
    args=["-c", "./gradlew :app:testDebugUnitTest --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    # The suite took 549 s on a GitHub runner with its compile (run 51681402680, 2026-12-24); twice that and more.
    timeout=1200,
    log_output=True,
)

# task //package/music-player/android-app:test:heading
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.heading",
    runnable="//:sh",
    args=["-c", "./gradlew :app:testDebugUnitTest --tests '*.DeckHeadingWiringTest' --tests '*.DeckLayoutRulesTest' --tests '*.DeckOwnRowWiringTest' --tests '*.TabletopRowHopWiringTest.thePlayerScreenHopsTheDecksOwnText' --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:test:file-details
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.file-details",
    runnable="//:sh",
    args=["-c", "./gradlew :app:testDebugUnitTest --tests '*.TrackDetailsMessagesTest' --tests '*.FeedbackPillHoldWiringTest' --tests '*.TrackMenuPopupModelTest' --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:test:instrumented:build
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.instrumented.build",
    runnable="//:sh",
    args=["-c", "./gradlew :app:assembleDebug :app:assembleDebugAndroidTest --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore", ":build.native"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:test:instrumented
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.instrumented",
    runnable="//:node",
    args=["bin/instrumented-runner.ts", "full"],
    execution_dependencies=[":sources", "//:gitignore", ":test.instrumented.build"],
    workdir=".",
    runnable_dependencies=["//:ffmpeg"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/music-player/android-app:test:instrumented:device
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="test.instrumented.device",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiY2xhc3MiLCJ2YXJpYWRpYyI6ZmFsc2UsInJlcXVpcmVkIjp0cnVlLCJkZWZhdWx0IjoiZGV2Lm1vbm9jaHJvbWF0aWMubXVzaWNwbGF5ZXIuUGVha1N3ZWVwV29ya2VyVGVzdCJ9XSwiZW52aXJvbm1lbnQiOnsidXNhZ2VfY2xhc3MiOiJkZXYubW9ub2Nocm9tYXRpYy5tdXNpY3BsYXllci5QZWFrU3dlZXBXb3JrZXJUZXN0In19 WyJub2RlIiwgImJpbi9pbnN0cnVtZW50ZWQtcnVubmVyLnRzIiwgImRldmljZSJd \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":test.instrumented.build"],
    workdir=".",
    tags=["manual"],
)

# task //package/music-player/android-app:lint
# Android Lint and detekt. Each is a target of its own, so a failing one never keeps the other from running where a
# caller starts them by name, as the push checks do.
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":lint.detekt", ":lint.android"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
)

# task //package/music-player/android-app:lint:android
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.android",
    runnable="//:sh",
    args=["-c", "./gradlew :app:lintDebug --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:lint:detekt
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.detekt",
    runnable="//:sh",
    args=["-c", "../../linter/kotlin/gradlew --project-dir ../../linter/kotlin detektCheck -PdetektInput=../../music-player/android-app/app/src --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:format:clippy
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.clippy",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync, readdirSync } = await import(\"node:fs\")\nconst { join } = await import(\"node:path\")\nconst { execFileSync } = await import(\"node:child_process\")\nconst sdk = process.env.ANDROID_HOME\nif (!sdk) {\n  throw new Error(\"ANDROID_HOME is unset; run `pants --no-pantsd run //:chromapm.install` at the repo root and start the run with the repository environment.\")\n}\nconst ndkDir = join(sdk, \"ndk\")\nconst ndks = existsSync(ndkDir)\n  ? readdirSync(ndkDir).filter((entry) => existsSync(join(ndkDir, entry, \"build\", \"cmake\", \"android.toolchain.cmake\")))\n  : []\nif (ndks.length === 0) {\n  throw new Error(`No NDK under ${ndkDir}; run \\`pants --no-pantsd export-codegen //:prepare.android\\` once to install it.`)\n}\nconst ndkHome = join(ndkDir, ndks.sort((left, right) => left.localeCompare(right, undefined, { numeric: true })).at(-1))\nconst runAndroidClippy = (cargoArgs) => {\n  execFileSync(\n    \"cargo\",\n    [\"ndk\", \"--target\", \"arm64-v8a\", \"--target\", \"x86_64\", \"--platform\", \"26\", ...cargoArgs],\n    { stdio: \"inherit\", env: { ...process.env, ANDROID_NDK_HOME: ndkHome } },\n  )\n}\n\nrunAndroidClippy([\"clippy\", \"--fix\", \"--allow-dirty\", \"--allow-staged\", \"--allow-no-vcs\", \"--all-targets\"])"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/package/music-player/android-app/rust",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:lint:clippy
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.clippy",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync, readdirSync } = await import(\"node:fs\")\nconst { join } = await import(\"node:path\")\nconst { execFileSync } = await import(\"node:child_process\")\nconst sdk = process.env.ANDROID_HOME\nif (!sdk) {\n  throw new Error(\"ANDROID_HOME is unset; run `pants --no-pantsd run //:chromapm.install` at the repo root and start the run with the repository environment.\")\n}\nconst ndkDir = join(sdk, \"ndk\")\nconst ndks = existsSync(ndkDir)\n  ? readdirSync(ndkDir).filter((entry) => existsSync(join(ndkDir, entry, \"build\", \"cmake\", \"android.toolchain.cmake\")))\n  : []\nif (ndks.length === 0) {\n  throw new Error(`No NDK under ${ndkDir}; run \\`pants --no-pantsd export-codegen //:prepare.android\\` once to install it.`)\n}\nconst ndkHome = join(ndkDir, ndks.sort((left, right) => left.localeCompare(right, undefined, { numeric: true })).at(-1))\nconst runAndroidClippy = (cargoArgs) => {\n  execFileSync(\n    \"cargo\",\n    [\"ndk\", \"--target\", \"arm64-v8a\", \"--target\", \"x86_64\", \"--platform\", \"26\", ...cargoArgs],\n    { stdio: \"inherit\", env: { ...process.env, ANDROID_NDK_HOME: ndkHome } },\n  )\n}\n\nrunAndroidClippy([\"clippy\", \"--release\", \"--all-targets\", \"--\", \"--deny\", \"warnings\"])"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/package/music-player/android-app/rust",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/android-app:clean
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="clean",
    runnable="//:sh",
    args=["-c", "./gradlew clean --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["CONTEXT.md", "DECISION.peak-sweep-parallelism.md", "HANDOVER.peak-sweep-optimization.md", "README.md", "app/**", "bin/**", "build.gradle.kts", "gradle/**", "gradle.properties", "gradlew", "gradlew.bat", "kotlin-rust-boundary.md", "package.json", "pants-compare.json", "rust/**", "settings.gradle.kts", "../../gradle/switch-library-sites/switch-library-sites.gradle.kts", "tabletop-hinge-band-frames-2026-12-03.md", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "ANDROID_HOME", "ANDROID_NDK_HOME", "ANDROID_SERIAL", "FORBIDDEN_STRINGS_RULES", "JAVA_HOME", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    log_output=True,
)
