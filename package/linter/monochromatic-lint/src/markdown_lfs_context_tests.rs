//! What:
//!  Repository discovery and per-file target resolution in disposable repositories.
//! Why:
//!  Root discovery,
//!  exclusion and target kinds are frozen by `package/cli/markdown-lint/src/lfs-image-context.unit.test.ts`;
//!  the added cases cover traversal out of the repository,
//!  pointers,
//!  caching and unreadable inputs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe(prepareLfsImageContext.name, () => { /* lfs, plain, missing, unreferenced */ });
//! ```

/// Import the operations under test and their collaborators.
use super::{
    LfsImageContext,
    LfsImageRepo,
    LfsImageTarget,
    discover_lfs_image_repo,
    find_lfs_repo_root,
    is_excluded,
    prepare_lfs_image_context,
};
use crate::markdown_lfs_patterns::{
    PathPatterns,
    lfs_tracked_patterns,
};
use crate::markdown_rule_settings::DEFAULT_MAX_IMAGE_BYTES;
use crate::markdown_source::MarkdownSource;
use crate::test_fs::Fixture;
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::Mutex;

/// Bytes of the tracked image fixture and their independently measured SHA-256.
const IMAGE_BYTES: &[u8] = b"image bytes";
/// Measured with coreutils `sha256sum`.
const IMAGE_OID: &str = "de7030234493a8bea844dbe1d8676e68a2c1a4b014c721f0425a22b6df66faec";
/// Object base the fixture repository uses.
const BASE: &str = "https://lfs.example";

/// Write the incumbent fixture tree:
///  tracked image,
///  plain file,
///  and a nested Markdown file.
fn write_tree(root: &Path) {
    std::fs::create_dir_all(root).expect("the tree's top");
    std::fs::write(
        root.join(".gitattributes"),
        "*.png filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("attributes");
    std::fs::create_dir_all(root.join("pkg/asset")).expect("asset directory");
    std::fs::write(root.join("pkg/asset/shot.png"), IMAGE_BYTES).expect("tracked image");
    std::fs::write(root.join("pkg/asset/plain.svg"), "<svg/>").expect("plain image");
    std::fs::write(root.join("pkg/README.md"), "![shot](asset/shot.png)\n").expect("document");
}

/// Build repository facts directly,
///  independent of endpoint normalization.
fn repository(root: &Path) -> LfsImageRepo {
    let text: String =
        std::fs::read_to_string(root.join(".gitattributes")).expect("fixture attributes");
    let patterns: Vec<String> = lfs_tracked_patterns(text.as_str());
    return LfsImageRepo {
        repo_root: root.to_path_buf(),
        object_base: String::from(BASE),
        tracked: PathPatterns::new(patterns.as_slice()).expect("patterns compile"),
        resolved: Mutex::new(BTreeMap::<(String, u64), LfsImageTarget>::new()),
    };
}

/// Parse one Markdown fixture.
fn document(source: &str) -> MarkdownSource {
    return MarkdownSource::new(String::from("README.md"), String::from(source), false)
        .expect("fixture parses");
}

/// The nearest `.lfsconfig` file wins;
///  a directory with that name is skipped;
///  absence finds nothing.
#[test]
fn the_nearest_regular_configuration_file_marks_the_root() {
    let fixture: Fixture = Fixture::new();
    let root: &Path = fixture.path.as_path();
    std::fs::create_dir_all(root.join("r/sub/deep")).expect("nested directories");
    std::fs::create_dir_all(root.join("r/pkg/.lfsconfig")).expect("directory named like the file");
    assert_eq!(
        find_lfs_repo_root(&root.join("r/sub/deep")).expect("search"),
        None
    );
    std::fs::write(root.join("r/.lfsconfig"), "").expect("outer configuration");
    assert_eq!(
        find_lfs_repo_root(&root.join("r/sub/deep")).expect("search"),
        Some(root.join("r"))
    );
    assert_eq!(
        find_lfs_repo_root(&root.join("r/pkg")).expect("search"),
        Some(root.join("r"))
    );
    assert_eq!(
        find_lfs_repo_root(&root.join("r")).expect("search"),
        Some(root.join("r"))
    );
    std::fs::write(root.join("r/sub/.lfsconfig"), "").expect("nearer configuration");
    assert_eq!(
        find_lfs_repo_root(&root.join("r/sub/deep")).expect("search"),
        Some(root.join("r/sub"))
    );
    // A start directory that does not exist yet still finds its nearest existing ancestor's file.
    assert_eq!(
        find_lfs_repo_root(&root.join("r/sub/absent/deeper")).expect("search"),
        Some(root.join("r/sub"))
    );
    // A start path below a regular file cannot hold a configuration. The operating system answers
    // "not a directory" there, not "not found", and the search walks past it instead of failing.
    std::fs::write(root.join("r/sub/blocker"), "").expect("regular file");
    assert_eq!(
        find_lfs_repo_root(&root.join("r/sub/blocker/deeper")).expect("search past a file"),
        Some(root.join("r/sub"))
    );
}

/// What:
///  A linked worktree never inherits the endpoint and tracked patterns of the checkout that encloses it.
/// Why:
///  Git gives a file in the nested worktree no filter at all,
///  and the nested checkout may belong to another repository entirely;
///  rewriting its Markdown with the parent's endpoint and attributes writes a URL that
///  names another checkout's server and path.
///  The boundary is the nested checkout's own top,
///  which `git worktree add` marks with a `.git` file instead of a `.git` directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await git(['worktree', 'add', '--detach', 'nested', 'HEAD']); expect(findLfsRepoRoot(nestedPkg)).toBeUndefined();
/// ```
#[test]
fn a_linked_worktree_does_not_inherit_the_enclosing_checkout() {
    let fixture: Fixture = Fixture::new();
    let checkout: PathBuf = fixture.path.join("parent");
    // The enclosing checkout: its own repository marker, an endpoint and tracked patterns at its top.
    std::fs::create_dir_all(checkout.join(".git")).expect("the enclosing repository's marker");
    std::fs::write(
        checkout.join(".lfsconfig"),
        "[lfs]\n\turl = https://lfs.example.invalid/org/repo\n",
    )
    .expect("the enclosing endpoint");
    std::fs::write(checkout.join("base.txt"), "base\n").expect("a committed file");
    write_tree(checkout.as_path());
    // The nested checkout is a linked worktree: `git worktree add` writes `.git` as a file naming the
    // metadata directory of that worktree.
    std::fs::create_dir(checkout.join("nested")).expect("the nested checkout");
    std::fs::write(
        checkout.join("nested/.git"),
        "gitdir: /elsewhere/parent/.git/worktrees/nested\n",
    )
    .expect("the linked worktree's marker");
    write_tree(&checkout.join("nested"));
    assert_eq!(
        find_lfs_repo_root(&checkout.join("nested/pkg")).expect("search"),
        None,
        "a different checkout's endpoint must not govern this candidate"
    );
    assert!(
        discover_lfs_image_repo(&checkout.join("nested"))
            .expect("discovery")
            .is_none(),
        "the rule is inert in a checkout that declares no endpoint"
    );
    // Positive controls: the enclosing checkout still finds its own endpoint, and a directory below the
    // worktree's top still reaches that top.
    assert_eq!(
        find_lfs_repo_root(&checkout.join("pkg")).expect("search"),
        Some(checkout.clone())
    );
    assert_eq!(
        find_lfs_repo_root(&checkout.join("nested/pkg/asset")).expect("search"),
        None
    );
    // A repository whose top holds no endpoint stops there too, instead of reaching a home-directory file.
    std::fs::remove_file(checkout.join(".lfsconfig")).expect("no endpoint at the top");
    assert_eq!(
        find_lfs_repo_root(&checkout.join("pkg")).expect("search"),
        None
    );
}

/// What:
///  Every HTML image attribute the rule rewrites is resolved before the rule runs.
/// Why:
///  The rule decides a fix from this context and never reads the disk,
///  so a destination the preparation did not resolve reads as missing there
///  and a broken `src` or `srcset` URL stays broken on GitHub.
///  The three attribute forms a picture is written with are the ones checked:
///  an `img`'s `src`,
///  an `img`'s `srcset`,
///  and a `source`'s `srcset`,
///  whose candidates are one destination each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // prepareLfsImageContext({ repo, filePath, document: '<img src=...><source srcset="..., ...">' }).targets
/// ```
#[test]
fn html_destinations_are_resolved_before_the_rule_runs() {
    let fixture: Fixture = Fixture::new();
    write_tree(&fixture.path);
    let repo: LfsImageRepo = repository(&fixture.path);
    let file: PathBuf = fixture.path.join("pkg/README.md");
    // What: one picture whose three destinations are a tracked image, a plain file and a missing one.
    // Why: the tracked one proves a rewrite can happen, and the other two prove nothing is invented.
    let source: &str = "<picture>\n  <source srcset=\"asset/shot.png 1x, asset/plain.svg 2x\">\n  <img src=\"asset/gone.png\" srcset=\"asset/shot.png\">\n</picture>\n";
    let context: LfsImageContext =
        prepare_lfs_image_context(&repo, &file, &document(source), DEFAULT_MAX_IMAGE_BYTES)
            .expect("context");
    assert_eq!(
        context.resolve_target("pkg/asset/shot.png"),
        LfsImageTarget::Lfs {
            oid: String::from(IMAGE_OID)
        }
    );
    assert_eq!(
        context.resolve_target("pkg/asset/plain.svg"),
        LfsImageTarget::Plain
    );
    assert_eq!(
        context.resolve_target("pkg/asset/gone.png"),
        LfsImageTarget::Missing
    );
    // The missing file is still a prepared entry: the preparation read it and answered "missing",
    // rather than never having seen the destination at all.
    assert_eq!(context.targets.len(), 3);
}

/// Without a configuration,
///  or with one that declares no endpoint,
///  the rule has no repository.
#[test]
fn a_repository_needs_a_declared_endpoint() {
    let fixture: Fixture = Fixture::new();
    assert!(
        discover_lfs_image_repo(&fixture.path)
            .expect("no configuration")
            .is_none()
    );
    std::fs::write(fixture.path.join(".lfsconfig"), "[core]\n\tx = 1\n").expect("configuration");
    assert!(
        discover_lfs_image_repo(&fixture.path)
            .expect("no endpoint")
            .is_none()
    );
}

/// Discovery from a nested directory finds the root,
///  the credential-free base and the tracked patterns.
#[test]
fn discovery_reads_the_base_and_tracked_patterns_from_the_root() {
    let fixture: Fixture = Fixture::new();
    write_tree(&fixture.path);
    std::fs::write(
        fixture.path.join(".lfsconfig"),
        "[lfs]\n\turl = https://lfs:token@lfs.example\n",
    )
    .expect("configuration");
    let found: LfsImageRepo = discover_lfs_image_repo(&fixture.path.join("pkg/asset/../asset"))
        .expect("discovery")
        .expect("repository");
    assert_eq!(found.repo_root, fixture.path);
    assert_eq!(found.object_base, BASE);
    assert_eq!(
        found
            .resolve_target("pkg/asset/shot.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("tracked"),
        LfsImageTarget::Lfs {
            oid: String::from(IMAGE_OID)
        }
    );
    assert_eq!(
        found
            .resolve_target("pkg/README.md", DEFAULT_MAX_IMAGE_BYTES)
            .expect("plain"),
        LfsImageTarget::Plain
    );
    // An endpoint outside the supported form fails discovery instead of leaving the rule inert.
    std::fs::write(
        fixture.path.join(".lfsconfig"),
        "[lfs]\n\turl = ssh://git@lfs.example/x\n",
    )
    .expect("unsupported endpoint");
    let error = discover_lfs_image_repo(&fixture.path).expect_err("unsupported scheme");
    assert!(
        error.message.contains("https://host/path"),
        "{}",
        error.message
    );
    // Attributes that cannot compile fail discovery and name their file.
    std::fs::write(
        fixture.path.join(".lfsconfig"),
        "[lfs]\n\turl = https://lfs.example\n",
    )
    .expect("supported endpoint");
    std::fs::write(fixture.path.join(".gitattributes"), "a\\ filter=lfs\n")
        .expect("attributes with a trailing escape");
    let invalid = discover_lfs_image_repo(&fixture.path).expect_err("pattern");
    assert!(
        invalid.message.contains(".gitattributes"),
        "{}",
        invalid.message
    );
}

/// Exclusion patterns are relative to the repository root and never reach files outside it.
#[test]
fn exclusion_is_relative_to_the_repository_root() {
    let fixture: Fixture = Fixture::new();
    let root: &Path = fixture.path.as_path();
    let file: PathPatterns =
        PathPatterns::new(&[String::from("pkg/README.md")]).expect("pattern compiles");
    assert!(is_excluded(root, &root.join("pkg/README.md"), &file));
    assert!(is_excluded(root, &root.join("pkg/./x/../README.md"), &file));
    assert!(!is_excluded(root, &root.join("other.md"), &file));
    assert!(!is_excluded(root, Path::new("/elsewhere/README.md"), &file));
    let directory: PathPatterns =
        PathPatterns::new(&[String::from("pkg/")]).expect("pattern compiles");
    assert!(is_excluded(root, &root.join("pkg/README.md"), &directory));
    assert!(!is_excluded(root, &root.join("README.md"), &directory));
    let none: PathPatterns = PathPatterns::new(&[]).expect("empty list compiles");
    assert!(!is_excluded(root, &root.join("pkg/README.md"), &none));
}

/// Tracked,
///  plain,
///  missing,
///  directory and unreferenced paths resolve to their kinds.
#[test]
fn targets_resolve_to_lfs_plain_and_missing() {
    let fixture: Fixture = Fixture::new();
    write_tree(&fixture.path);
    let repo: LfsImageRepo = repository(&fixture.path);
    let file: PathBuf = fixture.path.join("pkg/README.md");
    let context: LfsImageContext = prepare_lfs_image_context(
        &repo,
        &file,
        &document(
            "![a](asset/shot.png)\n![b](asset/plain.svg)\n![c](asset/gone.png)\n![d](asset)\n",
        ),
        DEFAULT_MAX_IMAGE_BYTES,
    )
    .expect("context");
    assert_eq!(context.file_path, file);
    assert_eq!(context.repo_root, fixture.path);
    assert_eq!(context.object_base, BASE);
    assert_eq!(
        context.resolve_target("pkg/asset/shot.png"),
        LfsImageTarget::Lfs {
            oid: String::from(IMAGE_OID)
        }
    );
    assert_eq!(
        context.resolve_target("pkg/asset/plain.svg"),
        LfsImageTarget::Plain
    );
    assert_eq!(
        context.resolve_target("pkg/asset/gone.png"),
        LfsImageTarget::Missing
    );
    assert_eq!(context.resolve_target("pkg/asset"), LfsImageTarget::Missing);
    assert_eq!(
        context.resolve_target("never/referenced.png"),
        LfsImageTarget::Missing
    );
    assert_eq!(context.targets.len(), 4);
    // A trailing separator or dot segment still names the tracked file, as the incumbent's `path.resolve` does.
    // A fresh repository has an empty cache, so each spelling is read from disk.
    for spelled in ["pkg/asset/shot.png/", "pkg/./asset/shot.png/."] {
        let fresh: LfsImageRepo = repository(&fixture.path);
        assert_eq!(
            fresh
                .resolve_target(spelled, DEFAULT_MAX_IMAGE_BYTES)
                .expect("resolved from disk"),
            LfsImageTarget::Lfs {
                oid: String::from(IMAGE_OID)
            },
            "{spelled}"
        );
    }
}

/// Relative destinations,
///  object URLs and image definitions are all candidates;
///  external images are not.
#[test]
fn candidates_come_from_images_and_definitions() {
    let fixture: Fixture = Fixture::new();
    write_tree(&fixture.path);
    let repo: LfsImageRepo = repository(&fixture.path);
    let source: String = format!(
        "![a](asset/a.png)\n![b]({BASE}/{IMAGE_OID}/pkg/asset/shot.png)\n![c](https://x.example/c.png)\n![d][def]\n\n[def]: ../other/d.png\n"
    );
    let context: LfsImageContext = prepare_lfs_image_context(
        &repo,
        &fixture.path.join("pkg/README.md"),
        &document(source.as_str()),
        DEFAULT_MAX_IMAGE_BYTES,
    )
    .expect("context");
    let keys: Vec<&String> = context.targets.keys().collect::<Vec<&String>>();
    assert_eq!(
        keys,
        ["other/d.png", "pkg/asset/a.png", "pkg/asset/shot.png"]
    );
    assert_eq!(
        context.resolve_target("pkg/asset/shot.png"),
        LfsImageTarget::Lfs {
            oid: String::from(IMAGE_OID)
        }
    );
}

/// Run Git in a fixture repository and require success.
fn git(
    root: &Path,
    arguments: &[&str],
) {
    let status: std::process::ExitStatus = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
        ])
        .args(arguments)
        .stdout(std::process::Stdio::null())
        .status()
        .expect("git starts");
    assert!(status.success(), "git {arguments:?} succeeds");
}

/// A tracked file that a sparse checkout leaves out is still in the repository:
///  its pointer in the index names the object,
///  and a path Git does not track stays missing.
#[test]
fn a_file_left_out_by_a_sparse_checkout_is_read_from_the_index() {
    let fixture: Fixture = Fixture::new();
    let root: PathBuf = fixture.path.join("repo");
    write_tree(&root);
    let declared: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
    std::fs::write(
        root.join("pkg/asset/shot.png"),
        format!("version https://git-lfs.github.com/spec/v1\noid sha256:{declared}\nsize 11\n"),
    )
    .expect("pointer");
    git(&root, &["init", "--quiet"]);
    git(
        &root,
        &["add", "--", "pkg/asset/shot.png", "pkg/asset/plain.svg"],
    );
    git(
        &root,
        &[
            "commit",
            "--quiet",
            "--message",
            "fixture",
            "--",
            "pkg/asset/shot.png",
            "pkg/asset/plain.svg",
        ],
    );
    git(
        &root,
        &["sparse-checkout", "set", "--no-cone", "/*", "!/pkg/asset/"],
    );
    assert!(!root.join("pkg/asset/shot.png").exists());
    let repo: LfsImageRepo = repository(&root);
    assert_eq!(
        repo.resolve_target("pkg/asset/shot.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("left-out image"),
        LfsImageTarget::Lfs {
            oid: String::from(declared)
        }
    );
    assert_eq!(
        repo.resolve_target("pkg/asset/plain.svg", DEFAULT_MAX_IMAGE_BYTES)
            .expect("left-out plain file"),
        LfsImageTarget::Plain
    );
    assert_eq!(
        repo.resolve_target("pkg/asset/gone.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("untracked path"),
        LfsImageTarget::Missing
    );
}

/// A checked-out pointer yields its declared id,
///  and an object path leaving the repository is never read.
#[test]
fn pointers_are_read_and_traversal_stays_inside_the_repository() {
    let fixture: Fixture = Fixture::new();
    let root: PathBuf = fixture.path.join("repo");
    std::fs::create_dir(&root).expect("repository root");
    write_tree(&root);
    let declared: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    std::fs::write(
        root.join("pkg/asset/pointer.png"),
        format!("version https://git-lfs.github.com/spec/v1\noid sha256:{declared}\nsize 12\n"),
    )
    .expect("pointer");
    // A tracked-looking file beside the repository must stay unread.
    std::fs::write(fixture.path.join("outside.png"), IMAGE_BYTES).expect("outside file");
    let repo: LfsImageRepo = repository(&root);
    assert_eq!(
        repo.resolve_target("pkg/asset/pointer.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("pointer"),
        LfsImageTarget::Lfs {
            oid: String::from(declared)
        }
    );
    assert_eq!(
        repo.resolve_target("../outside.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("escape"),
        LfsImageTarget::Missing
    );
    assert_eq!(
        repo.resolve_target("pkg/../../outside.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("nested escape"),
        LfsImageTarget::Missing
    );
    assert_eq!(
        repo.resolve_target("", DEFAULT_MAX_IMAGE_BYTES)
            .expect("root itself"),
        LfsImageTarget::Missing
    );
    // Redundant segments name the same file as their normalized form.
    assert_eq!(
        repo.resolve_target("pkg/./asset//../asset/shot.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("normalized"),
        LfsImageTarget::Lfs {
            oid: String::from(IMAGE_OID)
        }
    );
    // A path through a regular file does not exist.
    assert_eq!(
        repo.resolve_target("pkg/README.md/shot.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("through a file"),
        LfsImageTarget::Missing
    );
}

/// A bound a caller passes is one it may pass anything for,
///  so the byte read starts one past it without overflowing on the largest value.
#[test]
fn the_largest_bound_a_caller_can_pass_still_reads_the_image() {
    let fixture: Fixture = Fixture::new();
    write_tree(&fixture.path);
    let repo: LfsImageRepo = repository(&fixture.path);
    assert_eq!(
        repo.resolve_target("pkg/asset/shot.png", u64::MAX)
            .expect("a bound of the largest value accepts every file"),
        LfsImageTarget::Lfs {
            oid: String::from(IMAGE_OID)
        }
    );
}

/// A resolved target is reused for the run even when the file changes afterwards.
#[test]
fn resolved_targets_are_cached_per_repository() {
    let fixture: Fixture = Fixture::new();
    write_tree(&fixture.path);
    let repo: LfsImageRepo = repository(&fixture.path);
    let first: LfsImageTarget = repo
        .resolve_target("pkg/asset/shot.png", DEFAULT_MAX_IMAGE_BYTES)
        .expect("first read");
    std::fs::write(fixture.path.join("pkg/asset/shot.png"), b"changed").expect("rewrite");
    assert_eq!(
        repo.resolve_target("pkg/asset/shot.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("cached"),
        first
    );
    assert_eq!(
        repo.resolve_target("pkg/./asset/shot.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("cached by normalized path"),
        first
    );
    // A fresh repository value reads the new bytes.
    let fresh: LfsImageRepo = repository(&fixture.path);
    assert_ne!(
        fresh
            .resolve_target("pkg/asset/shot.png", DEFAULT_MAX_IMAGE_BYTES)
            .expect("fresh read"),
        first
    );
}

/// A target read under one bound is never reused under another:
///  the cache is keyed by the path and the bound it was read under,
///  so a looser file's answer cannot let a stricter file read an image over its own bound.
#[test]
fn a_cached_target_is_kept_apart_by_its_bound() {
    let fixture: Fixture = Fixture::new();
    write_tree(&fixture.path);
    let repo: LfsImageRepo = repository(&fixture.path);
    // What: the size the image's own bytes take.
    // Why: a bound of exactly that size reads the image, and one byte less refuses it.
    let size: u64 = IMAGE_BYTES.len() as u64;
    // A bound the image fits under caches its answer for this path.
    let read: LfsImageTarget = repo
        .resolve_target("pkg/asset/shot.png", size)
        .expect("the image fits the bound");
    assert!(matches!(read, LfsImageTarget::Lfs { .. }), "{read:?}");
    // The same path one byte under its size is over that bound, so the cached answer may not stand.
    let error = repo
        .resolve_target("pkg/asset/shot.png", size - 1)
        .expect_err("the cached answer was read under a wider bound");
    assert!(error.message.contains("shot.png"), "{}", error.message);
    assert!(
        error.message.contains("max-image-bytes"),
        "{}",
        error.message
    );
}

/// An image over the bound is refused rather than read into memory,
///  and the refusal names the file and says how to change the bound.
#[test]
fn an_image_over_the_bound_is_refused() {
    let fixture: Fixture = Fixture::new();
    write_tree(fixture.path.as_path());
    let image: PathBuf = fixture.path.join("pkg/asset/huge.png");
    let file: std::fs::File = std::fs::File::create(&image).expect("fixture image");
    file.set_len(DEFAULT_MAX_IMAGE_BYTES + 1)
        .expect("sparse image one byte over the bound");
    let repo: LfsImageRepo = repository(fixture.path.as_path());
    let error = repo
        .resolve_target("pkg/asset/huge.png", DEFAULT_MAX_IMAGE_BYTES)
        .expect_err("an image over the bound is refused");
    assert!(error.message.contains("huge.png"), "{}", error.message);
    assert!(
        error.message.contains("max-image-bytes"),
        "{}",
        error.message
    );
}
