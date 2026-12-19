//! Verifies the update entry-point list with allowed and rejected command lines.
//! The list is checked against the repository's targets,
//! verbs and launcher in the `source_tests` module.

/// Checks the list against the repository's Pants `BUILD` targets,
/// the `chromapm` grammar and the launcher script.
#[path = "update_entry_points_source_tests.rs"]
mod source_tests;

/// The list and the classifier.
use crate::install_roots::install_roots;
/// The list and the classifier.
use crate::update_entry_points::{
    CHROMAPM_VERBS,
    MatchReason,
    PANTS_TARGETS,
    TOOLCHAIN_SCRIPT_TAILS,
    classify,
};
/// Fixture paths.
use std::path::{
    Path,
    PathBuf,
};

/// Builds a raw command line from words.
fn words(items: &[&str]) -> Vec<Vec<u8>> {
    return items
        .iter()
        .map(|item| return item.as_bytes().to_vec())
        .collect();
}

/// Roots for a fictional user whose home has two spellings.
fn roots() -> Vec<PathBuf> {
    return install_roots(
        Path::new("/home/tester"),
        Some(Path::new("/var/home/tester")),
    )
    .roots;
}

/// Classifies a fixture command line run by the executable at `exe`.
fn classify_line(
    exe: &str,
    line: &[&str],
) -> Option<MatchReason> {
    return classify(Path::new(exe), &words(line), &roots());
}

/// A launcher path in a fixture checkout,
/// built from a listed tail.
fn launcher_path(tail: &str) -> String {
    return format!("/repo/package{tail}");
}

/// Accepts every fetching Pants target in `pants export-codegen` and `pants run`.
#[test]
fn pants_runs_of_fetching_targets_match() {
    for target in PANTS_TARGETS {
        assert_eq!(
            classify_line(
                "/usr/local/bin/pants",
                &["pants", "--no-pantsd", "export-codegen", target]
            ),
            Some(MatchReason::PantsTask),
            "{target}"
        );
    }
    assert_eq!(
        classify_line(
            "/usr/bin/pants",
            &["pants", "run", "//:chromapm.update.global"]
        ),
        Some(MatchReason::PantsTask)
    );
}

/// Rejects other Pants commands and target names that only mention a toolchain name inside another word,
/// and the offline toolchain targets.
#[test]
fn other_pants_commands_do_not_match() {
    for line in [
        vec!["pants", "--no-pantsd", "export-codegen", "//:chromapm.list"],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//:chromapm.list.global",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//:chromapm.lock.check",
        ],
        vec!["pants", "--no-pantsd", "export-codegen", "//:lint"],
        vec!["pants", "list"],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//:chromapm.installing",
        ],
        vec![
            "pants",
            "--no-pantsd",
            "export-codegen",
            "//:x:chromapm.install",
        ],
    ] {
        assert_eq!(classify_line("/usr/bin/pants", &line), None, "{line:?}");
    }
    assert_eq!(
        classify_line(
            "/usr/bin/other",
            &["other", "export-codegen", "//:chromapm.install"]
        ),
        None
    );
}

/// Accepts the fetching `chromapm` verbs with or without `-g`.
#[test]
fn chromapm_fetching_verbs_match() {
    for verb in CHROMAPM_VERBS {
        assert_eq!(
            classify_line("/x/chromapm", &["chromapm", verb]),
            Some(MatchReason::ChromapmVerb),
            "{verb}"
        );
        assert_eq!(
            classify_line("/x/chromapm", &["chromapm", "-g", verb]),
            Some(MatchReason::ChromapmVerb)
        );
        assert_eq!(
            classify_line("/x/chromapm", &["chromapm", verb, "--global"]),
            Some(MatchReason::ChromapmVerb)
        );
    }
}

/// Rejects the offline and read-only `chromapm` verbs.
#[test]
fn chromapm_offline_verbs_do_not_match() {
    for verb in ["list", "ls", "bin", "store", "cache", "setup", "prune"] {
        assert_eq!(
            classify_line("/x/chromapm", &["chromapm", verb]),
            None,
            "{verb}"
        );
        assert_eq!(
            classify_line("/x/chromapm", &["chromapm", "-g", verb]),
            None,
            "{verb}"
        );
    }
    assert_eq!(classify_line("/x/chromapm", &["chromapm"]), None);
    assert_eq!(classify_line("/x/other", &["other", "install"]), None);
}

/// A similarly named executable is a different program.
#[test]
fn a_similarly_named_program_does_not_match() {
    assert_eq!(
        classify_line("/usr/bin/chromapmx", &["chromapmx", "install"]),
        None
    );
}

/// A first command-line word set by `exec -a` never makes another executable an entry point,
/// because only the resolved executable name is trusted.
#[test]
fn a_forged_first_word_does_not_match() {
    let launcher = launcher_path(TOOLCHAIN_SCRIPT_TAILS[0]);
    assert_eq!(
        classify_line("/usr/bin/curl", &["chromapm", "https://example.org"]),
        None
    );
    assert_eq!(
        classify_line("/usr/bin/sleep", &["/usr/bin/chromapm", "30"]),
        None
    );
    assert_eq!(
        classify_line(
            "/usr/bin/curl",
            &[
                "pants",
                "--no-pantsd",
                "export-codegen",
                "//:chromapm.install"
            ]
        ),
        None
    );
    assert_eq!(
        classify_line("/usr/bin/curl", &["chromapm", "install"]),
        None
    );
    assert_eq!(classify_line("/usr/bin/curl", &["node", &launcher]), None);
    assert_eq!(classify_line("/usr/bin/curl", &["tool"]), None);
}

/// Names that belong to the entry points match through the executable even when the first word is odd,
/// so the check stays usable for real launches.
#[test]
fn the_real_executables_match_whatever_the_first_word_says() {
    let launcher = launcher_path(TOOLCHAIN_SCRIPT_TAILS[0]);
    assert_eq!(
        classify_line(
            "/usr/bin/pants",
            &[
                "pants",
                "--no-pantsd",
                "export-codegen",
                "//:chromapm.install"
            ]
        ),
        Some(MatchReason::PantsTask)
    );
    assert_eq!(
        classify_line("/x/chromapm", &["/x/chromapm", "update"]),
        Some(MatchReason::ChromapmVerb)
    );
    assert_eq!(
        classify_line("/x/chromapm", &["/home/tester/.cargo/bin/chromapm", "list"]),
        None
    );
    assert_eq!(
        classify_line("/usr/bin/node", &["node", &launcher, "update"]),
        Some(MatchReason::ToolchainScript)
    );
}

/// Accepts the launcher run by node,
/// from the source and from the built entry,
/// and rejects other scripts and lookalike paths.
#[test]
fn toolchain_scripts_run_by_node_match() {
    for tail in TOOLCHAIN_SCRIPT_TAILS {
        let script = launcher_path(tail);
        assert_eq!(
            classify_line("/usr/bin/node", &["node", &script]),
            Some(MatchReason::ToolchainScript),
            "{script}"
        );
        assert_eq!(
            classify_line("/usr/bin/node", &["node", &script, "--global"]),
            Some(MatchReason::ToolchainScript)
        );
        assert_eq!(
            classify_line("/usr/bin/other", &["other", &script]),
            None,
            "{script}"
        );
        let backup = format!("{script}.bak");
        assert_eq!(
            classify_line("/usr/bin/node", &["node", &backup]),
            None,
            "{backup}"
        );
        let sibling_package = script.replace("core-exec", "core-exec-evil");
        assert_eq!(
            classify_line("/usr/bin/node", &["node", &sibling_package]),
            None,
            "{sibling_package}"
        );
    }
    for script in [
        "/repo/package/monorepo-task/core-exec/src/chromapm.unit.test.ts",
        "/repo/package/monorepo-task/core-exec/src/chromapm-lock-read.ts",
        "/repo/package/other/chromapm.ts",
        "/repo/package/file-enforcer/core/src/toolchain/sync.ts",
    ] {
        assert_eq!(
            classify_line("/usr/bin/node", &["node", script]),
            None,
            "{script}"
        );
    }
}

/// Accepts executables below either root in both home spellings and rejects siblings and lookalikes.
#[test]
fn executables_under_the_install_roots_match() {
    for exe in [
        "/var/home/tester/.local/share/monochromatic-dev/toolchain/node/26.13.0/bin/node",
        "/home/tester/.local/share/monochromatic-dev/toolchain-global/uv/0.13.6/uv",
        "/var/home/tester/.local/share/monochromatic-dev/toolchain/cargo/fd-find/10.4.2/bin/fd",
    ] {
        assert_eq!(
            classify_line(exe, &["tool"]),
            Some(MatchReason::ToolchainPath),
            "{exe}"
        );
    }
    for exe in [
        "/usr/bin/curl",
        "/var/home/tester/.local/share/monochromatic-dev/toolchain-evil/bin/x",
        "/var/home/tester/.local/share/monochromatic-dev/tool/x",
        "/var/home/other/.local/share/monochromatic-dev/toolchain/bin/x",
        "/var/home/tester/.local/share/mise/installs/node/26.10.0/bin/node",
        "/tmp/var/home/tester/.local/share/monochromatic-dev/toolchain/bin/x",
        "/var/home/tester/.cargo/bin/rustup",
    ] {
        assert_eq!(classify_line(exe, &["tool"]), None, "{exe}");
    }
}

/// Builds the install roots without a canonical spelling when the home does not exist.
#[test]
fn install_roots_list_each_spelling_once() {
    assert_eq!(install_roots(Path::new("/home/a"), None).roots.len(), 2);
    assert_eq!(
        install_roots(Path::new("/home/a"), Some(Path::new("/home/a")))
            .roots
            .len(),
        2
    );
    assert_eq!(
        install_roots(Path::new("/home/a"), Some(Path::new("/var/home/a")))
            .roots
            .len(),
        4
    );
}

/// Pi's CLI entry,
/// as the installed shim execs it:
/// a versioned store path whose tail names the package and the bundle.
const PI_CLI_TAIL: &str = "/pi-coding-agent/dist/bundle/cli.js";

/// Path of Pi's CLI entry in a fixture store.
fn pi_cli_path() -> String {
    return format!("/home/tester/.local/share/pnpm/store/v11/links/@earendil-works{PI_CLI_TAIL}");
}

/// Pi's own agent is recognized by the word it sets for itself and by the entry it runs,
/// while the same word on another executable and a lookalike entry stay unmatched.
#[test]
fn pi_is_recognized_by_its_own_word_and_by_the_entry_it_runs() {
    // Pi rewrites its process title, so the running process keeps one word: its own name.
    assert_eq!(
        classify_line("/usr/bin/node", &["pi"]),
        Some(MatchReason::PiAgent)
    );
    // Before that rewrite the exec event carries node and the entry Pi runs.
    let cli = pi_cli_path();
    assert_eq!(
        classify_line("/usr/bin/node", &["node", &cli]),
        Some(MatchReason::PiAgent),
        "{cli}"
    );
    // A first command-line word is free to set, so only node may carry it.
    assert_eq!(classify_line("/usr/bin/curl", &["pi"]), None);
    assert_eq!(classify_line("/usr/bin/node", &["node", "pi"]), None);
    assert_eq!(
        classify_line("/usr/bin/node", &["node", "client.js", "pi"]),
        None
    );
    for lookalike in [
        "/tmp/pi",
        "/tmp/bundle/cli.js",
        "/home/tester/pi-coding-agent/dist/bundle/cli.js.bak",
        "/home/tester/pi-coding-agent/dist/cli.js",
    ] {
        assert_eq!(
            classify_line("/usr/bin/node", &["node", lookalike]),
            None,
            "{lookalike}"
        );
    }
    // A checkout of the same package runs the same entry, so the tail decides and the store version does not.
    assert_eq!(
        classify_line(
            "/usr/bin/node",
            &["node", "/repo/checkout/pi-coding-agent/dist/bundle/cli.js"]
        ),
        Some(MatchReason::PiAgent)
    );
    // Another executable that runs the same entry is not Pi's node.
    assert_eq!(classify_line("/usr/bin/other", &["other", &cli]), None);
}
