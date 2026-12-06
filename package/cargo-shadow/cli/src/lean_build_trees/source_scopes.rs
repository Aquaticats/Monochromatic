//! What:
//! Where a tree's sources can lie:
//! the build base every tree is under,
//! and the path fragments of the registry,
//! the git checkouts and the toolchains.
//! Why:
//! A prerequisite under the build base names a file a build wrote into some tree,
//! never a workspace source,
//! and a tree copied from another tree lists its origin's `OUT_DIR` files as prerequisites.
//! A lead read from one made a live copy look abandoned the moment the origin or that one file went
//! (Medium 1 of the alpha.20 read).
//! The registry fragments come from the `CARGO_HOME` the run was given,
//! because a cargo home spelled otherwise than `~/.cargo` was read as sources
//! (Low 5 of the same read).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SourceScopes = { base: string; notAWorkspace: string[] };
//! export const sourceScopes = (base: string, cargoHome: string): SourceScopes => ({ base, notAWorkspace: [`${cargoHome}/registry/`, `${cargoHome}/git/`, ...NOT_A_WORKSPACE] });
//! ```

/// The owners of the base and of the paths asked about it.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Path fragments of sources that are not a workspace,
/// beside the two that come from the `CARGO_HOME` of the run.
/// Why:
/// A registry source is a lead to a directory Cargo's own garbage collection deletes,
/// and a toolchain is no workspace at all,
/// so neither may decide whether a tree is abandoned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_A_WORKSPACE = ['/.cargo/registry/', '/.cargo/git/', '/rustlib/', '/.rustup/', '/toolchains/'];
/// ```
const NOT_A_WORKSPACE: [&str; 5] = [
    "/.cargo/registry/",
    "/.cargo/git/",
    "/rustlib/",
    "/.rustup/",
    "/toolchains/",
];

/// What:
/// `pub struct SourceScopes` is where a tree's sources can lie:
/// the build base every tree is under,
/// and the path fragments of the registry,
/// the git checkouts and the toolchains.
/// Why:
/// A prerequisite under the build base names a file a build wrote into some tree,
/// never a workspace source,
/// and a tree copied from another tree lists its origin's `OUT_DIR` files as prerequisites:
/// a lead read from one made a live copy look abandoned the moment the origin or that file went
/// (Medium 1 of the alpha.20 read).
/// The registry fragments come from the `CARGO_HOME` the run was given,
/// because a cargo home spelled otherwise than `~/.cargo` was read as sources
/// (Low 5 of the same read).
pub struct SourceScopes {
    /// The build base as the configuration spells it,
    /// and as the file system spells it when that is another string.
    /// Why both:
    /// a base reached through a symbolic link,
    /// or a cargo home spelled two ways,
    /// is one directory with two names,
    /// and a prerequisite under it spelled the other way was read as a workspace source
    /// (Low 1 of the alpha.21 read).
    bases: Vec<PathBuf>,
    /// The path fragments whose sources are not a workspace.
    not_a_workspace: Vec<String>,
}

/// The reader's answer to where a source lies.
impl SourceScopes {
    /// What:
    /// `pub fn new(base: &Path, cargo_home: &Path) -> SourceScopes` is the scopes of one pass over a base.
    /// Why:
    /// The base and the cargo home are read once and every judgement of the pass shares them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// export const sourceScopes = (base: string, cargoHome: string): SourceScopes => ({ base, notAWorkspace: [`${cargoHome}/registry/`, `${cargoHome}/git/`, ...NOT_A_WORKSPACE] });
    /// ```
    pub fn new(
        base: &Path,
        cargo_home: &Path,
    ) -> SourceScopes {
        // What: `format!("{}/registry/", cargo_home.display())` is the directory registry sources are under, with a slash on each
        // side so that a name that merely starts with those letters cannot match.
        // Why: A cargo home that is not `~/.cargo` puts them somewhere the fixed fragments below never match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fragments = [`${cargoHome}/registry/`, `${cargoHome}/git/`, ...NOT_A_WORKSPACE];
        // ```
        let mut fragments: Vec<String> = vec![
            format!("{}/registry/", cargo_home.display()),
            format!("{}/git/", cargo_home.display()),
        ];
        for fragment in NOT_A_WORKSPACE {
            // What: `fragments.iter().any(|known| known == fragment)` asks whether the cargo home already spelled this fragment.
            // Why: A run whose cargo home is `~/.cargo` would otherwise hold the same fragment twice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!fragments.includes(fragment)) fragments.push(fragment);
            // ```
            if !fragments.iter().any(|known| {
                return known == fragment;
            }) {
                fragments.push(String::from(fragment));
            }
        }
        // What: `fs::canonicalize(base)` is the base with every link on its way resolved.
        // Why: the configuration names the base one way and a compiler records the other, and the exclusion between build outputs and
        // workspace sources has to hold whichever of the two a prerequisite names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bases = [base];
        // try { const real = realpathSync(base); if (real !== base) bases.push(real); } catch {}
        // ```
        let mut bases: Vec<PathBuf> = vec![base.to_path_buf()];
        if let Ok(real) = fs::canonicalize(base)
            && real != base
        {
            bases.push(real);
        }
        return SourceScopes {
            bases,
            not_a_workspace: fragments,
        };
    }

    /// Where the build base is,
    /// as the configuration spells it.
    pub fn base(&self) -> &Path {
        return &self.bases[0];
    }

    /// What:
    /// `fn names_a_workspace_source(&self, path: &Path) -> bool` says whether a prerequisite names a source a tree could have
    /// been built for,
    /// which is a path outside the build base,
    /// the registry and the toolchains.
    /// Why:
    /// A path under the build base is a build output,
    /// so it says nothing about a workspace and may never decide that a tree is abandoned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const namesAWorkspaceSource = (scopes: SourceScopes, path: string): boolean => !(path === scopes.base || path.startsWith(`${scopes.base}/`)) && !scopes.notAWorkspace.some((f) => path.includes(f));
    /// ```
    pub(super) fn names_a_workspace_source(
        &self,
        path: &Path,
    ) -> bool {
        // What: `self.bases.iter().any(|base| path.starts_with(base))` compares whole path components against every spelling of the
        // base, so `/x/build-other` does not start with `/x/build` and a prerequisite under the base's real name is under the base.
        // Why: A fragment match would read a sibling directory of the base as the base itself, and one spelling only read a build
        // output named by the other as a workspace source (Low 1 of the alpha.21 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (scopes.bases.some((base) => path === base || path.startsWith(`${base}/`))) return false;
        // ```
        if self.bases.iter().any(|base| {
            return path.starts_with(base);
        }) {
            return false;
        }
        let text: String = path.display().to_string();
        for fragment in &self.not_a_workspace {
            // What: `text.contains(fragment)` asks whether the fragment appears anywhere in the path, which is how the fixed
            // fragments have always been read.
            // Why: A registry source is named by a path whose middle holds the fragment, whatever the tree root is.
            // What it costs: a workspace under a directory whose own name holds one of the fragments (`/home/user/toolchains/x`)
            // names no lead, so its tree is one nothing identifies and waits the longer period.
            // That errs toward keeping, and it is the reading the fragments have always had
            // (Low 11 of the alpha.21 read).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (text.includes(fragment)) return false;
            // ```
            if text.contains(fragment.as_str()) {
                return false;
            }
        }
        return true;
    }
}
