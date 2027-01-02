# Pants task definitions for this package.

files(
    name="sources",
    sources=["**/*", "!**/build/**", "!**/.gradle/**", "!**/.kotlin/**"],
)

# task //package/compose-from-slint/compile-test:test
# Workspace: runs Gradle through the Android app's wrapper; Gradle reads and writes build folders in the checkout
adhoc_tool(
    name="test",
    runnable="//:sh",
    args=[
        "-c",
        "../../music-player/android-app/gradlew :app:testDebugUnitTest --no-daemon --console=plain -PcomposeFromSlintBinary=\"$PWD/../cli/target/release/compose-from-slint\"",
    ],
    execution_dependencies=[":sources", "//:gitignore", "//package/compose-from-slint/cli:build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "../cli/example/**",
        "../compose-support/fixtures/**",
        "../../music-player/desktop-app/ui/**/*.slint",
        "../../music-player/desktop-app/asset/icon.svg",
        "../../ide/app/asset/font/InterVariable.ttf",
        "../../font/roboto-flex/**",
        "../../gradle/switch-library-sites/switch-library-sites.gradle.kts",
        "../../../.cargo/config.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "JAVA_HOME",
        "ANDROID_HOME",
        "ANDROID_SDK_ROOT",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
    ],
    timeout=1200,
    log_output=True,
)

# task //package/compose-from-slint/compile-test:lint
# Workspace: compiles the generator's Kotlin and its tests without running them
adhoc_tool(
    name="lint",
    runnable="//:sh",
    args=[
        "-c",
        "../../music-player/android-app/gradlew :app:compileDebugKotlin :app:compileDebugUnitTestKotlin --no-daemon --console=plain -PcomposeFromSlintBinary=\"$PWD/../cli/target/release/compose-from-slint\"",
    ],
    execution_dependencies=[":sources", "//:gitignore", "//package/compose-from-slint/cli:build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "../cli/example/**",
        "../compose-support/fixtures/**",
        "../../music-player/desktop-app/ui/**/*.slint",
        "../../music-player/desktop-app/asset/icon.svg",
        "../../ide/app/asset/font/InterVariable.ttf",
        "../../font/roboto-flex/**",
        "../../gradle/switch-library-sites/switch-library-sites.gradle.kts",
        "../../../.cargo/config.toml",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "JAVA_HOME",
        "ANDROID_HOME",
        "ANDROID_SDK_ROOT",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
    ],
    timeout=1200,
    log_output=True,
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(files_of=["compose-from-slint/cli", "compose-from-slint/compose-support", "font/roboto-flex", "gradle/switch-library-sites", "ide/app", "music-player/desktop-app"])
check("check.test", "sh -c '../../music-player/android-app/gradlew :app:testDebugUnitTest --no-daemon --console=plain -PcomposeFromSlintBinary=\"$PWD/../cli/target/release/compose-from-slint\"'", needs=["//package/compose-from-slint/cli:build"], sees=["JAVA_HOME", "ANDROID_HOME", "ANDROID_SDK_ROOT", "DBUS_SESSION_BUS_ADDRESS"])
check_repository_lint()
