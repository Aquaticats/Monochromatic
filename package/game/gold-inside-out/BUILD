# Local tasks only. The game, Android library and generator each own their Cargo lock.
files(
    name="sources",
    sources=[
        "**/*",
        "!**/target/**",
        "!**/*.keystore",
        "!**/*.jks",
        "!**/*.apk",
        "!**/*.tape",
        "!assets/**",
        "!src/render/pictures.rs",
        "!phone/res/mipmap-xxxhdpi/**",
    ],
)

adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--locked", "--bin", "gold-inside-out"],
    execution_dependencies=[":generate.art", ":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lint.bake",
    runnable="//:cargo",
    args=["check", "--manifest-path", "bake/Cargo.toml", "--locked", "--all-targets"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:cargo",
    args=["check", "--locked", "--all-targets"],
    execution_dependencies=[":generate.art", ":lint.bake", ":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# The clippy rules each Cargo.toml here declares. The job of the Rust linters starts every target of this name.
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "-D", "warnings"],
    execution_dependencies=[":generate.art", ":lint.clippy.bake", ":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lint.clippy.bake",
    runnable="//:cargo",
    args=["clippy", "--manifest-path", "bake/Cargo.toml", "--locked", "--all-targets", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# Most of the phone's library is compiled only for Android, so its clippy needs the NDK as build.android does.
adhoc_tool(
    name="lint.clippy.phone",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        """
import { execFileSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
const env = process.env;
const latestNdk = () => {
  const sdk = env.ANDROID_HOME || env.ANDROID_SDK_ROOT;
  if (!sdk) throw new Error('Set ANDROID_HOME to the SDK or provide ANDROID_NDK.');
  const root = join(sdk, 'ndk');
  const versions = readdirSync(root, { withFileTypes: true }).filter(entry => entry.isDirectory()).map(entry => entry.name);
  if (!versions.length) throw new Error('Install the Android SDK component in ' + root);
  return join(root, versions.sort((a, b) => a.localeCompare(b, 'en', { numeric: true })).at(-1));
};
const bin = join(env.ANDROID_NDK || env.ANDROID_NDK_HOME || latestNdk(), 'toolchains/llvm/prebuilt/linux-x86_64/bin');
const abi = 'aarch64-linux-android';
const clang = join(bin, abi + '30-clang');
env.CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = clang;
env.CC_aarch64_linux_android = clang;
env.AR_aarch64_linux_android = join(bin, 'llvm-ar');
execFileSync('cargo', ['clippy', '--manifest-path', 'phone/Cargo.toml', '--locked', '--target', abi, '--', '-D', 'warnings'], { stdio: 'inherit' });
""",
    ],
    execution_dependencies=[":generate.art", ":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "ANDROID_HOME",
        "ANDROID_SDK_ROOT",
        "ANDROID_NDK",
        "ANDROID_NDK_HOME",
    ],
    log_output=True,
)

adhoc_tool(
    name="test.bake",
    runnable="//:cargo",
    args=["nextest", "run", "--manifest-path", "bake/Cargo.toml", "--locked"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked"],
    execution_dependencies=[":generate.art", ":test.bake", ":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

run_shell_command(
    name="run",
    command='exec cargo run --locked --bin gold-inside-out -- "$@"',
    execution_dependencies=[":generate.art", ":sources", "//:gitignore"],
    workdir=".",
)

run_shell_command(
    name="lock",
    command="""exec node --input-type=module-typescript -e '
import { execFileSync } from "node:child_process";
for (const manifest of ["bake/Cargo.toml", "Cargo.toml", "phone/Cargo.toml"]) {
  execFileSync("cargo", ["update", "--workspace", "--manifest-path", manifest], { stdio: "inherit" });
}'""",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# The timing tests use the renderer's own picture loader and close-up generator.
adhoc_tool(
    name="test.speed",
    runnable="//:cargo",
    args=[
        "nextest",
        "run",
        "--locked",
        "--lib",
        "--run-ignored",
        "ignored-only",
        "--filterset",
        "test(::making) | test(::loading)",
    ],
    execution_dependencies=[":generate.art", ":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# The screen check needs the same desktop session as the game.
run_shell_command(
    name="test.graphics",
    command="exec cargo nextest run --locked --test bars --run-ignored ignored-only",
    execution_dependencies=[":generate.art", ":sources", "//:gitignore"],
    workdir=".",
)

# The balance simulations run separately from the everyday tests.
run_shell_command(
    name="test.balance",
    command="exec cargo nextest run --locked --test balance --run-ignored ignored-only",
    execution_dependencies=[":generate.art", ":sources", "//:gitignore"],
    workdir=".",
)

# Draws the pictures, their table src/render/pictures.rs, the letters and the phone icons. Git holds none of them: the same
# sources give the same art, so this draws only when a source changed or a made file is gone. A whole drawing took 88
# seconds on 2026-12-31 with sixteen threads. assets/drawn-from.json records what the art was drawn from.
files(
    name="art_sources",
    sources=[
        "bake/src/**",
        "bake/Cargo.toml",
        "bake/Cargo.lock",
        "tools/*.py",
        "phone/icon.py",
    ],
)

adhoc_tool(
    name="generate.art",
    runnable="//:node",
    runnable_dependencies=["//:uv"],
    args=[
        "--input-type=module-typescript",
        "-e",
        """
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, globSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
const record = 'assets/drawn-from.json';
const hash = createHash('sha256');
for (const source of globSync(['bake/src/**/*.rs', 'bake/Cargo.toml', 'bake/Cargo.lock', 'tools/*.py', 'phone/icon.py']).sort())
  hash.update(source).update(readFileSync(source)).update(source);
const sources = hash.digest('hex');
const drawn = existsSync(record) ? JSON.parse(readFileSync(record, 'utf8')) : { sources: '', files: [] };
if (drawn.sources === sources && drawn.files.every(file => existsSync(file))) {
  console.log('The art is up to date with its sources.');
}
else {
  console.log('Drawing the art of the game. This takes a minute or two.');
  rmSync(record, { force: true });
  const run = (program, args, cwd = '.') => execFileSync(program, args, { cwd, stdio: 'inherit' });
  const python = (file, cwd = '.') => run('uv', [
    'run', '--no-project', '--with', 'pillow', '--with', 'fonttools', '--with', 'shapely', 'python', file,
  ], cwd);
  for (const dir of ['assets/fonts', 'assets/pictures', 'phone/res/mipmap-xxxhdpi']) mkdirSync(dir, { recursive: true });
  for (const sheet of globSync('assets/pictures/*')) rmSync(sheet);
  run('cargo', ['run', '--locked', '--release', '--manifest-path', 'bake/Cargo.toml', '--bin', 'bake']);
  python('tools/pack.py');
  for (const unpacked of globSync('assets/pictures/*.png')) rmSync(unpacked);
  python('tools/make_font.py');
  python('icon.py', 'phone');
  const files = globSync(['assets/pictures/*.webp', 'assets/fonts/*', 'src/render/pictures.rs', 'phone/res/mipmap-xxxhdpi/*']).sort();
  writeFileSync(record, JSON.stringify({ sources, files }, null, 2) + '\\n');
}
""",
    ],
    execution_dependencies=[":art_sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# Build a local test APK. Keep both the key and the signed output outside the source inputs.
adhoc_tool(
    name="build.android",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        """
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { join, resolve } from 'node:path';
const env = process.env;
const latest = dir => {
  const sdk = env.ANDROID_HOME || env.ANDROID_SDK_ROOT;
  if (!sdk) throw new Error('Set ANDROID_HOME to the SDK or provide ANDROID_NDK, ANDROID_TOOLS and ANDROID_PLATFORM.');
  const root = join(sdk, dir);
  const versions = readdirSync(root, { withFileTypes: true }).filter(entry => entry.isDirectory()).map(entry => entry.name);
  if (!versions.length) throw new Error('Install the Android SDK component in ' + root);
  return join(root, versions.sort((a, b) => a.localeCompare(b, 'en', { numeric: true })).at(-1));
};
const tools = env.ANDROID_TOOLS || latest('build-tools');
const jar = join(env.ANDROID_PLATFORM || latest('platforms'), 'android.jar');
const bin = join(env.ANDROID_NDK || env.ANDROID_NDK_HOME || latest('ndk'), 'toolchains/llvm/prebuilt/linux-x86_64/bin');
const target = resolve('target');
const abi = 'aarch64-linux-android';
const clang = join(bin, abi + '30-clang');
const run = (command, args, cwd = '.') => execFileSync(command, args, { cwd, stdio: 'inherit' });
env.CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = clang;
env.CC_aarch64_linux_android = clang;
env.AR_aarch64_linux_android = join(bin, 'llvm-ar');
run('cargo', ['build', '--manifest-path', 'phone/Cargo.toml', '--locked', '--release', '--target', abi, '--target-dir', target]);
const work = mkdtempSync(join(target, 'apk-'));
const apk = join(target, 'gold-inside-out.apk');
const key = join(target, 'android-debug.keystore');
const library = 'libgold_inside_out_phone.so';
const native = 'lib/arm64-v8a/' + library;
const classes = join(work, 'classes');
try {
  mkdirSync(join(work, 'lib/arm64-v8a'), { recursive: true });
  mkdirSync(classes);
  run(join(bin, 'llvm-strip'), ['-o', join(work, native), join(target, abi, 'release', library)]);
  run('javac', ['-Xlint:-options', '--release', '11', '-cp', jar, '-d', classes, 'phone/java/game/goldinsideout/Main.java']);
  const folder = join(classes, 'game/goldinsideout');
  const files = readdirSync(folder).filter(file => file.endsWith('.class')).map(file => join(folder, file));
  run(join(tools, 'd8'), ['--release', '--min-api', '30', '--lib', jar, '--output', work, ...files]);
  const resources = join(work, 'res.zip');
  run(join(tools, 'aapt2'), ['compile', '--dir', 'phone/res', '-o', resources]);
  run(join(tools, 'aapt2'), ['link', '-I', jar, '--manifest', 'phone/AndroidManifest.xml', '-o', join(work, 'raw.apk'), resources]);
  run('zip', ['-q', 'raw.apk', 'classes.dex'], work);
  run('zip', ['-q', '-0', 'raw.apk', native], work);
  run(join(tools, 'zipalign'), ['-P', '16', '-f', '4', 'raw.apk', 'aligned.apk'], work);
  if (!existsSync(key)) run('keytool', ['-genkeypair', '-keystore', key, '-storepass', 'android', '-keypass', 'android',
    '-alias', 'debug', '-keyalg', 'RSA', '-validity', '10000', '-dname', 'CN=Gold Inside Out local debug']);
  run(join(tools, 'apksigner'), ['sign', '--ks', key, '--ks-pass', 'pass:android', '--out', apk, 'aligned.apk'], work);
  run(join(tools, 'apksigner'), ['verify', '--verbose', apk]);
} finally {
  rmSync(work, { recursive: true, force: true });
}
""",
    ],
    execution_dependencies=[":generate.art", ":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "ANDROID_HOME",
        "ANDROID_SDK_ROOT",
        "ANDROID_NDK",
        "ANDROID_NDK_HOME",
        "ANDROID_PLATFORM",
        "ANDROID_TOOLS",
        "JAVA_HOME",
    ],
    log_output=True,
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads()
check_clippy(needs=[":generate.art"])
check("check.clippy.bake", "nice cargo clippy --manifest-path bake/Cargo.toml --locked --all-targets -- --deny warnings")
check_nextest(needs=[":generate.art"])
check("check.lint.bake", "cargo check --manifest-path bake/Cargo.toml --locked --all-targets")
check("check.lint.clippy.bake", "cargo clippy --manifest-path bake/Cargo.toml --locked --all-targets -- -D warnings")
check_script("check.lint.clippy.phone", """
import { execFileSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
const env = process.env;
const latestNdk = () => {
  const sdk = env.ANDROID_HOME || env.ANDROID_SDK_ROOT;
  if (!sdk) throw new Error('Set ANDROID_HOME to the SDK or provide ANDROID_NDK.');
  const root = join(sdk, 'ndk');
  const versions = readdirSync(root, { withFileTypes: true }).filter(entry => entry.isDirectory()).map(entry => entry.name);
  if (!versions.length) throw new Error('Install the Android SDK component in ' + root);
  return join(root, versions.sort((a, b) => a.localeCompare(b, 'en', { numeric: true })).at(-1));
};
const bin = join(env.ANDROID_NDK || env.ANDROID_NDK_HOME || latestNdk(), 'toolchains/llvm/prebuilt/linux-x86_64/bin');
const abi = 'aarch64-linux-android';
const clang = join(bin, abi + '30-clang');
env.CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = clang;
env.CC_aarch64_linux_android = clang;
env.AR_aarch64_linux_android = join(bin, 'llvm-ar');
execFileSync('cargo', ['clippy', '--manifest-path', 'phone/Cargo.toml', '--locked', '--target', abi, '--', '-D', 'warnings'], { stdio: 'inherit' });
""", needs=[":generate.art"], sees=["ANDROID_HOME", "ANDROID_SDK_ROOT", "ANDROID_NDK", "ANDROID_NDK_HOME"])
check("check.test.bake", "cargo nextest run --manifest-path bake/Cargo.toml --locked")
check("check.test.balance", "cargo nextest run --locked --test balance --run-ignored ignored-only", needs=[":generate.art"], at_night=True)
check_repository_lint(needs=[":generate.art", "//package/linter/monochromatic-lint-closure:driver"])
