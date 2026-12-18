//! What:
//!  One draw of a finished shadow,
//!  with the trees nothing renewed swept beside it.
//! Why:
//!   The service's stock calls this draw;
//!  `service_shadow_draw.rs` keeps the stock and the start that calls it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await drawOne({ context, commonDir, gitDir, repository, stock });
//! ```

/// What a creation is made from.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate;
/// The finished shadows the service draws out of the pool ahead of the commits that ask for one.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::{
    draw,
    sweep_drawn,
};
/// Where the pool holds what a draw moves out of it.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::{
    members,
    pool_root_for,
};
/// Process context and the failure of a step.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::SystemTime;

/// What:
///  The stock one draw hands its finished tree to.
/// Why:
///  The service's stock lives in `service_shadow_draw.rs`,
///  and a draw that takes it through this trait keeps the draw out of that file's line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface DrawnTreeStock { noteReady(tree: string): void; }
/// ```
pub(super) trait DrawnTreeStock {
    /// Notes one finished drawn tree in the stock.
    fn note_ready(
        &self,
        tree: PathBuf,
    );
}

/// What:
///  One draw,
/// from the facts of the repository the request names,
/// with the trees nothing renewed swept beside it.
/// Why:
///   The facts are read here rather than in the request,
///  because a request carries what a landing needs and not what a creation does;
///  a fact this derivation gets wrong makes a tree the commit refuses and hands back,
///  never a wrong commit.
///  The sweep runs here because a draft of a tree is the service's own work,
///  and an idle repository whose trees nobody collected is exactly what it is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drawOne({ context, commonDir, gitDir, repository, stock })
/// ```
pub(super) fn draw_one(
    context: &GitContext,
    common_dir: &Path,
    git_dir: &Path,
    repository: &Path,
    stock: &impl DrawnTreeStock,
) -> Result<(), GitFailure> {
    let template: ShadowTemplate = crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_pool_fill::template_of(context, common_dir, git_dir, repository)?;
    let _swept: Vec<PathBuf> = sweep_drawn(common_dir, SystemTime::now());
    // A pool with no member yet is the fill's work, and this thread does that work too: a draw that found the pool empty
    //  at the moment the landing started its fill drew nothing, which is every commit after the first on a repository
    //  whose commits each take the one member the pool holds.
    if members(pool_root_for(common_dir, git_dir).as_path()).is_empty() {
        let _made: Option<PathBuf> = crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::fill(context, &template)?;
    }
    // A pool that stays empty (a reftable repository, a worktree that keeps its own info, a refused fill) is no reason to
    //  say anything: the next landing draws again, and the commit that asked took its own path.
    let Some(tree) = draw(context, &template)? else {
        return Ok(());
    };
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
        "shadowDrawn",
        format!("drew {} ahead of a commit", tree.display()).as_str(),
    );
    stock.note_ready(tree);
    return Ok(());
}
