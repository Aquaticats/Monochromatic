//! Checks the update entry-point list against the sources that say what exists and what fetches:
//! the committed Pants `BUILD` targets,
//! the `chromapm` verb grammar
//! and the TypeScript launcher.
//! A target the sources no longer have fails here,
//! and so does a fetching target or verb the list lacks.

/// The list under test.
use crate::update_entry_points::{
    CHROMAPM_VERBS,
    PANTS_TARGETS,
    TOOLCHAIN_SCRIPT_TAILS,
};
/// Repository paths.
use std::path::{
    Path,
    PathBuf,
};

/// `chromapm` verbs that open a network connection,
/// as `package/chromapm/cli/README.md` documents them:
/// `install` downloads what the lock names,
/// `update` and `outdated` look versions up,
/// and `fetch worker` downloads missing tools.
const FETCHING_VERBS: &[&str] = &["install", "add", "update", "outdated", "fetch"];

/// `chromapm` verbs that read the lock,
/// the file system and archives already on disk,
/// and open no connection.
const OFFLINE_VERBS: &[&str] = &[
    "list",
    "bin",
    "setup",
    "prune",
    "store",
    "cache",
    "allow",
    "forbid",
    "init",
    "doctor",
    "use",
    "forget",
    "leaves-out",
    "catalog-specifiers",
    "cache-folders",
];

/// Root targets that must be found as fetching,
/// proving the detection can see a target that runs `chromapm` and a target that delegates to one.
const DETECTION_POSITIVE_CONTROL: &[&str] = &[
    "//:chromapm.install",
    "//:chromapm.update.global",
    "//:bootstrap",
    "//:prepare.android",
];

/// Root targets that read the lock and the file system only,
/// so the detection must not find them fetching and the list must not name them.
const OFFLINE_TARGETS: &[&str] = &[
    "//:chromapm.list",
    "//:chromapm.list.global",
    "//:chromapm.lock.check",
];

/// One `adhoc_tool` or `run_shell_command` target of a `BUILD` file.
struct Target {
    /// The target address:
    /// `//:name` in the root file,
    /// `//package/path:name` in a package file.
    address: String,
    /// The target's body line,
    /// holding the inline script text or the decoded forwarded arguments.
    body: String,
    /// The target addresses its `execution_dependencies` name,
    /// with local `:name` references resolved against its own file.
    dependencies: Vec<String>,
}

/// A grammar as the verb reader returns it:
/// each verb name with its aliases.
type Grammar = Vec<(String, Vec<String>)>;

/// The repository root,
/// three levels above this package's `package/wg/cli-quicker-exempt` directory.
fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
}

/// Reads one repository file.
fn read_repository_file(relative: &str) -> String {
    return std::fs::read_to_string(repository_root().join(relative)).expect(relative);
}

/// The quoted strings of a line,
/// in order.
fn quoted_strings(line: &str) -> Vec<String> {
    return line
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect();
}

/// Decodes standard padded base64 text,
/// answering no bytes when the text holds another character.
fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for byte in text.bytes() {
        let value: u32 = match byte {
            b'A'..=b'Z' => u32::from(byte - b'A'),
            b'a'..=b'z' => u32::from(byte - b'a') + 26,
            b'0'..=b'9' => u32::from(byte - b'0') + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(((buffer >> bits) & 0xFF) as u8);
        }
    }
    return Some(bytes);
}

/// Decodes the base64 argument payloads a converted command passes after its helper script.
fn decoded_forwarded_arguments(line: &str) -> String {
    let Some((_, after_script)) = line.split_once("run-task-with-forwarded-arguments.ts ") else {
        return String::new();
    };
    let mut decoded: String = String::new();
    for token in after_script.split_whitespace() {
        let trimmed: &str =
            token.trim_matches(|character: char| matches!(character, '"' | ',' | '\\'));
        if let Some(bytes) = decode_base64(trimmed)
            && let Ok(text) = String::from_utf8(bytes)
        {
            decoded.push_str(&text);
            decoded.push('\n');
        }
    }
    return decoded;
}

/// Resolves one `execution_dependencies` entry against the file it stands in.
/// `prefix` is `//` for the root file and `//package/path` for a package file.
fn resolved_dependency(
    prefix: &str,
    dependency: &str,
) -> String {
    if dependency.starts_with("//") {
        return dependency.to_string();
    }
    if let Some(local) = dependency.strip_prefix(':') {
        return format!("{prefix}:{local}");
    }
    return format!("{prefix}:{dependency}");
}

/// Reads every `adhoc_tool` and `run_shell_command` target of one `BUILD` file.
/// `prefix` is `//` for the root file and `//package/path` for a package file.
fn parse_build_targets(
    text: &str,
    prefix: &str,
) -> Vec<Target> {
    let mut targets: Vec<Target> = Vec::new();
    let mut inside_target = false;
    let mut name: Option<String> = None;
    let mut body = String::new();
    let mut dependencies: Vec<String> = Vec::new();
    // The formatter puts each item of a long list on its own line; this puts the list back on one.
    let joined: String = text
        .replace(",\n    ]", "]")
        .replace("\n    ]", "]")
        .replace("\n        \"", " \"")
        .replace("\n        '", " '");
    for line in joined.lines() {
        let trimmed = line.trim();
        if !inside_target {
            if trimmed == "adhoc_tool(" || trimmed == "run_shell_command(" {
                inside_target = true;
                name = None;
                body.clear();
                dependencies.clear();
            }
            continue;
        }
        if trimmed == ")" {
            if let Some(target_name) = name.take() {
                targets.push(Target {
                    address: format!("{prefix}:{target_name}"),
                    body: body.clone(),
                    dependencies: dependencies.clone(),
                });
            }
            inside_target = false;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("name=\"")
            && let Some(end) = rest.find('"')
        {
            name = Some(rest[..end].to_string());
        } else if trimmed.starts_with("args=[") {
            body = trimmed.to_string();
        } else if trimmed.starts_with("command=\"") {
            body = format!("{trimmed}\n{}", decoded_forwarded_arguments(trimmed));
        } else if trimmed.starts_with("execution_dependencies=[") {
            for dependency in quoted_strings(trimmed) {
                dependencies.push(resolved_dependency(prefix, &dependency));
            }
        }
    }
    return targets;
}

/// The `BUILD` files below `package/` that Git tracks.
/// Git is asked rather than the folders walked:
/// a walk below `package/` lists every source folder of the repository.
/// A file counts once it is added.
fn package_build_files(root: &Path) -> Vec<PathBuf> {
    let listing = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--",
            ":(glob)package/**/BUILD",
        ])
        .output()
        .expect("git starts");
    assert!(
        listing.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&listing.stderr)
    );
    return String::from_utf8(listing.stdout)
        .expect("the paths of this repository are UTF-8")
        .split_terminator('\0')
        .map(|relative| return root.join(relative))
        // A file deleted from the working folder and not yet from the index is gone.
        .filter(|path| return path.is_file())
        .collect();
}

/// Every target of the root `BUILD` and of every package `BUILD`.
fn all_targets() -> Vec<Target> {
    let root = repository_root();
    let mut targets = parse_build_targets(&read_repository_file("BUILD"), "//");
    for file in package_build_files(&root) {
        let directory = file
            .parent()
            .expect("a file has a parent")
            .strip_prefix(&root)
            .expect("below the root");
        let prefix = format!("//{}", directory.to_string_lossy());
        let text = std::fs::read_to_string(&file).expect("a listed file reads");
        targets.extend(parse_build_targets(&text, &prefix));
    }
    return targets;
}

/// The words of each `chromapm` call in a target body:
/// `runChromapm(['install', '--global'])` and a shell line `chromapm install --global`.
fn chromapm_calls(body: &str) -> Vec<Vec<String>> {
    let mut calls: Vec<Vec<String>> = Vec::new();
    for part in body.split("runChromapm([").skip(1) {
        let inside = part.split("])").next().unwrap_or("");
        calls.push(
            inside
                .split(',')
                .map(|word| return word.trim().trim_matches(['\'', '"']).to_string())
                .collect(),
        );
    }
    for part in body.split("chromapm ").skip(1) {
        let line = part.lines().next().unwrap_or("");
        calls.push(
            line.split_whitespace()
                .map(|word| return word.trim_matches(['\'', '"', ',', ']', ')']).to_string())
                .collect(),
        );
    }
    return calls;
}

/// The canonical name of a verb spelling:
/// the verb itself,
/// or the verb that declares the spelling as an alias.
fn canonical_verb<'a>(
    grammar: &'a Grammar,
    spelling: &'a str,
) -> &'a str {
    for (name, aliases) in grammar {
        if name == spelling || aliases.iter().any(|alias| return alias == spelling) {
            return name;
        }
    }
    return spelling;
}

/// Reports whether a `chromapm` call fetches:
/// its verb,
/// under any alias the grammar declares,
/// is a fetching verb,
/// and it is not `install --lockfile-only` combined with `--frozen-lockfile` or `--offline`,
/// the two forms the README documents as opening no connection.
fn call_fetches(
    words: &[String],
    grammar: &Grammar,
) -> bool {
    let Some(verb) = words.iter().find(|word| return !word.starts_with('-')) else {
        return false;
    };
    if !FETCHING_VERBS.contains(&canonical_verb(grammar, verb)) {
        return false;
    }
    let lock_only = words.iter().any(|word| return word == "--lockfile-only");
    let resolves_nothing = words
        .iter()
        .any(|word| return word == "--frozen-lockfile" || word == "--offline");
    return !(lock_only && resolves_nothing);
}

/// The addresses of every target that fetches:
/// one that calls a fetching `chromapm` verb under any spelling the grammar declares,
/// or one whose `execution_dependencies` reach a target that does.
fn fetching_names(
    targets: &[Target],
    grammar: &Grammar,
) -> Vec<String> {
    let mut fetching: Vec<String> = Vec::new();
    loop {
        let before = fetching.len();
        for target in targets {
            if fetching.contains(&target.address) {
                continue;
            }
            let calls = chromapm_calls(&target.body)
                .iter()
                .any(|words| return call_fetches(words, grammar));
            let delegates = target
                .dependencies
                .iter()
                .any(|dependency| return fetching.contains(dependency));
            if calls || delegates {
                fetching.push(target.address.clone());
            }
        }
        if fetching.len() == before {
            return fetching;
        }
    }
}

/// Reports whether a target address is an internal generated step target,
/// whose name starts with an underscore.
fn is_internal_target(address: &str) -> bool {
    let local = address.split(':').next_back().unwrap_or(address);
    return local.starts_with('_');
}

/// Stand in for the module of `chromapm` the parser takes one option's name from.
/// The real one reaches the rest of that crate,
/// and this control reads commands and aliases,
/// which the name of an option does not touch.
mod compiling_on_this_computer {
    /// The option's name,
    /// under the constant the parser imports.
    pub const THE_OPTION_THAT_ALLOWS_COMPILING: &str = "compile-on-this-computer";
}

/// Compile the part of the parser that holds the verbs other programs ask,
/// which the parser imports under this name.
#[path = "../../../chromapm/cli/src/toolchain/verb_grammar_of_questions_other_programs_ask.rs"]
mod verb_grammar_of_questions_other_programs_ask;

/// Compile the actual parser in this repository-only control.
#[path = "../../../chromapm/cli/src/toolchain/verb_grammar.rs"]
mod verb_grammar;

/// Read the commands and aliases Clap registers,
/// including names declared by helper functions.
fn grammar_verbs() -> Grammar {
    return verb_grammar::build_command()
        .get_subcommands()
        .map(|command| {
            return (
                command.get_name().to_owned(),
                command.get_all_aliases().map(str::to_owned).collect(),
            );
        })
        .collect();
}

/// A fixture `BUILD` file with the shapes that must not fool the reader.
const FIXTURE_BUILD: &str = r##"
files(name="sources", sources=["**/*"])

adhoc_tool(
    name="alpha",
    runnable="//:node",
    args=["-e", "runChromapm(['update'])"],
    execution_dependencies=[":sources", ":beta"],
)

adhoc_tool(
    name="beta",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources"],
)

adhoc_tool(
    name="gamma",
    runnable="//:node",
    args=["-e", "chromapm install --global"],
    execution_dependencies=[":sources"],
)

adhoc_tool(
    name="delta",
    runnable="//:node",
    args=["-e", "runChromapm(['install', '--lockfile-only', '--frozen-lockfile'])"],
    execution_dependencies=[":sources"],
)

adhoc_tool(
    name="epsilon",
    runnable="//:node",
    args=["-e", "runChromapm(['i'])"],
    execution_dependencies=[":sources"],
)

adhoc_tool(
    name="zeta",
    runnable="//:node",
    args=["-e", "echo hello"],
    execution_dependencies=[":sources", ":alpha"],
)

adhoc_tool(
    name="offline",
    runnable="//:node",
    args=["-e", "runChromapm(['list'])"],
    execution_dependencies=[":sources"],
)

adhoc_tool(
    name="echo",
    runnable="//:node",
    args=["-e", "echo hello"],
    execution_dependencies=[":sources"],
)
"##;

/// The reader takes every target of both supported kinds with its body and resolved dependencies,
/// and leaves other targets out.
#[test]
fn the_reader_reads_targets_with_their_bodies_and_dependencies() {
    let targets = parse_build_targets(FIXTURE_BUILD, "//");
    let names: Vec<&str> = targets
        .iter()
        .map(|target| return target.address.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "//:alpha",
            "//:beta",
            "//:gamma",
            "//:delta",
            "//:epsilon",
            "//:zeta",
            "//:offline",
            "//:echo"
        ]
    );
    let alpha = targets
        .iter()
        .find(|target| return target.address == "//:alpha")
        .expect("alpha");
    assert_eq!(alpha.dependencies, ["//:sources", "//:beta"]);
    assert!(
        alpha.body.contains("runChromapm(['update'])"),
        "{}",
        alpha.body
    );
}

/// A grammar like the real one:
/// `install` with the alias `i`,
/// and the verbs that do not fetch.
fn fixture_grammar() -> Grammar {
    return vec![
        ("install".to_string(), vec!["i".to_string()]),
        ("update".to_string(), Vec::new()),
        ("outdated".to_string(), Vec::new()),
        ("list".to_string(), vec!["ls".to_string()]),
    ];
}

/// A target is found fetching through a direct call,
/// through a shell line,
/// through an alias of a fetching verb,
/// or through a dependency on a target that fetches,
/// while the offline `install` form is not.
#[test]
fn the_reader_finds_fetching_targets_and_skips_the_offline_install_forms() {
    let found = fetching_names(
        &parse_build_targets(FIXTURE_BUILD, "//"),
        &fixture_grammar(),
    );
    for address in ["//:alpha", "//:gamma", "//:epsilon", "//:zeta"] {
        assert!(
            found.iter().any(|item| return item == address),
            "{address}: {found:?}"
        );
    }
    for address in ["//:beta", "//:delta", "//:offline", "//:echo"] {
        assert!(
            !found.iter().any(|item| return item == address),
            "{address}: {found:?}"
        );
    }
}

/// A dependency in a package `BUILD` reaches a target of its own file by its local name,
/// and a root target reaches a package target by its full address.
#[test]
fn a_target_reaches_another_by_its_resolved_address() {
    let package = parse_build_targets(
        "adhoc_tool(\n    name=\"group\",\n    args=[\"-e\", \"\"],\n    execution_dependencies=[\":fetch\"],\n)\nadhoc_tool(\n    name=\"fetch\",\n    args=[\"-e\", \"runChromapm(['update'])\"],\n    execution_dependencies=[],\n)\n",
        "//package/x",
    );
    assert!(
        fetching_names(&package, &fixture_grammar())
            .iter()
            .any(|item| return item == "//package/x:group")
    );
    let root = parse_build_targets(
        "adhoc_tool(\n    name=\"delegate\",\n    args=[\"-e\", \"\"],\n    execution_dependencies=[\"//package/x:fetch\"],\n)\n",
        "//",
    );
    let mut both = root;
    both.extend(package);
    assert!(
        fetching_names(&both, &fixture_grammar())
            .iter()
            .any(|item| return item == "//:delegate")
    );
}

/// Both the primary command and its short form are classified from the real parser.
#[test]
fn grammar_includes_installs_alias() {
    assert!(grammar_verbs().iter().any(|(name, aliases)| {
        return name == "install" && aliases.iter().any(|alias| return alias == "i");
    }));
}

/// Every fetching public target in the root and package `BUILD` files must be on the list.
#[test]
fn every_fetching_pants_target_is_listed() {
    let fetching = fetching_names(&all_targets(), &grammar_verbs());
    for address in DETECTION_POSITIVE_CONTROL {
        assert!(
            fetching.iter().any(|item| return item == address),
            "the detection did not find {address}: {fetching:?}"
        );
    }
    for address in &fetching {
        if is_internal_target(address) {
            continue;
        }
        assert!(
            PANTS_TARGETS.contains(&address.as_str()),
            "Pants target {address} fetches but is not on the wg list"
        );
    }
}

/// Every listed address is a real target.
#[test]
fn every_listed_pants_target_exists() {
    let targets = all_targets();
    for listed in PANTS_TARGETS {
        let exists = targets
            .iter()
            .any(|target| return target.address == *listed);
        assert!(
            exists,
            "{listed} is on the wg list but no Pants target has that address"
        );
    }
}

/// The offline toolchain targets exist,
/// stay off the list,
/// and are not found fetching.
#[test]
fn offline_pants_targets_are_not_listed() {
    let targets = all_targets();
    let fetching = fetching_names(&targets, &grammar_verbs());
    for address in OFFLINE_TARGETS {
        assert!(
            targets
                .iter()
                .any(|target| return target.address == *address),
            "{address} no longer exists: update OFFLINE_TARGETS"
        );
        assert!(!PANTS_TARGETS.contains(address), "{address}");
        assert!(
            !fetching.iter().any(|item| return item == address),
            "{address} is found fetching"
        );
    }
}

/// The grammar is read,
/// every listed verb is a name or alias in it,
/// and every verb it declares is classified as fetching or offline.
#[test]
fn listed_chromapm_verbs_match_the_current_grammar() {
    let grammar = grammar_verbs();
    let names: Vec<&str> = grammar
        .iter()
        .map(|(name, _aliases)| return name.as_str())
        .collect();
    assert!(
        names.contains(&"install"),
        "the grammar reader found nothing useful: {names:?}"
    );
    let spellings: Vec<&str> = grammar
        .iter()
        .flat_map(|(name, aliases)| {
            return std::iter::once(name)
                .chain(aliases.iter())
                .map(String::as_str);
        })
        .collect();
    for verb in CHROMAPM_VERBS {
        assert!(
            spellings.contains(verb),
            "chromapm has no verb or alias {verb}: {spellings:?}"
        );
    }
    for (name, aliases) in &grammar {
        let fetches = FETCHING_VERBS.contains(&name.as_str());
        assert!(
            fetches || OFFLINE_VERBS.contains(&name.as_str()),
            "verb {name} is new: classify it as fetching or offline"
        );
        for spelling in std::iter::once(name).chain(aliases.iter()) {
            assert_eq!(
                CHROMAPM_VERBS.contains(&spelling.as_str()),
                fetches,
                "{spelling}"
            );
        }
    }
}

/// The listed launcher exists:
/// the source file,
/// and for the built entry the package's `bin` map and its source entry.
#[test]
fn listed_toolchain_scripts_exist() {
    for tail in TOOLCHAIN_SCRIPT_TAILS {
        let relative = format!("package{tail}");
        match relative.split_once("/dist/final/node/") {
            None => assert!(repository_root().join(&relative).is_file(), "{relative}"),
            Some((package, built)) => {
                let source = built.replace(".mjs", ".ts");
                assert!(
                    repository_root()
                        .join(package)
                        .join("src")
                        .join(&source)
                        .is_file(),
                    "{package}/src/{source}"
                );
                let manifest = read_repository_file(&format!("{package}/package.json"));
                let published = built.replace(".mjs", ".published.mjs");
                let names_built = manifest.contains(&format!("dist/final/node/{built}"))
                    || manifest.contains(&format!("dist/final/node/{published}"));
                let names_source = manifest.contains(&format!("src/{source}"));
                assert!(
                    names_built || names_source,
                    "{package}/package.json does not name {built} or src/{source}"
                );
            }
        }
    }
}
