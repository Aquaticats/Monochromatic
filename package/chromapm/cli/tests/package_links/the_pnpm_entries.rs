//! What:
//! The controls of which entries `package-links` takes from a `node_modules` folder:
//! pnpm's own four names and the packages beside them,
//! and no other entry whose name begins with a dot.
//! Why:
//! A tool's cache,
//! log or scratch folder beside the packages costs copy time and space,
//! and pnpm's list in its source is the rule that stays right as the next tool adds one.

/// Imports the fixture from the test binary root.
use super::Fixture;
/// Imports the file-system module for checking the copied destination.
use std::fs;
/// Imports the owned path type.
use std::path::PathBuf;
/// Imports the child process output record.
use std::process::Output;

#[test]
fn pnpm_entries_and_packages_are_copied_but_other_dot_entries_are_left_out() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.write_source("apps/one/package.json", b"{}\n");
    for kept in [
        "node_modules/.pnpm/lock.yaml",
        "node_modules/.pnpm/pkg@1.0.0/node_modules/pkg/index.js",
        "node_modules/.bin/tool",
        "node_modules/.modules.yaml",
        "node_modules/.pnpm-workspace-state-v1.json",
        "node_modules/kept.txt",
        "node_modules/@scope/pkg/index.js",
        "node_modules/pkg/.npmignore",
        "apps/one/node_modules/.pnpm/lock.yaml",
        "apps/one/node_modules/entry.txt",
    ] {
        fixture.write_source(kept, b"kept\n");
    }
    for left_out in [
        "node_modules/.monochromatic/log.jsonl",
        "node_modules/.cache/typescript/file",
        "node_modules/.pnpm-store/v11/file",
        "node_modules/.pnpm_patches/pkg/file",
        "node_modules/.ignored/pkg/file",
        "node_modules/.dot-file",
        "apps/one/node_modules/.monochromatic/log.jsonl",
    ] {
        fixture.write_source(left_out, b"left out\n");
    }

    let output: Output = fixture.run(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    let destination: PathBuf = fixture.destination();
    for kept in [
        "node_modules/.pnpm/lock.yaml",
        "node_modules/.pnpm/pkg@1.0.0/node_modules/pkg/index.js",
        "node_modules/.bin/tool",
        "node_modules/.modules.yaml",
        "node_modules/.pnpm-workspace-state-v1.json",
        "node_modules/kept.txt",
        "node_modules/@scope/pkg/index.js",
        "node_modules/pkg/.npmignore",
        "apps/one/node_modules/.pnpm/lock.yaml",
        "apps/one/node_modules/entry.txt",
    ] {
        assert!(
            fs::symlink_metadata(destination.join(kept).as_path()).is_ok(),
            "{kept} was not copied"
        );
    }
    for left_out in [
        "node_modules/.monochromatic",
        "node_modules/.cache",
        "node_modules/.pnpm-store",
        "node_modules/.pnpm_patches",
        "node_modules/.ignored",
        "node_modules/.dot-file",
        "apps/one/node_modules/.monochromatic",
    ] {
        assert!(
            fs::symlink_metadata(destination.join(left_out).as_path()).is_err(),
            "{left_out} was copied"
        );
    }
}
