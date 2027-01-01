//! The native image must carry the complete offline runner,
//! including its positive controls.
//! Both stages are inspected separately so the test cannot accept a helper copied but never built.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::concurrent_image_request::native_image_containerfile;

/// The production runner and every helper have to come from the locked build.
#[test]
fn the_rust_image_builds_and_installs_every_program_next_to_the_consumer() {
    let workers = 1;
    let text = native_image_containerfile("compiler", "runtime", workers, true);
    let (compile, runtime) = text
        .split_once("FROM runtime")
        .expect("the final image stage");
    assert!(compile.contains("--locked"));
    assert!(compile.contains("test-only-switches"));
    let compile_suite = compile
        .split("WORKDIR /work/package/git-policy/cli.e2e")
        .nth(1)
        .expect("build the consumer in its own workspace");
    assert!(compile_suite.contains("--locked") && compile_suite.contains("--offline"));
    for program in [
        "run_commit_catalog",
        "commit_helper_editor_that_holds_until_released",
        "commit_helper_editor_that_marks_two_points",
        "commit_helper_hook_that_records_and_can_hold",
    ] {
        assert!(
            compile_suite.contains(&format!("\"--bin\", \"{program}\"")),
            "{program}"
        );
        assert!(
            runtime.contains(&format!("/{program} /fixture/e2e/{program}\n")),
            "{program}"
        );
    }
    assert!(runtime.contains(" /fixture/e2e/commit-shape-trace.json"));
    assert!(!runtime.contains("node_modules"));
}
