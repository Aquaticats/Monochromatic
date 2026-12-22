//! What:
//! Repository record builder for the captured workload cases.
//! Why:
//! The captured TypeScript cases ran against a repository environment with
//! isolated home and runtime directories and a wrapper-first PATH.

use crate::concurrent_repository_model::{
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
    path_text,
};
use std::collections::BTreeMap;
use std::path::Path;

/// Build the repository record the captured cases used.
pub(super) fn repository_for(
    root: &Path,
    options: RepositoryOptions,
) -> ScenarioRepository {
    let mut base: BTreeMap<String, String> = BTreeMap::new();
    base.insert(String::from("HOME"), path_text(&root.join("home")));
    base.insert(
        String::from("XDG_CONFIG_HOME"),
        path_text(&root.join("home").join(".config")),
    );
    base.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    base.insert(String::from("LANG"), String::from("C"));
    base.insert(String::from("LC_ALL"), String::from("C"));
    base.insert(
        String::from("E2E_MARKER_DIR"),
        path_text(&root.join("markers")),
    );
    base.insert(
        String::from("E2E_LOG_DIR"),
        path_text(&root.join("logs")),
    );
    if let Some(mode) = options.hook_mode {
        base.insert(String::from("E2E_HOOK_MODE"), String::from(mode.as_str()));
    }
    let mut wrapper_env: BTreeMap<String, String> = base.clone();
    wrapper_env.insert(
        String::from("PATH"),
        format!("{}:/usr/bin:/bin", path_text(&root.join("wrapbin"))),
    );
    wrapper_env.insert(
        String::from("XDG_RUNTIME_DIR"),
        path_text(&root.join("runtime")),
    );
    let mut real_env: BTreeMap<String, String> = base;
    real_env.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    let branch: &str = match options.worktree {
        RepositoryWorktree::Linked => "work",
        RepositoryWorktree::Main => "main",
    };
    return ScenarioRepository {
        root: root.to_path_buf(),
        worktree: root.join("repo"),
        common_dir: root.join("repo").join(".git"),
        git_dir: root.join("repo").join(".git"),
        remote: root.join("remote.git"),
        branch: String::from(branch),
        real_git: root.join("standin").join("realgit"),
        marker_dir: root.join("markers"),
        log_dir: root.join("logs"),
        editor_program: root.join("tools").join("editor"),
        scripted_editor_program: root.join("tools").join("scripted-editor"),
        service: ScenarioService {
            runtime: root.join("runtime"),
        },
        wrapper_env,
        real_env,
        options,
    };
}
