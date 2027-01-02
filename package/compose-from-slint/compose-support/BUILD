# Pants task definitions for this package.

files(
    name="sources",
    sources=["**/*", "!**/build/**", "!**/.gradle/**", "!**/.kotlin/**"],
)

# task //package/compose-from-slint/compose-support:test
# Workspace: runs Gradle through the Android app's wrapper; Gradle reads and writes build folders in the checkout
adhoc_tool(
    name="test",
    runnable="//:sh",
    args=["-c", "../../music-player/android-app/gradlew :support:testDebugUnitTest --no-daemon --console=plain"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "../../ide/app/asset/font/InterVariable.ttf",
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

# task //package/compose-from-slint/compose-support:lint
# Workspace: compiles the support module and its tests without running them
adhoc_tool(
    name="lint",
    runnable="//:sh",
    args=[
        "-c",
        "../../music-player/android-app/gradlew :support:compileDebugKotlin :support:compileDebugUnitTestKotlin --no-daemon --console=plain",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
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
package_reads(files_of=["ide/app"])
check("check.test", "sh -c '../../music-player/android-app/gradlew :support:testDebugUnitTest --no-daemon --console=plain'", sees=["JAVA_HOME", "ANDROID_HOME", "ANDROID_SDK_ROOT", "DBUS_SESSION_BUS_ADDRESS"])
check_repository_lint()
