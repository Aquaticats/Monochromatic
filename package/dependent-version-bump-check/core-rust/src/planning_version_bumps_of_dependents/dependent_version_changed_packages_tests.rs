//! What:
//!  Controls for planning the patch rise of a changed registry package.
//! Why:
//!  The rule must follow shipped content,
//!  keep a higher hand-written version,
//!  raise an equal or lower one,
//!  and ignore packages outside the registry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const plan = await planChangedPackageBumps({ reader, changedPaths });
//! ```
use super::{
    ChangedPackagePlanOutcome,
    plan_changed_package_bumps,
};
use crate::planning_version_bumps_of_dependents::dependent_version_content::PlanError;
use crate::planning_version_bumps_of_dependents::dependent_version_plan::WorkspaceBumpPlan;
use crate::planning_version_bumps_of_dependents::dependent_version_release::UnsupportedVersion;
use crate::planning_version_bumps_of_dependents::dependent_version_test_support::{
    MemoryFile,
    MemoryWorkspace,
    changed,
    config,
    manifest_text,
    unchanged,
    workspace,
};

fn manifest(
    name: &str,
    version: &str,
    files: &str,
) -> String {
    return manifest_text(&format!(
        "  \"name\": \"{name}\",\n  \"version\": \"{version}\",\n  \"files\": [{files}]"
    ));
}

fn planned(
    memory: &mut MemoryWorkspace,
    changed_paths: &[&str],
) -> WorkspaceBumpPlan {
    let paths: Vec<Vec<u8>> = changed_paths
        .iter()
        .map(|path: &&str| return path.as_bytes().to_vec())
        .collect();
    let outcome: Result<ChangedPackagePlanOutcome, PlanError> =
        plan_changed_package_bumps(memory, paths.as_slice());
    let Ok(ChangedPackagePlanOutcome::Planned(plan)) = outcome else {
        panic!("expected a plan, got {outcome:?}");
    };
    return plan;
}

fn package(
    name: &str,
    version: &str,
    base_version: &str,
    files: &str,
) -> Vec<MemoryFile> {
    let manifest_path: String = format!("package/module/pkg/package.json");
    return vec![
        config(&[name]),
        changed(
            manifest_path.as_str(),
            &manifest(name, version, files),
            Some(&manifest(name, base_version, files)),
        ),
        changed(
            "package/module/pkg/src/index.ts",
            "export const value = 2;\n",
            Some("export const value = 1;\n"),
        ),
    ];
}

#[test]
fn rises_a_changed_package_whose_version_is_not_higher() {
    let mut memory: MemoryWorkspace = workspace(package("@s/pkg", "0.1.0", "0.1.0", "\"src\""));
    let plan: WorkspaceBumpPlan = planned(&mut memory, &["package/module/pkg/src/index.ts"]);
    assert_eq!(plan.bumped_names, ["@s/pkg"]);
    assert_eq!(plan.bumps.len(), 1);
    let bump = &plan.bumps[0];
    assert_eq!(bump.path, b"package/module/pkg/package.json");
    assert_eq!(bump.planned.bump.from, "0.1.0");
    assert_eq!(bump.planned.bump.to, "0.1.1");
    assert_eq!(
        String::from_utf8_lossy(&bump.replacement),
        manifest("@s/pkg", "0.1.1", "\"src\"")
    );
}

#[test]
fn keeps_a_higher_hand_written_version() {
    let mut memory: MemoryWorkspace = workspace(package("@s/pkg", "0.2.0", "0.1.0", "\"src\""));
    let plan: WorkspaceBumpPlan = planned(&mut memory, &["package/module/pkg/src/index.ts"]);
    assert!(plan.bumped_names.is_empty());
    assert!(plan.bumps.is_empty());
}

#[test]
fn raises_a_second_branch_above_the_version_main_already_holds() {
    let mut memory: MemoryWorkspace = workspace(package("@s/pkg", "0.1.1", "0.1.1", "\"src\""));
    let plan: WorkspaceBumpPlan = planned(&mut memory, &["package/module/pkg/src/index.ts"]);
    assert_eq!(plan.bumps[0].planned.bump.to, "0.1.2");
    let mut lowered: MemoryWorkspace =
        workspace(package("@s/pkg", "0.1.0", "0.1.1", "\"src\""));
    let plan_of_lowered: WorkspaceBumpPlan =
        planned(&mut lowered, &["package/module/pkg/src/index.ts"]);
    assert_eq!(plan_of_lowered.bumps[0].planned.bump.to, "0.1.2");
}

#[test]
fn ignores_test_only_changes_when_only_built_output_is_named() {
    let mut files: Vec<MemoryFile> = package("@s/pkg", "0.1.0", "0.1.0", "\"dist/final\"");
    files.push(unchanged(
        "package/module/pkg/src/index.unit.test.ts",
        "test();\n",
    ));
    files.push(changed(
        "package/module/pkg/src/index.unit.test.ts",
        "test(2);\n",
        Some("test(1);\n"),
    ));
    let mut memory: MemoryWorkspace = workspace(files);
    let plan: WorkspaceBumpPlan =
        planned(&mut memory, &["package/module/pkg/src/index.unit.test.ts"]);
    assert!(plan.bumps.is_empty());
    let mut source: MemoryWorkspace =
        workspace(package("@s/pkg", "0.1.0", "0.1.0", "\"dist/final\""));
    let plan_of_source: WorkspaceBumpPlan =
        planned(&mut source, &["package/module/pkg/src/index.ts"]);
    assert_eq!(plan_of_source.bumps[0].planned.bump.to, "0.1.1");
}

#[test]
fn ships_tests_inside_a_listed_src_directory() {
    let mut files: Vec<MemoryFile> = package("@s/pkg", "0.1.0", "0.1.0", "\"src\"");
    files.push(changed(
        "package/module/pkg/src/index.unit.test.ts",
        "test(2);\n",
        Some("test(1);\n"),
    ));
    let mut memory: MemoryWorkspace = workspace(files);
    let plan: WorkspaceBumpPlan =
        planned(&mut memory, &["package/module/pkg/src/index.unit.test.ts"]);
    assert_eq!(plan.bumps[0].planned.bump.to, "0.1.1");
}

#[test]
fn ignores_a_package_outside_the_registry_and_a_new_package() {
    let mut non_registry: MemoryWorkspace =
        workspace(package("@s/pkg", "0.1.0", "0.1.0", "\"src\""));
    non_registry.files[0] = config(&["@s/other"]);
    let plan: WorkspaceBumpPlan = planned(&mut non_registry, &["package/module/pkg/src/index.ts"]);
    assert!(plan.bumps.is_empty());
    let mut new_package: MemoryWorkspace = workspace(vec![
        config(&["@s/pkg"]),
        changed(
            "package/module/pkg/package.json",
            &manifest("@s/pkg", "0.1.0", "\"src\""),
            None,
        ),
        changed("package/module/pkg/src/index.ts", "new\n", None),
    ]);
    let plan_of_new_package: WorkspaceBumpPlan =
        planned(&mut new_package, &["package/module/pkg/src/index.ts"]);
    assert!(plan_of_new_package.bumps.is_empty());
}

#[test]
fn ignores_repository_paths_outside_package_directories() {
    let mut memory: MemoryWorkspace = workspace(package("@s/pkg", "0.1.0", "0.1.0", "\"src\""));
    let plan: WorkspaceBumpPlan = planned(&mut memory, &["doc/readme.md"]);
    assert!(plan.bumps.is_empty());
}

#[test]
fn reports_an_unsupported_version_for_a_hand_bump() {
    let mut memory: MemoryWorkspace =
        workspace(package("@s/pkg", "1.0.0-alpha", "1.0.0-alpha", "\"src\""));
    let paths: Vec<Vec<u8>> = vec![b"package/module/pkg/src/index.ts".to_vec()];
    assert_eq!(
        plan_changed_package_bumps(&mut memory, paths.as_slice()),
        Ok(ChangedPackagePlanOutcome::Unsupported(UnsupportedVersion {
            name: String::from("@s/pkg"),
            version: "1.0.0-alpha".encode_utf16().collect(),
        }))
    );
}
