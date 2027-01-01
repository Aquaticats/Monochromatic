//! What:
//!     Runs made-up branch texts through the TypeScript branch scan under Node
//!     and through this crate,
//!     and compares the findings each names.
//! Why:
//!     The crate replaces the TypeScript classifiers,
//!     so both must name the same places for every kind of trace,
//!     for clean lines,
//!     and for near misses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare-with-the-typescript.unit.test.ts
//! ```

// Node is started as a child process, which this test writes through Unix pipes.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the public finding reader,
/// formatter and types under test.
use monochromatic_machine_traces_in_text::{
    ScanLocation,
    ScannedText,
    findings_in,
    format_finding,
};
/// Import the pipe writer used to send the JSON input to Node.
use std::io::Write as _;
/// Import the process builder and the pipe kinds.
use std::process::{
    Command,
    Stdio,
};

/// Join pieces into one made-up value,
/// so this file holds no shapes whole.
fn joined(
    parts: &[&str],
    separator: &str,
) -> String {
    return parts.join(separator);
}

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

/// One made-up piece of branch text and the place it stands at.
struct Case {
    // The location as the TypeScript union spells its kind.
    kind: &'static str,
    // The path of a file place.
    path: String,
    // The line number of a line place.
    line: usize,
    // The commit of a message line.
    commit: String,
    // The line's text.
    text: String,
}

impl Case {
    // An added line of a file.
    fn added(
        path: &str,
        line: usize,
        text: String,
    ) -> Case {
        return Case {
            kind: "added-line",
            path: String::from(path),
            line,
            commit: String::new(),
            text,
        };
    }

    // A new file name.
    fn new_file(
        path: &str,
        text: String,
    ) -> Case {
        return Case {
            kind: "new-file-name",
            path: String::from(path),
            line: 0,
            commit: String::new(),
            text,
        };
    }

    // A line of the branch's tree.
    fn tree_line(
        path: &str,
        line: usize,
        text: String,
    ) -> Case {
        return Case {
            kind: "tree-line",
            path: String::from(path),
            line,
            commit: String::new(),
            text,
        };
    }

    // A line of a commit message.
    fn commit_line(
        commit: &str,
        line: usize,
        text: String,
    ) -> Case {
        return Case {
            kind: "commit-message-line",
            path: String::new(),
            line,
            commit: String::from(commit),
            text,
        };
    }

    // The crate's location value for this place.
    fn location(&self) -> ScanLocation {
        if self.kind == "added-line" {
            return ScanLocation::AddedLine {
                path: self.path.clone(),
                line: self.line,
            };
        }
        if self.kind == "new-file-name" {
            return ScanLocation::NewFileName {
                path: self.path.clone(),
            };
        }
        if self.kind == "tree-line" {
            return ScanLocation::TreeLine {
                path: self.path.clone(),
                line: self.line,
            };
        }
        return ScanLocation::CommitMessageLine {
            commit: self.commit.clone(),
            line: self.line,
        };
    }

    // The JSON object the Node script reads.
    fn json(&self) -> String {
        let mut fields = vec![format!("\"kind\":{}", json_text(self.kind))];
        if self.kind == "commit-message-line" {
            fields.push(format!("\"commit\":{}", json_text(self.commit.as_str())));
            fields.push(format!("\"line\":{}", self.line));
        } else {
            fields.push(format!("\"path\":{}", json_text(self.path.as_str())));
            if self.kind != "new-file-name" {
                fields.push(format!("\"line\":{}", self.line));
            }
        }
        return format!(
            "{{\"location\":{{{}}},\"text\":{}}}",
            fields.join(","),
            json_text(self.text.as_str())
        );
    }
}

/// Build the made-up cases:
/// every kind of trace,
/// clean lines and near misses.
fn made_up_cases() -> Vec<Case> {
    let public_v4 = joined(&["111", "222", "33", "44"], ".");
    let public_v6 = joined(&["2a03", "f00d", "1bad", "c0de", "", "1"], ":");
    let hex = joined(&["0f8fad5b", "d9cb469f", "a1657086", "7728950e"], "");
    let uuid = joined(&["0f8fad5b", "d9cb", "469f", "a165", "70867728950e"], "-");
    let host = joined(&["vps", "1a2b3c4d", "vps", "ovh", "ca"], ".");
    let handle = joined(&["zz", "12345", "ovh"], "-");
    let number = joined(&["765", "4321"], "");
    let digest_body = "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789+/";
    let digest = digest_body.chars().take(43).collect::<String>();
    let public_prefix = joined(&["ssh-ed", "25519 "], "");
    let public_material = joined(&["AAAAC3NzaC1lZDI1NTE5", "AAAAIMVMstandinkey"], "");
    let header = joined(&["-----BEGIN ", "OPENSSH ", "PRIVATE KEY", "-----"], "");
    let ephemeral = joined(&["ephemeral", "0a1b2c3d"], "-");
    let digest_hex = joined(&[&"ab".repeat(32)], "");
    let cases = vec![
        Case::added("doc/evidence.md", 1, format!("it answered on {public_v4}")),
        Case::added("doc/evidence.md", 2, format!("ssh://{public_v4}:22/")),
        Case::added(
            "doc/evidence.md",
            3,
            String::from("it answered on 203.0.113.9"),
        ),
        Case::added(
            "doc/evidence.md",
            4,
            String::from("it answered on 10.0.0.5"),
        ),
        Case::added(
            "doc/evidence.md",
            5,
            format!("it answered on [{public_v6}]"),
        ),
        Case::added(
            "doc/evidence.md",
            6,
            String::from("it answered on [2001:db8::1]"),
        ),
        Case::added("doc/evidence.md", 7, String::from("it answered on [::1]")),
        Case::added(
            "doc/evidence.md",
            8,
            String::from("it answered on [fe80::1]"),
        ),
        Case::added(
            "doc/evidence.md",
            9,
            String::from("it answered on [fd00::1]"),
        ),
        Case::added(
            "doc/evidence.md",
            10,
            String::from("the interface 00:1a:2b:3c:4d:5e stayed up"),
        ),
        Case::added(
            "doc/evidence.md",
            11,
            String::from("the step ended at 12:30:45"),
        ),
        Case::added("doc/evidence.md", 12, String::from("0::*)")),
        Case::added(
            "doc/evidence.md",
            13,
            String::from("0::/user.slice/user-1000.slice"),
        ),
        Case::added(
            "doc/evidence.md",
            14,
            String::from("the log came from zz-live-one that night"),
        ),
        Case::added(
            "doc/evidence.md",
            15,
            String::from("domain mvm-zz-live-two answered"),
        ),
        Case::added(
            "doc/evidence.md",
            16,
            String::from("doc/planning/example/zz-live-one-build.log"),
        ),
        Case::added(
            "doc/evidence.md",
            17,
            String::from("the log came from zz-gone-three"),
        ),
        Case::added(
            "doc/evidence.md",
            18,
            String::from("the log came from zz-live-onex"),
        ),
        Case::added("doc/evidence.md", 19, format!("machine id {hex}")),
        Case::added("doc/evidence.md", 20, format!("the machine was {hex}")),
        Case::added(
            "doc/evidence.md",
            21,
            format!("it was {uuid} in the listing"),
        ),
        Case::added(
            "doc/evidence.md",
            22,
            format!("it answered as {host} that night"),
        ),
        Case::added(
            "doc/evidence.md",
            23,
            String::from("the key came from ca.api.ovh.com"),
        ),
        Case::added(
            "doc/evidence.md",
            24,
            String::from("the key came from www.ovhcloud.com"),
        ),
        Case::added(
            "src/example.unit.test.ts",
            1,
            format!("const AN_INVENTED_MACHINE_ID = '{hex}';"),
        ),
        Case::added(
            "doc/evidence.md",
            25,
            format!("sha256 {digest_hex} of the image"),
        ),
        Case::added("doc/evidence.md", 26, format!("the account {handle}")),
        Case::added(
            "doc/evidence.md",
            27,
            format!("the account number {number} billed it"),
        ),
        Case::added(
            "doc/evidence.md",
            28,
            format!(
                "FORCEDACT phase=other-account-task-ended account=another control=refused ms={number}"
            ),
        ),
        Case::added(
            "doc/evidence.md",
            29,
            String::from("the machine stood in BHS5"),
        ),
        Case::added(
            "doc/evidence.md",
            30,
            String::from("the machine stood in EU-WEST-PAR"),
        ),
        Case::added(
            "doc/evidence.md",
            31,
            format!("the key was SHA256:{digest}"),
        ),
        Case::added(
            "doc/evidence.md",
            32,
            String::from("the fingerprint is written SHA256: and nothing follows"),
        ),
        Case::added(
            "doc/evidence.md",
            33,
            format!("{public_prefix}{public_material}"),
        ),
        Case::added(
            "doc/evidence.md",
            34,
            String::from("the guest only takes ssh-ed25519 keys"),
        ),
        Case::added("doc/evidence.md", 35, header),
        Case::added("doc/evidence.md", 36, format!("the key was {ephemeral}")),
        Case::added(
            "doc/evidence.md",
            37,
            String::from("ephemeral-<eight hex digits>"),
        ),
        Case::added("doc/evidence.md", 38, String::from("ephemeral-0a1b")),
        Case::added(
            "doc/list.txt",
            1,
            String::from("zz-gone-three active (2 vCPUs, 8 GiB)"),
        ),
        Case::added(
            "doc/list.txt",
            2,
            String::from("zz-gone-three deleting in BHS5"),
        ),
        Case::added(
            "doc/list.txt",
            3,
            String::from("zz-gone-three running (2 vCPUs, 8 G"),
        ),
        Case::added(
            "doc/list.txt",
            4,
            String::from("re-export in the tree in the plan"),
        ),
        Case::added(
            "doc/list.txt",
            5,
            String::from("zz-lv-01 active 2 vCPUs, 8 GiB"),
        ),
        Case::added(
            "doc/list.txt",
            6,
            String::from("zz-ov-01                 active  (1 vCPU, 1 GiB)"),
        ),
        Case::added(
            "doc/list.txt",
            7,
            String::from("re-export in the root makes the root use the folder)"),
        ),
        Case::added(
            "doc/evidence.md",
            39,
            String::from("the build ran on the rented machine"),
        ),
        Case::added(
            "doc/evidence.md",
            40,
            format!("it answered on {public_v4} with key {ephemeral}"),
        ),
        Case::added(
            "doc/evidence.md",
            41,
            String::from("café near miss with texte"),
        ),
        Case::new_file(
            "doc/zz-live-one-build.log",
            String::from("doc/zz-live-one-build.log"),
        ),
        Case::new_file("doc/plain.md", String::from("doc/plain.md")),
        Case::tree_line(
            "doc/kept.txt",
            1,
            String::from("the label zz-live-one stays here"),
        ),
        Case::tree_line(
            "doc/plain.txt",
            2,
            String::from("nothing here names a machine"),
        ),
        Case::commit_line("1a2b3c4d5e", 1, format!("and it answered on {public_v4}")),
        Case::commit_line("1a2b3c4d5e", 2, String::from("a clean message line")),
        Case::commit_line("6f7a8b9c0d", 1, String::from("the label zz-live-two stays")),
    ];
    return cases;
}

/// Run the TypeScript findings under Node and answer the formatted lines.
fn typescript_lines(
    cases: &[Case],
    live_names: &[String],
) -> Vec<String> {
    // The folder this crate stands in.
    let manifest_folder = env!("CARGO_MANIFEST_DIR");
    // The crate folder as a path.
    let crate_folder = std::path::Path::new(manifest_folder);
    // The repository root above the crate's package.
    let repository_root = crate_folder
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root must resolve");
    // The TypeScript file the Node script loads.
    let branch_scan = repository_root
        .join("package")
        .join("mvm")
        .join("cli")
        .join("src")
        .join("branch-scan.ts");
    // The Node script that reads JSON and prints the TypeScript findings.
    let script = concat!(
        "const { readFileSync } = await import('node:fs');\n",
        "const { pathToFileURL } = await import('node:url');\n",
        "const { findingsIn, formatFinding } = await import(pathToFileURL(process.env.BRANCH_SCAN_TS).href);\n",
        "const input = JSON.parse(readFileSync(0, 'utf8'));\n",
        "const findings = findingsIn({ additions: input.additions, liveNames: input.liveNames });\n",
        "const lines = findings.map((finding) => formatFinding({ finding, liveNames: input.liveNames }));\n",
        "process.stdout.write(lines.join('\\n'));\n",
    );
    // The JSON additions array.
    let cases_json = cases
        .iter()
        .map(Case::json)
        .collect::<Vec<String>>()
        .join(",");
    // The JSON live names array.
    let names_json = live_names
        .iter()
        .map(|name| return json_text(name.as_str()))
        .collect::<Vec<String>>()
        .join(",");
    // The whole JSON request.
    let input = format!("{{\"additions\":[{cases_json}],\"liveNames\":[{names_json}]}}");
    // The Node child process.
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(script)
        .env("BRANCH_SCAN_TS", branch_scan.as_os_str())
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
    // The Node child's finished output.
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // Everything Node wrote to standard output.
    let stdout = String::from_utf8(output.stdout).expect("Node writes UTF-8");
    if stdout.is_empty() {
        return Vec::new();
    }
    return stdout.split('\n').map(String::from).collect();
}

/// What:
///     One comparison test over made-up texts of every trace kind,
///     clean lines and near misses.
/// Why:
///     A difference in either classifier or in how a place prints must fail here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the same places as the TypeScript scan', () => { ... });
/// ```
#[test]
fn the_same_places_are_named_as_the_typescript_scan() {
    // Every made-up piece of branch text, with its place.
    let cases = made_up_cases();
    // The labels the listing holds.
    let live_names = vec![String::from("zz-live-one"), String::from("zz-live-two")];
    // The crate's scanned texts, built from the same made-up cases.
    let additions = cases
        .iter()
        .map(|case| {
            return ScannedText {
                location: case.location(),
                text: case.text.clone(),
            };
        })
        .collect::<Vec<ScannedText>>();
    // The findings this crate prints.
    let from_rust = findings_in(additions.as_slice(), live_names.as_slice())
        .iter()
        .map(|finding| return format_finding(finding, live_names.as_slice()))
        .collect::<Vec<String>>();
    // The findings the TypeScript scan prints under Node.
    let from_typescript = typescript_lines(cases.as_slice(), live_names.as_slice());
    assert_eq!(from_rust, from_typescript);
}
