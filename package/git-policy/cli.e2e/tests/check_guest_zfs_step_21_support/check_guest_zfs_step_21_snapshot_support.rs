//! Tiny package tree materialization for the shared snapshot helper.
use std::fs::write;
use std::path::{Path, PathBuf};
/// for (const { crate,
/// names } of CRATE_ENTRIES) for (const name of names) mkdir/write(...);
/// ```rust
pub fn write_tiny_package_root(case_dir: &Path) -> PathBuf {
    // Put the tiny package tree inside the disposable case.
    // Why: It is test scratch and never published.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(caseDir, 'package-source');
    // ```
    let root: PathBuf = case_dir.join("package-source");
    // Create one placeholder directory for every snapshot entry name.
    // Why: The shared copy walks each named path and copies directories recursively.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const crate of CRATE_ENTRIES) for (const name of crate.names) mkdirSync(..., { recursive: true });
    // ```
    for crate_entries in git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES {
        for name in crate_entries.names {
            // Build one entry directory path.
            // Why: A directory suffices because snapshot contents are not compared.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entry = join(root, crate.crate_folder, name);
            // ```
            let entry_path: PathBuf = root
                .join(crate_entries.crate_folder)
                .join(name);
            // Create the entry directory and one placeholder file.
            // Why: The shared copy reports a missing entry as a failed snapshot copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // mkdirSync(entry, { recursive: true }); writeFileSync(join(entry, 'placeholder.txt'), 'snapshot placeholder\n');
            // ```
            std::fs::create_dir_all(entry_path.as_path()).expect("snapshot entry folder is made");
            let _written = write(
                entry_path.join("placeholder.txt"),
                "snapshot placeholder\n",
            );
        }
    }
    return root;
}
