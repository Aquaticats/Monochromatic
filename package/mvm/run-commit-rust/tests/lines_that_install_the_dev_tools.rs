//! What:
//!     Runs the package lists,
//!     systems,
//!     paths,
//!     shell history locations
//!     and pacman lines of today's TypeScript program under Node
//!     and of this crate,
//!     and compares every list,
//!     word and path.
//! Why:
//!     The crate replaces those files,
//!     so each list,
//!     word and path must hold the same value in both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-packages.unit.test.ts and its neighbours
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the crate's lists,
/// systems,
/// paths and lines under test.
use monochromatic_mvm_run_commit::lines_that_install_the_dev_tools::{
    DEV_TOOLS_AGE_DIR,
    DEV_TOOLS_ARCHITECTURES,
    DEV_TOOLS_BIN_DIR,
    DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES,
    DEV_TOOLS_CACHYOS_PACKAGES,
    DEV_TOOLS_CACHYOS_QML_PACKAGES,
    DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
    DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES,
    DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR,
    DEV_TOOLS_CARGO_NDK_DIR,
    DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
    DEV_TOOLS_CARGO_SHADOW_BINARY,
    DEV_TOOLS_CARGO_SHADOW_DIR,
    DEV_TOOLS_DESKTOP_PACKAGES,
    DEV_TOOLS_DIGEST_PLACEHOLDER,
    DEV_TOOLS_DOWNLOAD_PATH,
    DEV_TOOLS_DYLINT_LINK_DIR,
    DEV_TOOLS_FILE_ENFORCER_DIR,
    DEV_TOOLS_GIT_LFS_PREFIX,
    DEV_TOOLS_GIT_PREFIX,
    DEV_TOOLS_GUEST_SCRIPT_PATH,
    DEV_TOOLS_LINTER_DIR,
    DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
    DEV_TOOLS_MANIFEST_PATH,
    DEV_TOOLS_NEXTEST_DIR,
    DEV_TOOLS_NODE_DIR,
    DEV_TOOLS_PACKAGES,
    DEV_TOOLS_PANTS_DIR,
    DEV_TOOLS_PNPM_DIR,
    DEV_TOOLS_PODMAN_DIR,
    DEV_TOOLS_PWSH_DIR,
    DEV_TOOLS_QML_PACKAGES,
    DEV_TOOLS_RIPGREP_DIR,
    DEV_TOOLS_ROOT,
    DEV_TOOLS_RUSTUP_CARGO_HOME,
    DEV_TOOLS_RUSTUP_HOME,
    DEV_TOOLS_RUSTUP_INIT_PATH,
    DEV_TOOLS_SLINT_VIEWER_DIR,
    DEV_TOOLS_SOPS_DIR,
    DEV_TOOLS_SYSTEMS,
    DEV_TOOLS_VIRTUALIZATION_PACKAGES,
    DEV_TOOLS_WINDOWS_TARGET_PACKAGES,
    DevToolsArchitecture,
    DevToolsSystem,
    PACMAN_HOOKS_IN_A_CONTAINER_COMMAND,
    PacmanKeyringMaker,
    SHELL_HISTORY_LOCATIONS,
    dev_tools_package_clean_lines_of,
    dev_tools_package_install_lines_of,
    dev_tools_packages_of,
    dev_tools_podman_archive_of,
    pacman_keyring_removal_lines_of,
    virtualization_install_lines_of,
};
/// Import the pipe writer used to send the JSON input to Node.
use std::io::Write as _;
/// Import the process builder and the pipe kinds.
use std::process::{
    Command,
    Stdio,
};

/// How many times a very long input repeats one character.
const LONG_REPETITIONS: usize = 5_000;

/// Quote a text as a JSON string literal.
fn json_text(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => {
                out.push_str(format!("\\u{:04x}", other as u32).as_str());
            }
            other => out.push(other),
        }
    }
    out.push('"');
    return out;
}

/// Read one JSON string literal back into its text.
fn json_text_back(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    let _open = chars.next();
    while let Some(character) = chars.next() {
        match character {
            '"' => break,
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('b') => out.push('\u{0008}'),
                Some('f') => out.push('\u{000c}'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let mut code = u32::from_str_radix(hex.as_str(), 16).unwrap_or(0);
                    if (0xd800..0xdc00).contains(&code) {
                        let mut peek = chars.clone();
                        let _slash = peek.next();
                        let _letter = peek.next();
                        let low_hex: String = peek.by_ref().take(4).collect();
                        let low = u32::from_str_radix(low_hex.as_str(), 16).unwrap_or(0);
                        if (0xdc00..0xe000).contains(&low) {
                            code = 0x10000 + ((code - 0xd800) << 10) + (low - 0xdc00);
                            chars = peek;
                        }
                    }
                    out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                }
                Some(other) => out.push(other),
                None => out.push('\\'),
            },
            other => out.push(other),
        }
    }
    return out;
}
/// The system words handed to both programs:
/// the two real systems and hostile words the TypeScript program
/// reads as Ubuntu.
fn system_words() -> Vec<String> {
    return vec![
        String::from("ubuntu"),
        String::from("cachyos"),
        String::new(),
        String::from("-"),
        String::from("é🚀"),
        String::from("a \"quoted\" \\ word"),
        String::from("one\ntwo"),
        "x".repeat(LONG_REPETITIONS),
    ];
}

/// The architecture words handed to both programs:
/// the two real architectures and hostile words the TypeScript program
/// reads as the default x64 archive.
fn architecture_words() -> Vec<String> {
    return vec![
        String::from("x64"),
        String::from("arm64"),
        String::new(),
        String::from("-"),
        String::from("é🚀\n\"x\""),
    ];
}

/// The keyring maker words handed to both programs:
/// the two real makers and hostile words the TypeScript program
/// reads as the boot service branch.
fn maker_words() -> Vec<String> {
    return vec![
        String::from("image-build"),
        String::from("boot-service"),
        String::new(),
        String::from("-"),
        String::from("é🚀"),
    ];
}

/// The system one word means,
/// as the TypeScript comparisons read it.
fn system_of(word: &str) -> DevToolsSystem {
    return match word {
        "cachyos" => DevToolsSystem::Cachyos,
        _other => DevToolsSystem::Ubuntu,
    };
}

/// The architecture one word means,
/// as the TypeScript comparison reads it.
fn architecture_of(word: &str) -> DevToolsArchitecture {
    return match word {
        "arm64" => DevToolsArchitecture::Arm64,
        _other => DevToolsArchitecture::X64,
    };
}

/// The keyring maker one word means,
/// as the TypeScript comparison reads it.
fn maker_of(word: &str) -> PacmanKeyringMaker {
    return match word {
        "image-build" => PacmanKeyringMaker::ImageBuild,
        _other => PacmanKeyringMaker::BootService,
    };
}
/// Add one key and value to the lines under comparison.
fn put(
    lines: &mut Vec<(String, String)>,
    key: String,
    value: &str,
) {
    lines.push((key, String::from(value)));
}

/// Add one list under comparison:
/// its count first,
/// then each entry under its index.
fn put_list(
    lines: &mut Vec<(String, String)>,
    prefix: &str,
    values: &[String],
) {
    put(
        lines,
        format!("{prefix}.count"),
        values.len().to_string().as_str(),
    );
    for (index, value) in values.iter().enumerate() {
        put(lines, format!("{prefix}.{index}"), value.as_str());
    }
}

/// The crate's values as key and value lines,
/// in the order the Node script answers them.
fn rust_lines(
    systems: &[String],
    architectures: &[String],
    makers: &[String],
) -> Vec<(String, String)> {
    let mut lines: Vec<(String, String)> = Vec::new();
    let architecture_name_words: Vec<String> = DEV_TOOLS_ARCHITECTURES
        .iter()
        .map(|architecture| return String::from(architecture.word()))
        .collect();
    put_list(&mut lines, "arch", architecture_name_words.as_slice());
    let system_name_words: Vec<String> = DEV_TOOLS_SYSTEMS
        .iter()
        .map(|system| return String::from(system.word()))
        .collect();
    put_list(&mut lines, "sys", system_name_words.as_slice());
    let package_lists: Vec<(&str, &[&str])> = vec![
        ("list.packages", DEV_TOOLS_PACKAGES),
        ("list.cachyosPackages", DEV_TOOLS_CACHYOS_PACKAGES),
        (
            "list.virtualizationPackages",
            DEV_TOOLS_VIRTUALIZATION_PACKAGES,
        ),
        (
            "list.cachyosVirtualizationPackages",
            DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
        ),
        (
            "list.windowsTargetPackages",
            DEV_TOOLS_WINDOWS_TARGET_PACKAGES,
        ),
        (
            "list.cachyosWindowsTargetPackages",
            DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES,
        ),
        ("list.qmlPackages", DEV_TOOLS_QML_PACKAGES),
        ("list.cachyosQmlPackages", DEV_TOOLS_CACHYOS_QML_PACKAGES),
        ("list.desktopPackages", DEV_TOOLS_DESKTOP_PACKAGES),
        (
            "list.cachyosDesktopPackages",
            DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES,
        ),
    ];
    for (prefix, packages) in package_lists {
        let values: Vec<String> = packages
            .iter()
            .map(|package| return String::from(*package))
            .collect();
        put_list(&mut lines, prefix, values.as_slice());
    }
    for (index, word) in systems.iter().enumerate() {
        let system = system_of(word.as_str());
        let packages: Vec<String> = dev_tools_packages_of(system)
            .iter()
            .map(|package| return String::from(*package))
            .collect();
        put_list(
            &mut lines,
            format!("in.{index}.packages").as_str(),
            packages.as_slice(),
        );
        put_list(
            &mut lines,
            format!("in.{index}.install").as_str(),
            dev_tools_package_install_lines_of(system).as_slice(),
        );
        put_list(
            &mut lines,
            format!("in.{index}.virt").as_str(),
            virtualization_install_lines_of(system).as_slice(),
        );
        put_list(
            &mut lines,
            format!("in.{index}.clean").as_str(),
            dev_tools_package_clean_lines_of(system).as_slice(),
        );
    }
    for (index, word) in architectures.iter().enumerate() {
        let architecture = architecture_of(word.as_str());
        put(
            &mut lines,
            format!("archIn.{index}"),
            dev_tools_podman_archive_of(architecture),
        );
    }
    let paths: Vec<(&str, &str)> = vec![
        ("DEV_TOOLS_DIGEST_PLACEHOLDER", DEV_TOOLS_DIGEST_PLACEHOLDER),
        ("DEV_TOOLS_ROOT", DEV_TOOLS_ROOT),
        ("DEV_TOOLS_MANIFEST_PATH", DEV_TOOLS_MANIFEST_PATH),
        ("DEV_TOOLS_GUEST_SCRIPT_PATH", DEV_TOOLS_GUEST_SCRIPT_PATH),
        (
            "DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH",
            DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
        ),
        ("DEV_TOOLS_DOWNLOAD_PATH", DEV_TOOLS_DOWNLOAD_PATH),
        ("DEV_TOOLS_RUSTUP_INIT_PATH", DEV_TOOLS_RUSTUP_INIT_PATH),
        ("DEV_TOOLS_NODE_DIR", DEV_TOOLS_NODE_DIR),
        ("DEV_TOOLS_PNPM_DIR", DEV_TOOLS_PNPM_DIR),
        ("DEV_TOOLS_PANTS_DIR", DEV_TOOLS_PANTS_DIR),
        ("DEV_TOOLS_LINTER_DIR", DEV_TOOLS_LINTER_DIR),
        ("DEV_TOOLS_PODMAN_DIR", DEV_TOOLS_PODMAN_DIR),
        (
            "DEV_TOOLS_PODMAN_ARCHIVE",
            dev_tools_podman_archive_of(DevToolsArchitecture::X64),
        ),
        ("DEV_TOOLS_GIT_PREFIX", DEV_TOOLS_GIT_PREFIX),
        ("DEV_TOOLS_GIT_LFS_PREFIX", DEV_TOOLS_GIT_LFS_PREFIX),
        ("DEV_TOOLS_PWSH_DIR", DEV_TOOLS_PWSH_DIR),
        ("DEV_TOOLS_AGE_DIR", DEV_TOOLS_AGE_DIR),
        ("DEV_TOOLS_FILE_ENFORCER_DIR", DEV_TOOLS_FILE_ENFORCER_DIR),
        ("DEV_TOOLS_SLINT_VIEWER_DIR", DEV_TOOLS_SLINT_VIEWER_DIR),
        ("DEV_TOOLS_DYLINT_LINK_DIR", DEV_TOOLS_DYLINT_LINK_DIR),
        ("DEV_TOOLS_CARGO_NDK_DIR", DEV_TOOLS_CARGO_NDK_DIR),
        ("DEV_TOOLS_RIPGREP_DIR", DEV_TOOLS_RIPGREP_DIR),
        ("DEV_TOOLS_SOPS_DIR", DEV_TOOLS_SOPS_DIR),
        (
            "DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR",
            DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR,
        ),
        ("DEV_TOOLS_RUSTUP_HOME", DEV_TOOLS_RUSTUP_HOME),
        ("DEV_TOOLS_RUSTUP_CARGO_HOME", DEV_TOOLS_RUSTUP_CARGO_HOME),
        ("DEV_TOOLS_NEXTEST_DIR", DEV_TOOLS_NEXTEST_DIR),
        ("DEV_TOOLS_CARGO_SHADOW_DIR", DEV_TOOLS_CARGO_SHADOW_DIR),
        (
            "DEV_TOOLS_CARGO_SHADOW_BINARY",
            DEV_TOOLS_CARGO_SHADOW_BINARY,
        ),
        (
            "DEV_TOOLS_CARGO_SHADOW_BIN_DIR",
            DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
        ),
        ("DEV_TOOLS_BIN_DIR", DEV_TOOLS_BIN_DIR),
    ];
    for (name, value) in paths {
        put(&mut lines, format!("path.{name}"), value);
    }
    put(
        &mut lines,
        String::from("shell.count"),
        SHELL_HISTORY_LOCATIONS.len().to_string().as_str(),
    );
    for (index, location) in SHELL_HISTORY_LOCATIONS.iter().enumerate() {
        put(
            &mut lines,
            format!("shell.{index}.path"),
            location.account_relative_path,
        );
        let shells: Vec<String> = location
            .shells
            .iter()
            .map(|shell| return String::from(shell.word()))
            .collect();
        put_list(
            &mut lines,
            format!("shell.{index}.shells").as_str(),
            shells.as_slice(),
        );
    }
    put(
        &mut lines,
        String::from("hooks.command"),
        PACMAN_HOOKS_IN_A_CONTAINER_COMMAND,
    );
    for (index, word) in makers.iter().enumerate() {
        let maker = maker_of(word.as_str());
        put_list(
            &mut lines,
            format!("maker.{index}").as_str(),
            pacman_keyring_removal_lines_of(maker).as_slice(),
        );
    }
    return lines;
}
/// Run the TypeScript values under Node in one start
/// and answer them as key and value lines.
fn typescript_lines(
    systems: &[String],
    architectures: &[String],
    makers: &[String],
) -> Vec<(String, String)> {
    let manifest_folder = env!("CARGO_MANIFEST_DIR");
    let crate_folder = std::path::Path::new(manifest_folder);
    let repository_root = crate_folder
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root must resolve");
    let script = concat!(
        "const { readFileSync } = await import('node:fs');\n",
        "const { pathToFileURL } = await import('node:url');\n",
        "const root = process.env.DEV_TOOLS_TS_ROOT;\n",
        "const load = async function load(name) { return await import(pathToFileURL(`${root}/package/mvm/${name}`).href); };\n",
        "const packages = await load('dev-tools-recipe/src/dev-tools-recipe-packages.ts');\n",
        "const systems = await load('dev-tools-recipe/src/dev-tools-recipe-systems.ts');\n",
        "const paths = { ...await load('dev-tools-recipe/src/dev-tools-recipe-paths.ts'), ...await load('machine-traces/src/machine-traces-removal.ts') };\n",
        "const shellHistory = await load('machine-traces/src/shell-history-locations.ts');\n",
        "const hooks = await load('dev-tools-recipe/src/pacman-hooks-in-a-container.ts');\n",
        "const keyring = await load('machine-traces/src/pacman-keyring.ts');\n",
        "const input = JSON.parse(readFileSync(0, 'utf8'));\n",
        "const out = [];\n",
        "function put(key, value) { out.push(`${key} ${JSON.stringify(value)}`); }\n",
        "function putList(prefix, values) { put(`${prefix}.count`, String(values.length)); values.forEach(function entry(value, index) { put(`${prefix}.${index}`, value); }); }\n",
        "putList('arch', systems.DEV_TOOLS_ARCHITECTURES);\n",
        "putList('sys', systems.DEV_TOOLS_SYSTEMS);\n",
        "putList('list.packages', packages.DEV_TOOLS_PACKAGES);\n",
        "putList('list.cachyosPackages', packages.DEV_TOOLS_CACHYOS_PACKAGES);\n",
        "putList('list.virtualizationPackages', packages.DEV_TOOLS_VIRTUALIZATION_PACKAGES);\n",
        "putList('list.cachyosVirtualizationPackages', packages.DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES);\n",
        "putList('list.windowsTargetPackages', packages.DEV_TOOLS_WINDOWS_TARGET_PACKAGES);\n",
        "putList('list.cachyosWindowsTargetPackages', packages.DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES);\n",
        "putList('list.qmlPackages', packages.DEV_TOOLS_QML_PACKAGES);\n",
        "putList('list.cachyosQmlPackages', packages.DEV_TOOLS_CACHYOS_QML_PACKAGES);\n",
        "putList('list.desktopPackages', packages.DEV_TOOLS_DESKTOP_PACKAGES);\n",
        "putList('list.cachyosDesktopPackages', packages.DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES);\n",
        "input.systems.forEach(function perSystem(word, index) {",
        "putList(`in.${index}.packages`, systems.devToolsPackagesOf(word));",
        "putList(`in.${index}.install`, systems.devToolsPackageInstallLinesOf({ system: word }));",
        "putList(`in.${index}.virt`, systems.virtualizationInstallLinesOf(word));",
        "putList(`in.${index}.clean`, systems.devToolsPackageCleanLinesOf(word));",
        "});\n",
        "input.architectures.forEach(function perArch(word, index) { put(`archIn.${index}`, paths.devToolsPodmanArchiveOf(word)); });\n",
        "const pathNames = ['DEV_TOOLS_DIGEST_PLACEHOLDER', 'DEV_TOOLS_ROOT', 'DEV_TOOLS_MANIFEST_PATH', 'DEV_TOOLS_GUEST_SCRIPT_PATH', 'DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH', 'DEV_TOOLS_DOWNLOAD_PATH', 'DEV_TOOLS_RUSTUP_INIT_PATH', 'DEV_TOOLS_NODE_DIR', 'DEV_TOOLS_PNPM_DIR', 'DEV_TOOLS_PANTS_DIR', 'DEV_TOOLS_LINTER_DIR', 'DEV_TOOLS_PODMAN_DIR', 'DEV_TOOLS_PODMAN_ARCHIVE', 'DEV_TOOLS_GIT_PREFIX', 'DEV_TOOLS_GIT_LFS_PREFIX', 'DEV_TOOLS_PWSH_DIR', 'DEV_TOOLS_AGE_DIR', 'DEV_TOOLS_FILE_ENFORCER_DIR', 'DEV_TOOLS_SLINT_VIEWER_DIR', 'DEV_TOOLS_DYLINT_LINK_DIR', 'DEV_TOOLS_CARGO_NDK_DIR', 'DEV_TOOLS_RIPGREP_DIR', 'DEV_TOOLS_SOPS_DIR', 'DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR', 'DEV_TOOLS_RUSTUP_HOME', 'DEV_TOOLS_RUSTUP_CARGO_HOME', 'DEV_TOOLS_NEXTEST_DIR', 'DEV_TOOLS_CARGO_SHADOW_DIR', 'DEV_TOOLS_CARGO_SHADOW_BINARY', 'DEV_TOOLS_CARGO_SHADOW_BIN_DIR', 'DEV_TOOLS_BIN_DIR'];\n",
        "for (const name of pathNames) { put(`path.${name}`, paths[name]); }\n",
        "put('shell.count', String(shellHistory.SHELL_HISTORY_LOCATIONS.length));\n",
        "shellHistory.SHELL_HISTORY_LOCATIONS.forEach(function perLocation(location, index) { put(`shell.${index}.path`, location.accountRelativePath); putList(`shell.${index}.shells`, location.shells); });\n",
        "put('hooks.command', hooks.PACMAN_HOOKS_IN_A_CONTAINER_COMMAND);\n",
        "input.makers.forEach(function perMaker(word, index) { putList(`maker.${index}`, keyring.pacmanKeyringRemovalLinesOf(word)); });\n",
        "process.stdout.write(out.join('\\n'));\n",
    );
    let systems_json = systems
        .iter()
        .map(|word| return json_text(word.as_str()))
        .collect::<Vec<String>>()
        .join(",");
    let architectures_json = architectures
        .iter()
        .map(|word| return json_text(word.as_str()))
        .collect::<Vec<String>>()
        .join(",");
    let makers_json = makers
        .iter()
        .map(|word| return json_text(word.as_str()))
        .collect::<Vec<String>>()
        .join(",");
    let input = format!(
        "{{\"systems\":[{systems_json}],\"architectures\":[{architectures_json}],\"makers\":[{makers_json}]}}"
    );
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(script)
        .env("DEV_TOOLS_TS_ROOT", repository_root.as_os_str())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node must start");
    child
        .stdin
        .take()
        .expect("Node's standard input must be piped")
        .write_all(input.as_bytes())
        .expect("the JSON input must be written");
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let stdout = String::from_utf8(output.stdout).expect("Node writes UTF-8");
    let mut lines: Vec<(String, String)> = Vec::new();
    for line in stdout.lines() {
        if line.is_empty() {
            continue;
        }
        let (key, rest) = line
            .split_once(' ')
            .expect("Node prints a key, a space and a JSON value");
        lines.push((String::from(key), json_text_back(rest)));
    }
    return lines;
}

/// What:
///     The Ubuntu package list names `zstd`,
///     which the images carry for the CachyOS image write script's decompression.
/// Why:
///     A rented machine's test of that script failed where the Ubuntu image held no `zstd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(DEV_TOOLS_PACKAGES).toContain('zstd');
/// ```
#[test]
fn ubuntu_package_list_carries_zstd() {
    assert!(DEV_TOOLS_PACKAGES.contains(&"zstd"));
}

/// What:
///     Every package list,
///     system and architecture word,
///     path,
///     shell history location,
///     pacman hook command and keyring line of the six TypeScript files
///     has the same value in this crate,
///     for the real words and for hostile words alike.
/// Why:
///     Stored images are found by a digest over these values,
///     so one changed word must fail here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('gives the same lists, words and paths as the TypeScript program', () => { ... });
/// ```
#[test]
fn every_list_word_and_path_matches_the_typescript_program() {
    let systems = system_words();
    let architectures = architecture_words();
    let makers = maker_words();
    let from_rust = rust_lines(
        systems.as_slice(),
        architectures.as_slice(),
        makers.as_slice(),
    );
    let from_typescript = typescript_lines(
        systems.as_slice(),
        architectures.as_slice(),
        makers.as_slice(),
    );
    assert_eq!(from_rust, from_typescript);
}
