//! Unit tests of every resolver.
//! Each is asked about one origin with only the request in hand
//! (no previous lock row exists in any of these tests),
//! against a table-driven fake network.

use serde_json::Value;

use super::fakes::{
    FakeHttp,
    Rig,
};
use super::hash::sha256_hex;
use super::model::{
    Artifact,
    Declaration,
    LockedTool,
    Request,
};
use super::update_android_conda::{
    cmdline_packages,
    resolve_android,
    resolve_conda,
};
use super::update_github::{
    RELEASE_SEARCH_PAGES,
    RELEASES_PER_PAGE,
    asset_digest,
    release_by_tag,
    resolve_github,
    resolve_github_with_its_warnings,
};
use super::update_github_assets::pick_asset;
use super::update_go_zig::{
    resolve_go_module,
    resolve_go_runtime,
    resolve_zig,
};
use super::update_java_aws::{
    resolve_aws,
    resolve_java,
    resolve_session_manager_plugin,
};
use super::update_registry::{
    registry_path_name,
    resolve_crate,
    resolve_npm,
    resolve_pypi,
};
use super::update_resolve::{
    LINUX_PLATFORMS,
    PLATFORMS,
    Resolution,
    ResolveError,
    resolve_tool,
};
use super::update_rust_node::{
    parse_shasums,
    resolve_node,
    resolve_rust,
    resolve_rustup,
};

/// The platform ids of a resolution's rows.
fn platforms(rows: &[(String, Artifact)]) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for (platform, _) in rows {
        found.push(platform.as_str());
    }
    return found;
}

/// The row of one platform.
fn row<'a>(
    rows: &'a [(String, Artifact)],
    platform: &str,
) -> &'a Artifact {
    for (candidate, artifact) in rows {
        if candidate == platform {
            return artifact;
        }
    }
    panic!("no row for {platform} in {:?}", platforms(rows));
}

/// A declaration for `github:` tests,
/// with an optional `asset` hint.
fn github_declaration(
    rig: &mut Rig,
    hint: Option<&str>,
) -> Declaration {
    rig.lock.tools[2].declaration.options.asset = hint.map(str::to_string);
    return rig.tool("pnpm").declaration;
}

/// A GitHub release JSON with these asset names;
/// every asset's digest is the SHA-256 of its own name.
fn release_json(
    tag: &str,
    names: &[&str],
) -> String {
    return format!(
        "{{\"tag_name\": \"{tag}\", \"assets\": [{}]}}",
        assets_json(tag, names)
    );
}

/// What:
/// The `assets` array of a release object whose downloads sit under `tag`,
/// each asset's digest being the SHA-256 of its own name.
/// Why:
/// Two release shapes are built from the same asset text:
/// the release objects a resolver is answered with,
/// through `release_json`,
/// and the entries of a release list,
/// which also spell the two flags the fallback skips on,
/// through `a_listed_release`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const assetsJson = (tag: string, names: string[]): string => names.map((name) => `{"name": "${name}", "browser_download_url": "...", "digest": "sha256:${sha256Hex(name)}"}`).join(', ');
/// ```
fn assets_json(
    tag: &str,
    names: &[&str],
) -> String {
    let mut assets: Vec<String> = Vec::new();
    for name in names {
        assets.push(format!(
            "{{\"name\": \"{name}\", \"browser_download_url\": \"https://github.com/o/r/releases/download/{tag}/{name}\", \"digest\": \"sha256:{}\"}}",
            sha256_hex(name.as_bytes())
        ));
    }
    return assets.join(", ");
}

/// What:
/// One entry of a repository's release list:
/// its tag,
/// its `draft` and `prerelease` flags,
/// and the asset names it carries.
/// Why:
/// The fallback for a newest release with no file walks the release list and has to skip a draft and a prerelease,
/// which `release_json` cannot spell;
/// a release published before its binaries is the same release object with an empty asset list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aListedRelease = (tag: string, draft: boolean, prerelease: boolean, names: string[]) => ({ tag_name: tag, draft, prerelease, assets: [] });
/// ```
fn a_listed_release(
    tag: &str,
    draft: bool,
    prerelease: bool,
    names: &[&str],
) -> String {
    return format!(
        "{{\"tag_name\": \"{tag}\", \"draft\": {draft}, \"prerelease\": {prerelease}, \"assets\": [{}]}}",
        assets_json(tag, names)
    );
}

/// The URL of one page of the release list a fallback reads.
fn the_release_list_url(page: u32) -> String {
    return format!(
        "https://api.github.com/repos/o/r/releases?per_page={RELEASES_PER_PAGE}&page={page}"
    );
}

//region registries

/// Exercise the same compiled star pattern the selector and asset chooser share.
fn glob_matches(
    pattern: &str,
    candidate: &str,
) -> bool {
    return super::util::star_pattern(pattern)
        .expect("valid pattern")
        .is_match(candidate);
}

#[test]
fn package_names_are_checked_before_they_reach_a_url() {
    assert_eq!(registry_path_name("wrangler").expect("fine"), "wrangler");
    assert_eq!(
        registry_path_name("@actions/languageserver").expect("scoped"),
        "@actions%2Flanguageserver"
    );
    for bad in ["", "a b", "a?x=1", "a#b", "../etc", "a\nb", "a%2Fb"] {
        assert!(registry_path_name(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn npm_is_asked_at_registry_npmjs_org_directly_for_a_dist_tag_and_an_exact_version_needs_no_lookup()
{
    let rig = Rig::new();
    rig.http.serve(
        "https://registry.npmjs.org/wrangler",
        b"{\"dist-tags\": {\"latest\": \"4.156.0\", \"next\": \"5.0.0-rc.1\"}}",
    );
    assert_eq!(
        resolve_npm(rig.context().http, "wrangler", None)
            .expect("resolved")
            .version,
        "4.156.0"
    );
    assert_eq!(
        resolve_npm(rig.context().http, "wrangler", Some("next"))
            .expect("resolved")
            .version,
        "5.0.0-rc.1"
    );
    assert_eq!(
        resolve_npm(rig.context().http, "wrangler", Some("3.0.0"))
            .expect("resolved")
            .version,
        "3.0.0"
    );
    assert_eq!(
        rig.http.requests().len(),
        2,
        "the exact version made no request"
    );
    assert!(rig.runner.calls().is_empty(), "no package manager is asked");
}

#[test]
fn a_scoped_npm_package_is_requested_with_an_escaped_slash() {
    let rig = Rig::new();
    rig.http.serve(
        "https://registry.npmjs.org/@cloudflare%2Fwrangler",
        b"{\"dist-tags\": {\"latest\": \"4.0.0\"}}",
    );
    assert_eq!(
        resolve_npm(rig.context().http, "@cloudflare/wrangler", None)
            .expect("resolved")
            .version,
        "4.0.0"
    );
}

#[test]
fn registry_failures_name_the_url_and_the_reason() {
    let rig = Rig::new();
    let missing =
        resolve_npm(rig.context().http, "wrangler", None).expect_err("the fake answers 404");
    assert_eq!(
        missing,
        ResolveError::Failed("https://registry.npmjs.org/wrangler: HTTP 404".to_string())
    );
    rig.http.serve(
        "https://registry.npmjs.org/wrangler",
        b"{\"dist-tags\": {}}",
    );
    let no_tag = resolve_npm(rig.context().http, "wrangler", None).expect_err("no tag");
    assert!(
        no_tag.message().contains("no latest dist-tag"),
        "{no_tag:?}"
    );
    rig.http
        .fail("https://pypi.org/pypi/slopo/json", "no route to host");
    let declaration = rig.tool("pipx:slopo").declaration;
    let down =
        resolve_pypi(rig.context().http, &declaration, "slopo", None).expect_err("network down");
    assert_eq!(
        down,
        ResolveError::Failed("https://pypi.org/pypi/slopo/json: no route to host".to_string())
    );
    rig.http.serve(
        "https://crates.io/api/v1/crates/fd-find",
        b"<html>maintenance</html>",
    );
    let html = resolve_crate(rig.context().http, "fd-find", None).expect_err("not JSON");
    assert!(
        html.message()
            .starts_with("https://crates.io/api/v1/crates/fd-find: the answer is not JSON"),
        "{html:?}"
    );
}

#[test]
fn pypi_and_crates_io_give_their_newest_version_and_exact_ranges_need_no_lookup() {
    let rig = Rig::new();
    rig.http.serve(
        "https://pypi.org/pypi/slopo/json",
        b"{\"info\": {\"version\": \"0.9.1\"}}",
    );
    rig.http.serve(
        "https://crates.io/api/v1/crates/fd-find",
        b"{\"crate\": {\"max_stable_version\": \"10.5.0\"}}",
    );
    let declaration = rig.tool("pipx:slopo").declaration;
    assert_eq!(
        resolve_pypi(rig.context().http, &declaration, "slopo", None)
            .expect("resolved")
            .version,
        "0.9.1"
    );
    assert_eq!(
        resolve_pypi(rig.context().http, &declaration, "slopo", Some("0.8.0"))
            .expect("resolved")
            .version,
        "0.8.0"
    );
    assert_eq!(
        resolve_crate(rig.context().http, "fd-find", None)
            .expect("resolved")
            .version,
        "10.5.0"
    );
    assert_eq!(
        resolve_crate(rig.context().http, "fd-find", Some("10.4.0"))
            .expect("resolved")
            .version,
        "10.4.0"
    );
    assert_eq!(rig.http.requests().len(), 2);
}

#[test]
fn a_wheel_bootstrap_records_the_wheel_url_and_hash_for_the_recorded_platforms() {
    let mut rig = Rig::new();
    rig.lock.tools[9].declaration.options.bootstrap = Some(super::model::Bootstrap {
        requires_tool: Some("uv".to_string()),
        distribution: "wheel".to_string(),
    });
    let wheel_hash = "ab".repeat(32);
    rig.http.serve(
        "https://pypi.org/pypi/slopo/8.2.0/json",
        format!(
            "{{\"urls\": [{{\"packagetype\": \"sdist\", \"url\": \"https://f/slopo.tar.gz\", \"digests\": {{\"sha256\": \"{0}\"}}}}, \
             {{\"packagetype\": \"bdist_wheel\", \"url\": \"https://files.pythonhosted.org/slopo-8.2.0-py3-none-any.whl\", \"digests\": {{\"sha256\": \"{wheel_hash}\"}}}}]}}",
            "cd".repeat(32)
        )
        .as_bytes(),
    );
    let declaration = rig.tool("pipx:slopo").declaration;
    let resolution =
        resolve_pypi(rig.context().http, &declaration, "slopo", Some("8.2.0")).expect("resolved");
    assert_eq!(resolution.version, "8.2.0");
    assert_eq!(platforms(&resolution.artifacts), PLATFORMS.to_vec());
    assert_eq!(row(&resolution.artifacts, "linux-x64").sha256, wheel_hash);
    assert_eq!(row(&resolution.artifacts, "macos-arm64").sha256, wheel_hash);
    rig.http.serve(
        "https://pypi.org/pypi/slopo/json",
        b"{\"info\": {\"version\": \"1.0.0\"}, \"urls\": []}",
    );
    let error =
        resolve_pypi(rig.context().http, &declaration, "slopo", None).expect_err("no wheel");
    assert!(
        error.message().contains("no pure-Python wheel"),
        "{error:?}"
    );
}

//endregion registries

//region rust and node

#[test]
fn the_nightly_channel_gives_a_dated_name_stable_gives_its_version_and_an_exact_name_needs_no_lookup()
 {
    let rig = Rig::new();
    rig.http.serve(
        "https://static.rust-lang.org/dist/channel-rust-nightly.toml",
        b"date = \"2026-11-02\"\n[pkg.rust]\nversion = \"1.103.0-nightly (abc)\"\n",
    );
    rig.http.serve(
        "https://static.rust-lang.org/dist/channel-rust-stable.toml",
        b"[pkg.cargo]\nversion = \"0.1\"\n[pkg.rust]\nversion = \"1.99.0 (abcdef 2026-10-01)\"\n",
    );
    assert_eq!(
        resolve_rust(&rig.context(), "nightly")
            .expect("resolved")
            .version,
        "nightly-2026-11-02"
    );
    assert_eq!(
        resolve_rust(&rig.context(), "stable")
            .expect("resolved")
            .version,
        "1.99.0"
    );
    assert_eq!(
        resolve_rust(&rig.context(), "nightly-2026-10-29")
            .expect("resolved")
            .version,
        "nightly-2026-10-29"
    );
    assert_eq!(rig.http.requests().len(), 2);
    rig.http.serve(
        "https://static.rust-lang.org/dist/channel-rust-beta.toml",
        b"[pkg.rust]\nversion = \"1.0\"\n",
    );
    assert!(resolve_rust(&rig.context(), "beta").is_ok());
    let dateless = Rig::new();
    dateless.http.serve(
        "https://static.rust-lang.org/dist/channel-rust-nightly.toml",
        b"[pkg.rust]\nversion = \"1.0.0\"\n",
    );
    assert!(
        resolve_rust(&dateless.context(), "nightly")
            .expect_err("no date")
            .message()
            .contains("carries no date")
    );
}

#[test]
fn shasums_files_are_read_line_by_line_and_malformed_lines_are_ignored() {
    let digest_a = "a".repeat(64);
    let digest_b = "b".repeat(64);
    let text = format!(
        "{digest_a}  node-v1-linux-x64.tar.gz\n{digest_b} *node-v1-win.zip\nnot a digest line\n{digest_a}node-glued.tgz\n\n"
    );
    let sums = parse_shasums(&text);
    assert_eq!(sums.len(), 2);
    assert_eq!(sums.get("node-v1-linux-x64.tar.gz"), Some(&digest_a));
    assert_eq!(sums.get("node-v1-win.zip"), Some(&digest_b));
}

/// What:
/// The URL the official Node.js host serves one release's `SHASUMS256.txt` from.
fn official_node_url(version: &str) -> String {
    return format!("https://nodejs.org/dist/v{version}/SHASUMS256.txt");
}

/// What:
/// The URL the unofficial Node.js host serves one release's `SHASUMS256.txt` from.
fn unofficial_node_url(version: &str) -> String {
    return format!(
        "https://unofficial-builds.nodejs.org/download/release/v{version}/SHASUMS256.txt"
    );
}

/// What:
/// The rows of the official host's `SHASUMS256.txt` for one release,
/// in the shape `parse_shasums` reads them:
/// both glibc archives and,
/// unless `keep_musl_x64` is false,
/// the official `x64` musl build.
/// Why:
/// The official host publishes an `x64` musl build of its own,
/// whose bytes are not the unofficial `x64` musl archive's
/// (`doc/troubleshooting/node-checksum-files-list-different-bytes-per-host.md`).
fn official_node_rows(
    version: &str,
    keep_musl_x64: bool,
) -> String {
    let mut text = String::new();
    for arch in ["x64", "arm64"] {
        text.push_str(&format!(
            "{}  node-v{version}-linux-{arch}.tar.gz\n",
            sha256_hex(format!("official-{arch}").as_bytes())
        ));
    }
    text.push_str(&format!(
        "{}  node-v{version}-darwin-arm64.tar.gz\n",
        sha256_hex(b"official-darwin-arm64")
    ));
    if keep_musl_x64 {
        text.push_str(&format!(
            "{}  node-v{version}-linux-x64-musl.tar.gz\n",
            sha256_hex(b"official-x64-musl")
        ));
    }
    return text;
}

/// What:
/// The rows of the unofficial host's `SHASUMS256.txt` for one release:
/// its `x64` musl build and,
/// unless `keep_musl_arm64` is false,
/// its `arm64` musl build,
/// each carrying a digest of its own.
/// Why:
/// The unofficial file lists the `x64` musl archive too,
/// with other bytes than the official file lists under that name,
/// so a row locked to the wrong publisher would never verify.
fn unofficial_node_rows(
    version: &str,
    keep_musl_arm64: bool,
) -> String {
    let mut text = String::new();
    for arch in ["x64", "arm64"] {
        if arch == "arm64" && !keep_musl_arm64 {
            continue;
        }
        text.push_str(&format!(
            "{}  node-v{version}-linux-{arch}-musl.tar.gz\n",
            sha256_hex(format!("musl-{arch}").as_bytes())
        ));
    }
    return text;
}

/// What:
/// One Node.js release as the two publishers serve it:
/// the official file lists the two glibc archives and its own musl `x64` build,
/// and the unofficial file lists both musl builds with digests of its own.
fn serve_node(
    http: &FakeHttp,
    version: &str,
) {
    http.serve(
        &official_node_url(version),
        official_node_rows(version, true).as_bytes(),
    );
    http.serve(
        &unofficial_node_url(version),
        unofficial_node_rows(version, true).as_bytes(),
    );
}

/// What:
/// The same release with the unofficial file's musl `arm64` row left out,
/// which is the state issue 6919's nights met.
fn serve_node_without_unofficial_musl_arm64(
    http: &FakeHttp,
    version: &str,
) {
    http.serve(
        &official_node_url(version),
        official_node_rows(version, true).as_bytes(),
    );
    http.serve(
        &unofficial_node_url(version),
        unofficial_node_rows(version, false).as_bytes(),
    );
}

#[test]
fn node_follows_the_latest_stable_release_and_builds_the_recorded_rows_from_the_version_alone() {
    let rig = Rig::new();
    rig.http.serve("https://nodejs.org/dist/index.json", b"[{\"version\": \"v27.0.0-rc.1\"}, {\"version\": \"v26.14.0\"}, {\"version\": \"v26.13.0\"}]");
    serve_node(&rig.http, "26.14.0");
    let resolution = resolve_node(&rig.context(), None).expect("resolved");
    assert_eq!(resolution.version, "26.14.0");
    assert_eq!(platforms(&resolution.artifacts), PLATFORMS.to_vec());
    assert_eq!(
        row(&resolution.artifacts, "linux-x64").url,
        "https://nodejs.org/dist/v26.14.0/node-v26.14.0-linux-x64.tar.gz"
    );
    assert_eq!(
        row(&resolution.artifacts, "macos-arm64").url,
        "https://nodejs.org/dist/v26.14.0/node-v26.14.0-darwin-arm64.tar.gz"
    );
    assert_eq!(
        row(&resolution.artifacts, "macos-arm64").sha256,
        sha256_hex(b"official-darwin-arm64")
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-x64").sha256,
        sha256_hex(b"official-x64")
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-arm64-musl").url,
        "https://unofficial-builds.nodejs.org/download/release/v26.14.0/node-v26.14.0-linux-arm64-musl.tar.gz"
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-arm64-musl").sha256,
        sha256_hex(b"musl-arm64")
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-x64-musl").url,
        "https://nodejs.org/dist/v26.14.0/node-v26.14.0-linux-x64-musl.tar.gz"
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-x64-musl").sha256,
        sha256_hex(b"official-x64-musl"),
        "this platform's publisher is the official host, whose file lists other bytes than the unofficial one"
    );
}

/// What:
/// The `linux-x64-musl` row takes both its URL and its digest from `nodejs.org/dist`,
/// even though `unofficial-builds.nodejs.org` lists other bytes under that file name.
/// Why:
/// The owner chose the official host as this platform's only publisher
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`),
/// so the unofficial archive is never the one a `linux-x64-musl` machine installs.
#[test]
fn node_musl_x64_archive_takes_both_url_and_digest_from_the_official_host() {
    let rig = Rig::new();
    serve_node(&rig.http, "26.14.0");
    let resolution = resolve_node(&rig.context(), Some("26.14.0")).expect("resolved");
    let official = row(&resolution.artifacts, "linux-x64-musl");
    assert_eq!(
        official.url,
        "https://nodejs.org/dist/v26.14.0/node-v26.14.0-linux-x64-musl.tar.gz"
    );
    assert_eq!(official.sha256, sha256_hex(b"official-x64-musl"));
    assert_ne!(
        official.sha256,
        sha256_hex(b"musl-x64"),
        "the unofficial file lists this name with other bytes, which this row must never carry"
    );
}

/// What:
/// The `linux-arm64-musl` row takes both its URL and its digest from `unofficial-builds.nodejs.org`,
/// even when the official file also lists that file name.
/// Why:
/// The unofficial host is this platform's only publisher
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`),
/// so no official row may stand in for its archive.
#[test]
fn node_musl_arm64_archive_takes_both_url_and_digest_from_the_unofficial_host() {
    let rig = Rig::new();
    let version = "26.14.0";
    let official_only_row: String = format!(
        "{}  node-v{version}-linux-arm64-musl.tar.gz\n",
        sha256_hex(b"official-arm64-musl")
    );
    rig.http.serve(
        &official_node_url(version),
        format!("{}{official_only_row}", official_node_rows(version, true)).as_bytes(),
    );
    rig.http.serve(
        &unofficial_node_url(version),
        unofficial_node_rows(version, true).as_bytes(),
    );
    let resolution = resolve_node(&rig.context(), Some(version)).expect("resolved");
    let unofficial = row(&resolution.artifacts, "linux-arm64-musl");
    assert_eq!(
        unofficial.url,
        "https://unofficial-builds.nodejs.org/download/release/v26.14.0/node-v26.14.0-linux-arm64-musl.tar.gz"
    );
    assert_eq!(unofficial.sha256, sha256_hex(b"musl-arm64"));
    assert_ne!(
        unofficial.sha256,
        sha256_hex(b"official-arm64-musl"),
        "an official row for this name is never the digest this platform locks"
    );
}

/// What:
/// A release whose official file lists no `x64` musl build fails the lookup naming that file,
/// even though the unofficial file lists the same archive.
/// Why:
/// The official host is the platform's only publisher,
/// so the other host's row is never a substitute for the missing one.
#[test]
fn a_missing_node_musl_x64_row_in_the_official_file_names_it_and_takes_no_unofficial_row() {
    let rig = Rig::new();
    let version = "26.14.0";
    rig.http.serve(
        &official_node_url(version),
        official_node_rows(version, false).as_bytes(),
    );
    rig.http.serve(
        &unofficial_node_url(version),
        unofficial_node_rows(version, true).as_bytes(),
    );
    let error = resolve_node(&rig.context(), Some(version))
        .expect_err("the official file lists no x64 musl row");
    let message: &str = error.message();
    assert!(
        message.contains(
            "at https://nodejs.org/dist/v26.14.0/SHASUMS256.txt has no row for node-v26.14.0-linux-x64-musl.tar.gz"
        ),
        "the file this platform's publisher serves is named with the archive it lacks: {message}"
    );
    assert!(
        !message.contains("unofficial-builds.nodejs.org"),
        "the other publisher's file is never offered as this row's source: {message}"
    );
}

/// What:
/// A release whose unofficial file lists no `arm64` musl build fails the lookup naming that file.
/// Why:
/// The unofficial host is the platform's only publisher,
/// and a failure that named no host left a reader to find which of the two files lacked the archive
/// (issue 6919's first comment).
#[test]
fn a_missing_node_musl_arm64_row_in_the_unofficial_file_names_it() {
    let rig = Rig::new();
    serve_node_without_unofficial_musl_arm64(&rig.http, "26.14.0");
    let error =
        resolve_node(&rig.context(), Some("26.14.0")).expect_err("unofficial lists no arm64 row");
    let message: &str = error.message();
    assert!(
        message.contains(
            "at https://unofficial-builds.nodejs.org/download/release/v26.14.0/SHASUMS256.txt"
        ),
        "the file that was read is named: {message}"
    );
    assert!(
        message.contains("has no row for node-v26.14.0-linux-arm64-musl.tar.gz"),
        "a file that was read is reported as lacking the row: {message}"
    );
    assert!(
        !message.contains("could not be read"),
        "both files answered, so no fetch is blamed: {message}"
    );
}

#[test]
fn a_node_checksum_file_that_could_not_be_read_says_the_archive_is_not_known_to_be_listed() {
    let rig = Rig::new();
    serve_node_without_unofficial_musl_arm64(&rig.http, "26.14.0");
    rig.http.fail(
        "https://unofficial-builds.nodejs.org/download/release/v26.14.0/SHASUMS256.txt",
        "connection refused",
    );
    let error =
        resolve_node(&rig.context(), Some("26.14.0")).expect_err("the musl file could not be read");
    let message: &str = error.message();
    assert!(
        message.contains("at https://unofficial-builds.nodejs.org/download/release/v26.14.0/SHASUMS256.txt could not be read (connection refused)"),
        "the file and the reason its fetch failed are named: {message}"
    );
    assert!(
        message.contains("whether it lists node-v26.14.0-linux-arm64-musl.tar.gz is unknown"),
        "a failed fetch is reported as an unknown row, never as a missing one: {message}"
    );
    assert!(
        !message.contains("has no row for"),
        "a file nobody read is never said to lack the archive: {message}"
    );
}

#[test]
fn a_node_checksum_file_that_could_not_be_read_names_the_other_one_that_also_failed() {
    let rig = Rig::new();
    rig.http.fail(
        "https://nodejs.org/dist/v26.14.0/SHASUMS256.txt",
        "connection reset",
    );
    rig.http.fail(
        "https://unofficial-builds.nodejs.org/download/release/v26.14.0/SHASUMS256.txt",
        "connection refused",
    );
    let error = resolve_node(&rig.context(), Some("26.14.0"))
        .expect_err("neither checksum file could be read");
    let message: &str = error.message();
    assert!(
        message.contains("at https://nodejs.org/dist/v26.14.0/SHASUMS256.txt could not be read (connection reset)"),
        "the file the row needed is named with its reason: {message}"
    );
    assert!(
        message.contains("the other checksum file could not be read either (https://unofficial-builds.nodejs.org/download/release/v26.14.0/SHASUMS256.txt: connection refused)"),
        "a night with no network names every file it could not read: {message}"
    );
}

#[test]
fn node_at_an_exact_version_skips_the_index_and_a_missing_checksum_names_the_archive() {
    let rig = Rig::new();
    serve_node(&rig.http, "26.13.0");
    assert_eq!(
        resolve_node(&rig.context(), Some("26.13.0"))
            .expect("resolved")
            .version,
        "26.13.0"
    );
    assert!(
        !rig.http
            .requests()
            .iter()
            .any(|url| return url == "https://nodejs.org/dist/index.json")
    );
    let error =
        resolve_node(&rig.context(), Some("26.99.0")).expect_err("no checksums for that release");
    assert!(
        error.message().contains("could not be read"),
        "nothing was served for that release, so no file is said to lack a row: {error:?}"
    );
}

#[test]
fn rustup_takes_the_stable_release_and_a_checksum_per_target() {
    let rig = Rig::new();
    rig.http.serve(
        "https://static.rust-lang.org/rustup/release-stable.toml",
        b"schema-version = '1'\nversion = '1.29.2'\n",
    );
    for triple in [
        "aarch64-apple-darwin",
        "aarch64-unknown-linux-gnu",
        "aarch64-unknown-linux-musl",
        "x86_64-unknown-linux-gnu",
        "x86_64-unknown-linux-musl",
    ] {
        let digest = sha256_hex(triple.as_bytes());
        rig.http.serve(
            &format!(
                "https://static.rust-lang.org/rustup/archive/1.29.2/{triple}/rustup-init.sha256"
            ),
            format!("{digest}  rustup-init\n").as_bytes(),
        );
    }
    let resolution = resolve_rustup(&rig.context(), None).expect("resolved");
    assert_eq!(resolution.version, "1.29.2");
    assert_eq!(
        row(&resolution.artifacts, "linux-x64-musl").url,
        "https://static.rust-lang.org/rustup/archive/1.29.2/x86_64-unknown-linux-musl/rustup-init"
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-arm64").sha256,
        sha256_hex(b"aarch64-unknown-linux-gnu")
    );
    assert_eq!(
        row(&resolution.artifacts, "macos-arm64").sha256,
        sha256_hex(b"aarch64-apple-darwin")
    );
}

//endregion rust and node

//region go, zig, java, aws, android, conda

#[test]
fn the_go_runtime_is_the_newest_stable_release_with_the_indexs_own_checksums() {
    let rig = Rig::new();
    rig.http.serve(
        "https://go.dev/dl/?mode=json&include=all",
        b"[{\"version\": \"go1.28rc1\", \"stable\": false, \"files\": []}, \
          {\"version\": \"go1.27.3\", \"stable\": true, \"files\": [\
            {\"filename\": \"go1.27.3.linux-amd64.tar.gz\", \"os\": \"linux\", \"arch\": \"amd64\", \"kind\": \"archive\", \"sha256\": \"aa\"}, \
            {\"filename\": \"go1.27.3.linux-arm64.tar.gz\", \"os\": \"linux\", \"arch\": \"arm64\", \"kind\": \"archive\", \"sha256\": \"bb\"}, \
            {\"filename\": \"go1.27.3.darwin-arm64.tar.gz\", \"os\": \"darwin\", \"arch\": \"arm64\", \"kind\": \"archive\", \"sha256\": \"bf\"}, \
            {\"filename\": \"go1.27.3.windows-amd64.zip\", \"os\": \"windows\", \"arch\": \"amd64\", \"kind\": \"archive\", \"sha256\": \"cc\"}]}, \
          {\"version\": \"go1.26.9\", \"stable\": true, \"files\": [\
            {\"filename\": \"go1.26.9.linux-amd64.tar.gz\", \"os\": \"linux\", \"arch\": \"amd64\", \"kind\": \"archive\", \"sha256\": \"dd\"}, \
            {\"filename\": \"go1.26.9.linux-arm64.tar.gz\", \"os\": \"linux\", \"arch\": \"arm64\", \"kind\": \"archive\", \"sha256\": \"ee\"}, \
            {\"filename\": \"go1.26.9.darwin-arm64.tar.gz\", \"os\": \"darwin\", \"arch\": \"arm64\", \"kind\": \"archive\", \"sha256\": \"ef\"}]}]",
    );
    let latest = resolve_go_runtime(&rig.context(), None).expect("resolved");
    assert_eq!(latest.version, "1.27.3");
    assert_eq!(
        row(&latest.artifacts, "linux-x64-musl").url,
        "https://go.dev/dl/go1.27.3.linux-amd64.tar.gz"
    );
    assert_eq!(row(&latest.artifacts, "linux-arm64").sha256, "bb");
    assert_eq!(row(&latest.artifacts, "macos-arm64").sha256, "bf");
    let older = resolve_go_runtime(&rig.context(), Some("1.26.9")).expect("resolved");
    assert_eq!(row(&older.artifacts, "linux-x64").sha256, "dd");
    assert_eq!(row(&older.artifacts, "macos-arm64").sha256, "ef");
    assert!(resolve_go_runtime(&rig.context(), Some("1.0.0")).is_err());
}

#[test]
fn a_go_module_asks_the_proxy_with_capitals_escaped() {
    let rig = Rig::new();
    rig.http.serve(
        "https://proxy.golang.org/github.com/!burnt!sushi/toml/@latest",
        b"{\"Version\": \"v1.5.0\"}",
    );
    assert_eq!(
        resolve_go_module(&rig.context(), "github.com/BurntSushi/toml", None)
            .expect("resolved")
            .version,
        "1.5.0"
    );
    assert_eq!(
        resolve_go_module(&rig.context(), "github.com/BurntSushi/toml", Some("1.4.0"))
            .expect("resolved")
            .version,
        "1.4.0"
    );
    assert!(resolve_go_module(&rig.context(), "bad module", None).is_err());
    assert!(resolve_go_module(&rig.context(), "../x", None).is_err());
}

#[test]
fn zig_takes_the_newest_stable_key_and_records_the_tarballs_of_the_index() {
    let rig = Rig::new();
    rig.http.serve(
        "https://ziglang.org/download/index.json",
        b"{\"master\": {}, \"0.16.0-dev.1\": {}, \"0.15.2\": {\
            \"x86_64-linux\": {\"tarball\": \"https://ziglang.org/download/0.15.2/zig-x86_64-linux-0.15.2.tar.xz\", \"shasum\": \"11\"}, \
            \"aarch64-linux\": {\"tarball\": \"https://ziglang.org/download/0.15.2/zig-aarch64-linux-0.15.2.tar.xz\", \"shasum\": \"22\"}, \
            \"aarch64-macos\": {\"tarball\": \"https://ziglang.org/download/0.15.2/zig-aarch64-macos-0.15.2.tar.xz\", \"shasum\": \"23\"}}, \
          \"0.9.1\": {}, \"0.15.10\": {\
            \"x86_64-linux\": {\"tarball\": \"https://ziglang.org/download/0.15.10/zig-x86_64-linux-0.15.10.tar.xz\", \"shasum\": \"33\"}, \
            \"aarch64-linux\": {\"tarball\": \"https://ziglang.org/download/0.15.10/zig-aarch64-linux-0.15.10.tar.xz\", \"shasum\": \"44\"}, \
            \"aarch64-macos\": {\"tarball\": \"https://ziglang.org/download/0.15.10/zig-aarch64-macos-0.15.10.tar.xz\", \"shasum\": \"45\"}}}",
    );
    let newest = resolve_zig(&rig.context(), None).expect("resolved");
    assert_eq!(
        newest.version, "0.15.10",
        "versions compare numerically, not as text"
    );
    assert_eq!(row(&newest.artifacts, "linux-arm64-musl").sha256, "44");
    assert_eq!(row(&newest.artifacts, "macos-arm64").sha256, "45");
    let pinned = resolve_zig(&rig.context(), Some("0.15.2")).expect("resolved");
    assert_eq!(
        row(&pinned.artifacts, "linux-x64").url,
        "https://ziglang.org/download/0.15.2/zig-x86_64-linux-0.15.2.tar.xz"
    );
    assert!(resolve_zig(&rig.context(), Some("0.9.1")).is_err());
}

#[test]
fn java_follows_the_adoptium_release_and_picks_each_archive_by_name() {
    let rig = Rig::new();
    rig.http.serve("https://api.adoptium.net/v3/assets/latest/21/hotspot?architecture=x64&image_type=jdk&os=linux", b"[{\"release_name\": \"jdk-21.0.13+9\"}]");
    let names = [
        "OpenJDK21U-jdk_x64_linux_hotspot_21.0.13_9.tar.gz",
        "OpenJDK21U-jdk_aarch64_linux_hotspot_21.0.13_9.tar.gz",
        "OpenJDK21U-jdk_x64_alpine-linux_hotspot_21.0.13_9.tar.gz",
        "OpenJDK21U-jdk_aarch64_alpine-linux_hotspot_21.0.13_9.tar.gz",
        "OpenJDK21U-jdk_aarch64_mac_hotspot_21.0.13_9.tar.gz",
        "OpenJDK21U-jdk_x64_linux_hotspot_21.0.13_9.tar.gz.sha256.txt",
    ];
    rig.http.serve(
        "https://api.github.com/repos/adoptium/temurin21-binaries/releases/tags/jdk-21.0.13%2B9",
        release_json("jdk-21.0.13+9", &names).as_bytes(),
    );
    let resolution = resolve_java(&rig.context(), "21").expect("resolved");
    assert_eq!(resolution.version, "temurin-21.0.13+9.0.LTS");
    assert!(
        row(&resolution.artifacts, "linux-x64-musl")
            .url
            .ends_with("OpenJDK21U-jdk_x64_alpine-linux_hotspot_21.0.13_9.tar.gz")
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-arm64").sha256,
        sha256_hex(names[1].as_bytes())
    );
    assert!(
        row(&resolution.artifacts, "macos-arm64")
            .url
            .ends_with("OpenJDK21U-jdk_aarch64_mac_hotspot_21.0.13_9.tar.gz")
    );
    let exact = resolve_java(&rig.context(), "21.0.13+9")
        .expect("an exact release skips the Adoptium query");
    assert_eq!(exact.version, resolution.version);
    assert!(resolve_java(&rig.context(), "latest").is_err());
}

#[test]
fn the_aws_cli_takes_the_newest_stable_v2_tag_and_hashes_each_installer_once() {
    let rig = Rig::new();
    rig.http.serve(
        "https://api.github.com/repos/aws/aws-cli/tags?per_page=100",
        b"[{\"name\": \"2.39.2\"}, {\"name\": \"2.9.0\"}, {\"name\": \"1.99.0\"}, {\"name\": \"2.40.0-rc1\"}, {\"name\": \"2.39.10\"}]",
    );
    rig.http.serve(
        "https://awscli.amazonaws.com/awscli-exe-linux-x86_64-2.39.10.zip",
        b"x86 installer",
    );
    rig.http.serve(
        "https://awscli.amazonaws.com/awscli-exe-linux-aarch64-2.39.10.zip",
        b"arm installer",
    );
    let resolution = resolve_aws(&rig.context(), None).expect("resolved");
    assert_eq!(resolution.version, "2.39.10", "tags compare numerically");
    assert_eq!(
        row(&resolution.artifacts, "linux-x64-musl").sha256,
        sha256_hex(b"x86 installer")
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-arm64").sha256,
        sha256_hex(b"arm installer")
    );
    let downloads: Vec<String> = rig
        .http
        .requests()
        .into_iter()
        .filter(|url| return url.ends_with(".zip"))
        .collect();
    assert_eq!(
        downloads.len(),
        2,
        "one download per distinct URL: {downloads:?}"
    );
}

const ANDROID_XML: &str = "<repository>\n<remotePackage path=\"cmdline-tools;12.0\">\n<revision><major>12</major><minor>0</minor></revision>\n<archive><complete><url>commandlinetools-linux-11076708_latest.zip</url></complete></archive></remotePackage>\n\
<remotePackage path=\"cmdline-tools;23.0\">\n<revision>\n<major>23</major>\n<minor>0</minor>\n</revision>\n<archive><complete><url>commandlinetools-linux-16111833_latest.zip</url></complete></archive></remotePackage>\n\
<remotePackage path=\"platform-tools\"><revision><major>35</major></revision></remotePackage>\n<remotePackage path=\"cmdline-tools;bad\"><revision><major>x</major><minor>1</minor></revision><url>commandlinetools-linux-1_latest.zip</url></remotePackage></repository>";

#[test]
fn the_android_listing_yields_the_cmdline_tools_packages_and_skips_unreadable_blocks() {
    let packages = cmdline_packages(ANDROID_XML);
    assert_eq!(packages.len(), 2);
    assert_eq!(
        (packages[1].major, packages[1].minor, packages[1].build),
        (23, 0, 16_111_833)
    );
}

#[test]
fn android_takes_the_newest_package_or_the_wanted_revision_and_hashes_the_archive_once() {
    let rig = Rig::new();
    rig.http.serve(
        "https://dl.google.com/android/repository/repository2-3.xml",
        ANDROID_XML.as_bytes(),
    );
    rig.http.serve(
        "https://dl.google.com/android/repository/commandlinetools-linux-16111833_latest.zip",
        b"newest zip",
    );
    rig.http.serve(
        "https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip",
        b"older zip",
    );
    let newest = resolve_android(&rig.context(), None).expect("resolved");
    assert_eq!(newest.version, "23.0");
    assert_eq!(platforms(&newest.artifacts), LINUX_PLATFORMS.to_vec());
    assert_eq!(
        row(&newest.artifacts, "linux-arm64").sha256,
        sha256_hex(b"newest zip")
    );
    let older = resolve_android(&rig.context(), Some("12.0")).expect("resolved");
    assert_eq!(older.version, "12.0");
    assert_eq!(
        row(&older.artifacts, "linux-x64").sha256,
        sha256_hex(b"older zip")
    );
    assert!(resolve_android(&rig.context(), Some("99.0")).is_err());
}

#[test]
fn conda_takes_the_latest_version_and_the_highest_build_per_subdir() {
    let rig = Rig::new();
    rig.http.serve(
        "https://api.anaconda.org/package/conda-forge/bubblewrap",
        b"{\"latest_version\": \"0.13.1\", \"files\": [\
          {\"version\": \"0.13.1\", \"basename\": \"linux-64/bubblewrap-0.13.1-h0_0.conda\", \"sha256\": \"a1\", \"attrs\": {\"subdir\": \"linux-64\", \"build_number\": 0}}, \
          {\"version\": \"0.13.1\", \"basename\": \"linux-64/bubblewrap-0.13.1-h1_1.conda\", \"sha256\": \"a2\", \"attrs\": {\"subdir\": \"linux-64\", \"build_number\": 1}}, \
          {\"version\": \"0.13.1\", \"basename\": \"linux-aarch64/bubblewrap-0.13.1-h2_0.conda\", \"sha256\": \"b1\", \"attrs\": {\"subdir\": \"linux-aarch64\", \"build_number\": 0}}, \
          {\"version\": \"0.12.0\", \"basename\": \"linux-64/bubblewrap-0.12.0-h3_0.conda\", \"sha256\": \"c1\", \"attrs\": {\"subdir\": \"linux-64\", \"build_number\": 0}}, \
          {\"version\": \"0.12.0\", \"basename\": \"linux-aarch64/bubblewrap-0.12.0-h4_0.conda\", \"sha256\": \"c2\", \"attrs\": {\"subdir\": \"linux-aarch64\", \"build_number\": 0}}]}",
    );
    let latest = resolve_conda(&rig.context(), "bubblewrap", None).expect("resolved");
    assert_eq!(latest.version, "0.13.1");
    assert_eq!(
        row(&latest.artifacts, "linux-x64").url,
        "https://conda.anaconda.org/conda-forge/linux-64/bubblewrap-0.13.1-h1_1.conda"
    );
    assert_eq!(row(&latest.artifacts, "linux-arm64-musl").sha256, "b1");
    assert_eq!(
        row(
            &resolve_conda(&rig.context(), "bubblewrap", Some("0.12.0"))
                .expect("resolved")
                .artifacts,
            "linux-x64"
        )
        .sha256,
        "c1"
    );
    assert!(resolve_conda(&rig.context(), "../x", None).is_err());
}

//endregion go, zig, java, aws, android, conda

//region github

#[test]
fn glob_patterns_match_with_star_wildcards_only() {
    assert!(glob_matches(
        "tool-*-linux.tar.gz",
        "tool-1.2.3-linux.tar.gz"
    ));
    assert!(glob_matches("*", "anything"));
    assert!(glob_matches("a*b*c", "a--b--c"));
    assert!(!glob_matches("a*b*c", "a--c--b"));
    assert!(!glob_matches("tool-*", "other-1"));
    assert!(glob_matches("exact", "exact"));
    assert!(!glob_matches("exact", "exactly"));
}

/// Parses the assets of a release JSON for the chooser.
fn assets_of(names: &[&str]) -> Vec<serde_json::Value> {
    let release: serde_json::Value =
        serde_json::from_str(&release_json("v1", names)).expect("JSON");
    return release["assets"].as_array().expect("assets").clone();
}

/// The names `pick_asset` chooses for the four Linux platforms,
/// or `-` for none.
fn chosen(
    names: &[&str],
    hint: Option<&str>,
) -> Vec<String> {
    let assets = assets_of(names);
    let mut picked: Vec<String> = Vec::new();
    for platform in LINUX_PLATFORMS {
        let asset = pick_asset(&assets, platform, hint, "o/r", "v1").expect("no tie");
        picked.push(
            asset
                .and_then(|found| return found["name"].as_str())
                .unwrap_or("-")
                .to_string(),
        );
    }
    return picked;
}

/// What:
/// The chooser asked about a release whose assets name no C library at all,
/// the shape `caddy`'s,
/// `cmake`'s and `opentofu`'s releases have in today's lock.
/// Why:
/// The chooser reads asset names and nothing else,
/// and a name that says no C library says neither that the program inside is linked against glibc nor that it is linked
/// statically:
/// `caddy` and `opentofu` are Go programs,
/// and a Go build without cgo is statically linked and starts on a musl machine,
/// while `cmake` is built against glibc and does not,
/// which a run measured on 2026-12-08 for `cmake` 4.5.1's `linux-x64` archive in `docker.io/library/alpine:latest`
/// (`doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`,
/// "What three archives were measured to do").
/// The rule the coordinating session chose on 2026-12-07T11:20:03-05:00,
/// with the owner's veto open
/// (`doc/handover/questions-for-the-owner.md`,
/// section "Four choices from the read-only rounds of 2026-12-07 on open tasks",
/// "`chromapm`'s toolchain plan refuses a `musl` platform when no asset names `musl`")
/// refuses the platform rather than guess from a name,
/// so the key is left out,
/// and what `install` answers for it is the refusal that names the platform and the two steps
/// that settle it.
/// What the rule rests on is a glibc archive not starting on a musl machine;
/// no run measured that for the archives of these names,
/// so the refusal's reason is the name and not a measured program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(chosen(['tool-1.2.3-linux-x86_64.tar.gz', 'tool-1.2.3-linux-aarch64.tar.gz']))
///   .toEqual(['tool-1.2.3-linux-aarch64.tar.gz', '-', 'tool-1.2.3-linux-x86_64.tar.gz', '-']);
/// ```
#[test]
fn a_release_that_names_only_the_other_libraries_assets_leaves_both_musl_keys_empty() {
    // The four keys in the order `LINUX_PLATFORMS` holds them: arm64, arm64-musl, x64, x64-musl.
    let names = [
        "tool-1.2.3-linux-x86_64.tar.gz",
        "tool-1.2.3-linux-aarch64.tar.gz",
    ];
    // The gnu keys keep their assets and the two musl keys answer no asset.
    assert_eq!(
        chosen(&names, None),
        vec![
            "tool-1.2.3-linux-aarch64.tar.gz",
            "-",
            "tool-1.2.3-linux-x86_64.tar.gz",
            "-"
        ]
    );
}

/// What:
/// The chooser asked about a release that names a static musl build for one CPU and a glibc build for the other,
/// which is `ripgrep`'s shape.
/// Why:
/// Each musl key must hold only a build named for musl,
/// so the CPU the release ships no musl build for is left out of the lock and refuses at `install`,
/// while the gnu key the release names no glibc build for still takes the musl build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(chosen(['tool-1.2.3-x86_64-unknown-linux-musl.tar.gz', 'tool-1.2.3-aarch64-unknown-linux-gnu.tar.gz']))
///   .toEqual(['tool-1.2.3-aarch64-unknown-linux-gnu.tar.gz', '-', 'tool-1.2.3-x86_64-unknown-linux-musl.tar.gz',
///     'tool-1.2.3-x86_64-unknown-linux-musl.tar.gz']);
/// ```
#[test]
fn a_musl_build_for_one_cpu_fills_that_musl_key_and_leaves_the_other_cpus_musl_key_empty() {
    // The same four keys in the same order.
    let names = [
        "tool-1.2.3-x86_64-unknown-linux-musl.tar.gz",
        "tool-1.2.3-aarch64-unknown-linux-gnu.tar.gz",
    ];
    // arm64 takes the glibc build and arm64-musl has none;
    // x64 takes the musl build because the release names no glibc x64 build, and x64-musl takes it as its own.
    assert_eq!(
        chosen(&names, None),
        vec![
            "tool-1.2.3-aarch64-unknown-linux-gnu.tar.gz",
            "-",
            "tool-1.2.3-x86_64-unknown-linux-musl.tar.gz",
            "tool-1.2.3-x86_64-unknown-linux-musl.tar.gz"
        ]
    );
}

#[test]
fn the_chooser_reproduces_the_assets_of_todays_lock_from_the_usual_naming_conventions() {
    // ripgrep: only a musl build for x86_64, gnu for aarch64.
    // The aarch64 musl key has no build to take and is left out of the lock,
    // the two gnu keys keep theirs,
    // and the x86_64 gnu key takes the musl build because the release names no glibc one.
    assert_eq!(
        chosen(
            &[
                "ripgrep-15.2.0-x86_64-unknown-linux-musl.tar.gz",
                "ripgrep-15.2.0-aarch64-unknown-linux-gnu.tar.gz",
                "ripgrep-15.2.0-x86_64-pc-windows-msvc.zip",
                "ripgrep-15.2.0-x86_64-apple-darwin.tar.gz",
                "ripgrep-15.2.0-x86_64-unknown-linux-musl.tar.gz.sha256",
                "ripgrep_15.2.0-1_amd64.deb"
            ],
            None
        ),
        vec![
            "ripgrep-15.2.0-aarch64-unknown-linux-gnu.tar.gz",
            "-",
            "ripgrep-15.2.0-x86_64-unknown-linux-musl.tar.gz",
            "ripgrep-15.2.0-x86_64-unknown-linux-musl.tar.gz"
        ]
    );
    // uv: both libc builds, the platform's own libc wins; archives beat their checksums.
    let uv = chosen(
        &[
            "uv-x86_64-unknown-linux-gnu.tar.gz",
            "uv-x86_64-unknown-linux-musl.tar.gz",
            "uv-aarch64-unknown-linux-gnu.tar.gz",
            "uv-aarch64-unknown-linux-musl.tar.gz",
            "uv-x86_64-unknown-linux-gnu.tar.gz.sha256",
            "uv-installer.sh",
        ],
        None,
    );
    assert_eq!(
        uv,
        vec![
            "uv-aarch64-unknown-linux-gnu.tar.gz",
            "uv-aarch64-unknown-linux-musl.tar.gz",
            "uv-x86_64-unknown-linux-gnu.tar.gz",
            "uv-x86_64-unknown-linux-musl.tar.gz"
        ]
    );
    // conventions seen in the lock: linux_amd64, linux-x64, linux.amd64, ubuntu-x64, a bare binary.
    assert_eq!(
        chosen(
            &[
                "caddy_2.11.7_linux_amd64.tar.gz",
                "caddy_2.11.7_linux_arm64.tar.gz",
                "caddy_2.11.7_linux_amd64.sbom",
                "caddy_2.11.7_windows_amd64.zip"
            ],
            None
        )[2],
        "caddy_2.11.7_linux_amd64.tar.gz"
    );
    assert_eq!(
        chosen(
            &[
                "sops-v3.13.3.linux.amd64",
                "sops-v3.13.3.linux.arm64",
                "sops-v3.13.3.darwin.arm64",
                "sops-v3.13.3.amd64.deb"
            ],
            None
        )[0],
        "sops-v3.13.3.linux.arm64"
    );
    assert_eq!(
        chosen(
            &[
                "llama-b9829-bin-ubuntu-x64.tar.gz",
                "llama-b9829-bin-ubuntu-arm64.tar.gz",
                "llama-b9829-bin-win-cpu-x64.zip"
            ],
            None
        )[2],
        "llama-b9829-bin-ubuntu-x64.tar.gz"
    );
    assert_eq!(
        chosen(
            &[
                "marksman-linux-x64",
                "marksman-linux-arm64",
                "marksman-macos",
                "marksman.exe"
            ],
            None
        )[2],
        "marksman-linux-x64"
    );
    assert_eq!(
        chosen(
            &[
                "x86_64-linux-musl.tar.xz",
                "aarch64-linux-musl.tar.xz",
                "x86_64-windows.zip"
            ],
            None
        )[3],
        "x86_64-linux-musl.tar.xz"
    );
}

#[test]
fn the_chooser_prefers_the_commonest_archive_format_and_skips_baseline_and_debug_builds() {
    let names = [
        "bun-linux-x64.zip",
        "bun-linux-x64-baseline.zip",
        "bun-linux-x64-profile.zip",
        "bun-linux-aarch64.zip",
        "bun-linux-x64.tar.gz",
    ];
    assert_eq!(chosen(&names, None)[2], "bun-linux-x64.tar.gz");
    assert_eq!(chosen(&names[..4], None)[2], "bun-linux-x64.zip");
}

/// The cargo-binstall v1.31.0 GNU pairs held both locks.
/// Musl keeps its own archives.
#[test]
fn glibc_variant_of_cargo_binstall_keeps_every_linux_target_and_respects_hints() {
    let arm = "cargo-binstall-aarch64-unknown-linux-gnu-glibc2.36.tgz";
    let x64 = "cargo-binstall-x86_64-unknown-linux-gnu-glibc2.36.tgz";
    let arm_plain = "cargo-binstall-aarch64-unknown-linux-gnu.tgz";
    let x64_plain = "cargo-binstall-x86_64-unknown-linux-gnu.tgz";
    let arm_musl = "cargo-binstall-aarch64-unknown-linux-musl.tgz";
    let x64_musl = "cargo-binstall-x86_64-unknown-linux-musl.tgz";
    let names = [arm_plain, arm, x64, x64_plain, arm_musl, x64_musl];
    assert_eq!(chosen(&names, None), [arm, arm_musl, x64, x64_musl]);
    assert_eq!(
        chosen(&names, Some("*-gnu.tgz")),
        [arm_plain, "-", x64_plain, "-"]
    );
}

/// The lock must still work on the oldest supported glibc,
/// even on a newer resolver host.
#[test]
fn glibc_variant_uses_the_repository_floor_in_numeric_order() {
    let plain = "tool-x86_64-unknown-linux-gnu.tar.gz";
    let oldest = "tool-x86_64-unknown-linux-gnu-glibc2.9.tar.gz";
    let limit = "tool-x86_64-unknown-linux-gnu-glibc2.39.tar.gz";
    let newer = "tool-x86_64-unknown-linux-gnu-glibc2.40.tar.gz";
    assert_eq!(
        chosen(&[newer, oldest, limit, plain], None),
        ["-", "-", limit, "-"]
    );
    assert_eq!(chosen(&[newer, plain], None), ["-", "-", plain, "-"]);
    assert_eq!(
        chosen(&[newer], Some("*glibc*")),
        ["-"; LINUX_PLATFORMS.len()]
    );
}

/// A glibc choice must never settle a tie between different programs.
#[test]
fn glibc_variant_does_not_choose_between_programs() {
    let assets = assets_of(&[
        "editor-x86_64-unknown-linux-gnu-glibc2.36.tgz",
        "viewer-x86_64-unknown-linux-gnu.tgz",
    ]);
    let error = pick_asset(&assets, "linux-x64", None, "o/r", "v1").expect_err("a tie");
    assert!(error.message().contains("equally good assets"));
}

/// The floor applies only to a stated numeric requirement on a Linux GNU build.
#[test]
fn glibc_variant_keeps_unversioned_names_and_rejects_incomplete_versions() {
    let plain = "tool-x86_64-linux-glibc.tgz";
    let bad = "tool-x86_64-linux-gnu-glibc2.x.tgz";
    let bare = "tool-x86_64-linux-gnu-glibc2.36";
    assert_eq!(chosen(&[bad, plain], None), ["-", "-", plain, "-"]);
    assert_eq!(chosen(&[bare], None), ["-", "-", bare, "-"]);
    let apple = "cargo-binstall-aarch64-apple-darwin.zip";
    let assets = assets_of(&[apple, bare]);
    let mac = pick_asset(&assets, "macos-arm64", None, "o/r", "v1")
        .expect("no tie")
        .expect("Apple arm64 still present");
    assert_eq!(mac["name"], apple);
}

#[test]
fn two_equally_good_assets_fail_naming_both_and_a_hint_settles_it() {
    let names = [
        "harper-cli-x86_64-unknown-linux-gnu.tar.gz",
        "harper-ls-x86_64-unknown-linux-gnu.tar.gz",
        "harper-cli-aarch64-unknown-linux-gnu.tar.gz",
        "harper-ls-aarch64-unknown-linux-gnu.tar.gz",
    ];
    let assets = assets_of(&names);
    let error =
        pick_asset(&assets, "linux-x64", None, "Automattic/harper", "v3.0.0").expect_err("a tie");
    assert!(
        error.message().contains(
            "harper-cli-x86_64-unknown-linux-gnu.tar.gz, harper-ls-x86_64-unknown-linux-gnu.tar.gz"
        ),
        "{error:?}"
    );
    assert!(error.message().contains("options.asset"), "{error:?}");
    assert_eq!(
        chosen(&names, Some("harper-cli-*"))[2],
        "harper-cli-x86_64-unknown-linux-gnu.tar.gz"
    );
}

#[test]
fn a_gpu_build_is_skipped_unless_the_hint_names_it() {
    let names = [
        "llama-b1359-ubuntu-rocm-gfx110X-x64.zip",
        "llama-b1359-ubuntu-rocm-gfx1151-x64.zip",
        "llama-b1359-windows-rocm-gfx110X-x64.zip",
        "checksums.txt",
        "qualification-llama-b1359-ubuntu-rocm-gfx110X-x64.json",
    ];
    // No hint: every candidate is a GPU build, so there is no asset.
    assert_eq!(chosen(&names, None), vec!["-", "-", "-", "-"]);
    // The hint names one build, which names no `musl`:
    // the other CPU has none either, and the two musl keys take it nowhere.
    assert_eq!(
        chosen(&names, Some("llama-*-ubuntu-rocm-gfx110X-x64.zip")),
        vec!["-", "-", "llama-b1359-ubuntu-rocm-gfx110X-x64.zip", "-"]
    );
    // A glob that names two builds is still a tie.
    let assets = assets_of(&names);
    let error = pick_asset(
        &assets,
        "linux-x64",
        Some("llama-*-ubuntu-rocm-*"),
        "o/r",
        "v1",
    )
    .expect_err("a tie");
    assert!(
        error.message().contains(
            "llama-b1359-ubuntu-rocm-gfx110X-x64.zip, llama-b1359-ubuntu-rocm-gfx1151-x64.zip"
        ),
        "{error:?}"
    );
}

#[test]
fn a_github_tool_resolves_from_its_repository_alone() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    let names = [
        "tool-1.3.0-linux-x64.tar.gz",
        "tool-1.3.0-linux-arm64.tar.gz",
        "tool-1.3.0-macos-arm64.tar.gz",
    ];
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v1.3.0", &names).as_bytes(),
    );
    let resolution = resolve_github(&rig.context(), &declaration, "o/r", None).expect("resolved");
    assert_eq!(resolution.version, "1.3.0");
    // The release names no musl build, so the two musl keys are left out of the lock,
    // while the two gnu keys and the macOS key keep their assets.
    assert_eq!(
        platforms(&resolution.artifacts),
        vec!["linux-arm64", "linux-x64", "macos-arm64"]
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-x64").url,
        "https://github.com/o/r/releases/download/v1.3.0/tool-1.3.0-linux-x64.tar.gz"
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-x64").sha256,
        sha256_hex(names[0].as_bytes())
    );
    assert_eq!(
        row(&resolution.artifacts, "macos-arm64").sha256,
        sha256_hex(names[2].as_bytes())
    );
    assert_eq!(
        rig.http.requests(),
        vec!["https://api.github.com/repos/o/r/releases/latest".to_string()]
    );
}

#[test]
fn a_github_asset_without_a_digest_is_downloaded_and_hashed() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    let url = "https://github.com/o/r/releases/download/v1/tool-linux-x64.tar.gz";
    rig.http.serve("https://api.github.com/repos/o/r/releases/latest", format!("{{\"tag_name\": \"v1\", \"assets\": [{{\"name\": \"tool-linux-x64.tar.gz\", \"browser_download_url\": \"{url}\"}}]}}").as_bytes());
    rig.http.serve(url, b"the asset bytes");
    let resolution = resolve_github(&rig.context(), &declaration, "o/r", None).expect("resolved");
    assert_eq!(
        platforms(&resolution.artifacts),
        vec!["linux-x64"],
        "arm64 has no asset, and the release names no musl or macOS build, so four keys are left out"
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-x64").sha256,
        sha256_hex(b"the asset bytes")
    );
}

#[test]
fn a_pinned_github_tag_is_asked_for_as_written_then_with_a_v() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/tags/v0.64.3",
        release_json("v0.64.3", &["tool-linux-x64.tar.gz"]).as_bytes(),
    );
    let resolution =
        resolve_github(&rig.context(), &declaration, "o/r", Some("0.64.3")).expect("resolved");
    assert_eq!(resolution.version, "0.64.3");
    assert_eq!(
        rig.http.requests(),
        vec![
            "https://api.github.com/repos/o/r/releases/tags/0.64.3".to_string(),
            "https://api.github.com/repos/o/r/releases/tags/v0.64.3".to_string()
        ]
    );
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/tags/bun-v1.3.14",
        release_json("bun-v1.3.14", &["bun-linux-x64.zip"]).as_bytes(),
    );
    assert_eq!(
        resolve_github(&rig.context(), &declaration, "o/r", Some("bun-v1.3.14"))
            .expect("resolved")
            .version,
        "1.3.14"
    );
}

#[test]
fn a_release_with_no_linux_asset_or_a_malformed_repository_fails_with_a_diagnostic() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v1", &["tool-windows-x64.zip", "tool.dmg"]).as_bytes(),
    );
    let error =
        resolve_github(&rig.context(), &declaration, "o/r", None).expect_err("no linux asset");
    assert!(
        error
            .message()
            .contains("has no asset for any recorded platform"),
        "{error:?}"
    );
    assert!(resolve_github(&rig.context(), &declaration, "o", None).is_err());
    assert!(resolve_github(&rig.context(), &declaration, "o/r/x", None).is_err());
}
/// What:
/// The fallback a lookup of an unpinned `github:` request takes when the newest release carries no file at all:
/// the answer is the newest older release that carries an asset for a platform this resolver records,
/// and one warning names the release it walked past and the version it answered with.
/// Why:
/// watchexec `v2.9.0` created its release before its binaries were attached and every night behind it held the tool
/// (`doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md`);
/// the owner chose this fallback on 2026-12-11
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`).
/// The two releases and the list are stand-ins the fake network serves and stand for no real repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serve('/releases/latest', release('v2.9.0', []));
/// serve('/releases?per_page=100&page=1', [listed('v2.9.0', false, false, []), listed('v2.8.0', false, false, linuxNames)]);
/// const { resolution, warnings } = resolveGithubWithItsWarnings(ctx, declaration, 'o/r', undefined);
/// expect(resolution.version).toBe('2.8.0');
/// expect(warnings[0]).toContain('v2.9.0 lists no release asset at all');
/// ```
#[test]
fn an_unpinned_lookup_whose_newest_release_lists_no_asset_answers_with_the_newest_older_one_that_has_them()
 {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    // What: the newest release, published with no file at all, and the two Linux archives the older release carries.
    // Why: that is the state a release-plz release has between its creation and its upload job.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const latest = 'https://api.github.com/repos/o/r/releases/latest';
    // const names = ['tool-2.8.0-linux-x64.tar.gz', 'tool-2.8.0-linux-arm64.tar.gz'];
    // ```
    let latest: &str = "https://api.github.com/repos/o/r/releases/latest";
    let names: [&str; 2] = [
        "tool-2.8.0-linux-x64.tar.gz",
        "tool-2.8.0-linux-arm64.tar.gz",
    ];
    rig.http
        .serve(latest, release_json("v2.9.0", &[]).as_bytes());
    let list: Vec<String> = vec![
        a_listed_release("v2.9.0", false, false, &[]),
        a_listed_release("v2.8.0", false, false, &names),
    ];
    let page: String = the_release_list_url(1);
    rig.http
        .serve(&page, format!("[{}]", list.join(", ")).as_bytes());
    let (resolution, warnings) =
        resolve_github_with_its_warnings(&rig.context(), &declaration, "o/r", None)
            .expect("the older release carries the archives");
    assert_eq!(resolution.version, "2.8.0");
    assert_eq!(
        platforms(&resolution.artifacts),
        vec!["linux-arm64", "linux-x64"],
        "the fallback's own release decides the rows, not the empty newest one"
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-x64").url,
        "https://github.com/o/r/releases/download/v2.8.0/tool-2.8.0-linux-x64.tar.gz"
    );
    assert_eq!(
        warnings.len(),
        1,
        "one warning for the one fallback: {warnings:?}"
    );
    let warning: &str = &warnings[0];
    assert!(
        warning.starts_with("chromapm: warning:"),
        "the line says it is a warning and not a failure: {warning}"
    );
    assert!(
        warning.contains("v2.9.0 lists no release asset at all"),
        "it names the release it walked past and why: {warning}"
    );
    assert!(
        warning.contains("is v2.8.0") && warning.contains("version 2.8.0"),
        "it names the release and version it answered with: {warning}"
    );
    assert_eq!(
        rig.http.requests(),
        vec![latest.to_string(), page],
        "the newest release, then one page of the list"
    );
}

/// What:
/// Three release answers whose `assets` field says nothing this lookup can read:
/// the field missing,
/// the field holding `null`,
/// and the field holding a value that is not a list.
/// Why:
/// The fallback answers a release that explicitly lists no file (`"assets": []`),
/// and an answer that carries no readable list says nothing about the files a release has;
/// reading it as an empty list would choose an older version on a guess.
/// These bodies are stand-ins the fake network serves and stand for no real repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releasesWhoseAssetListCannotBeRead: string[] = [
///   '{"tag_name": "v2.9.0"}',
///   '{"tag_name": "v2.9.0", "assets": null}',
///   '{"tag_name": "v2.9.0", "assets": {}}',
/// ];
/// ```
const RELEASES_WHOSE_ASSET_LIST_CANNOT_BE_READ: [&str; 3] = [
    "{\"tag_name\": \"v2.9.0\"}",
    "{\"tag_name\": \"v2.9.0\", \"assets\": null}",
    "{\"tag_name\": \"v2.9.0\", \"assets\": {}}",
];

/// What:
/// A newest release object whose asset list this lookup cannot read is an invalid answer,
/// not a release that explicitly lists no file:
/// the lookup fails naming the release and the field,
/// and no older release is selected or locked.
/// Why:
/// The owner limited the fallback to a release carrying no assets
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`);
/// an absent,
/// null or non-list `assets` field is no evidence that the release carries none,
/// so walking past it would lock an older version as though the publisher had said to.
/// A failed lookup keeps the route `README.md` calls "A tool whose lookup fails is held":
/// a plain `update` holds the row and a named `update` or `install` writes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const body of releasesWhoseAssetListCannotBeRead) {
///   serve('/releases/latest', body);
///   serve(listUrl, [listed('v2.8.0', false, false, ['tool-2.8.0-linux-x64.tar.gz'])]);
///   const error = resolveGithub(ctx, declaration, 'o/r', undefined);
///   expect(error.message).toContain('github.com/o/r v2.9.0');
///   expect(error.message).toContain('assets');
///   expect(http.requests).toEqual(['/releases/latest']);
/// }
/// ```
#[test]
fn a_newest_release_whose_asset_list_cannot_be_read_fails_and_no_older_release_is_selected() {
    for body in RELEASES_WHOSE_ASSET_LIST_CANNOT_BE_READ {
        let mut rig = Rig::new();
        let declaration = github_declaration(&mut rig, None);
        // What: the newest release, answered with an asset list this lookup cannot read.
        // Why: that is the answer whose shape the test is about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const latest = 'https://api.github.com/repos/o/r/releases/latest';
        // http.serve(latest, body);
        // ```
        let latest: &str = "https://api.github.com/repos/o/r/releases/latest";
        rig.http.serve(latest, body.as_bytes());
        // What: the release list the fallback would read, served so that a request for it is answered rather than 404.
        // Why: the control then proves the list was not asked for, and not that a request for it failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // http.serve(listUrl, [listed('v2.8.0', false, false, ['tool-2.8.0-linux-x64.tar.gz'])]);
        // ```
        let page: String = the_release_list_url(1);
        let older: String =
            a_listed_release("v2.8.0", false, false, &["tool-2.8.0-linux-x64.tar.gz"]);
        rig.http.serve(&page, format!("[{older}]").as_bytes());
        // What: the failure the answer is read as.
        // Why: a resolution here would be the older version locked on a guess.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = resolveGithub(ctx, declaration, 'o/r', undefined);
        // ```
        let error = resolve_github(&rig.context(), &declaration, "o/r", None)
            .expect_err("the answer's asset list cannot be read");
        assert!(
            error.message().contains("github.com/o/r v2.9.0"),
            "the failure names the release whose answer could not be read: {error:?}"
        );
        assert!(
            error.message().contains("\"assets\""),
            "and the field it could not read: {error:?}"
        );
        assert!(
            !error.message().contains("lists no release asset at all"),
            "an answer that cannot be read is not a release that lists no assets: {error:?}"
        );
        assert_eq!(
            rig.http.requests(),
            vec![latest.to_string()],
            "no older release is chosen from an answer that could not be read"
        );
    }
}

/// What:
/// An older release the fallback scans whose asset list this lookup cannot read fails the lookup,
/// rather than being counted as an empty release and leaving a still older version to be locked.
/// Why:
/// The same missing evidence decides both walks:
/// the scan cannot tell that this release carries nothing,
/// so answering with the version below it would answer on a guess,
/// and the failed lookup keeps the tool held instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serve('/releases/latest', release('v2.9.0', []));
/// serve(listUrl, [listed('v2.9.0', false, false, []), '{"tag_name": "v2.8.0", "assets": null}', listed('v2.7.0', false, false, ['tool-2.7.0-linux-x64.tar.gz'])]);
/// const error = resolveGithub(ctx, declaration, 'o/r', undefined);
/// expect(error.message).toContain('github.com/o/r v2.8.0');
/// ```
#[test]
fn a_fallback_candidate_whose_asset_list_cannot_be_read_fails_and_the_older_release_is_not_locked()
{
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v2.9.0", &[]).as_bytes(),
    );
    // What: three entries of the release list: the empty newest release, a candidate whose asset list cannot be read,
    //  and the older release that would answer next.
    // Why: the older release is what a scan that counted the candidate as empty would lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = [aListedRelease('v2.9.0', false, false, []), '{"tag_name": "v2.8.0", "assets": null}', aListedRelease('v2.7.0', false, false, ['tool-2.7.0-linux-x64.tar.gz'])];
    // ```
    let list: Vec<String> = vec![
        a_listed_release("v2.9.0", false, false, &[]),
        "{\"tag_name\": \"v2.8.0\", \"assets\": null}".to_string(),
        a_listed_release("v2.7.0", false, false, &["tool-2.7.0-linux-x64.tar.gz"]),
    ];
    let page: String = the_release_list_url(1);
    rig.http
        .serve(&page, format!("[{}]", list.join(", ")).as_bytes());
    let error = resolve_github(&rig.context(), &declaration, "o/r", None)
        .expect_err("the candidate's asset list cannot be read");
    assert!(
        error.message().contains("github.com/o/r v2.8.0"),
        "the failure names the candidate whose answer could not be read: {error:?}"
    );
    assert!(
        error.message().contains("\"assets\""),
        "and the field it could not read: {error:?}"
    );
    assert!(
        !error.message().contains("is v2.7.0"),
        "the older release is not answered with: {error:?}"
    );
}

/// What:
/// The fallback reads the release list the way the newest-release lookup does:
/// a draft and a prerelease are not releases a lookup answers with,
/// so neither is walked past for want of a file and neither is named in the warning.
/// Why:
/// A repository publishes drafts and prereleases beside its releases,
/// and a fallback that counted one as a skipped release would tell a person to read about a release the plan never
/// asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const list = [listed('v3.0.0', false, false, []), listed('v2.9.9', true, false, names), listed('v2.9.8', false, true, names), listed('v2.8.0', false, false, names)];
/// expect(resolveGithubWithItsWarnings(...).resolution.version).toBe('2.8.0');
/// ```
#[test]
fn the_fallback_walks_past_a_draft_and_a_prerelease_without_naming_them() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    let names: [&str; 1] = ["tool-linux-x64.tar.gz"];
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v3.0.0", &[]).as_bytes(),
    );
    let list: Vec<String> = vec![
        a_listed_release("v3.0.0", false, false, &[]),
        a_listed_release("v2.9.9", true, false, &names),
        a_listed_release("v2.9.8", false, true, &names),
        a_listed_release("v2.8.0", false, false, &names),
    ];
    let page: String = the_release_list_url(1);
    rig.http
        .serve(&page, format!("[{}]", list.join(", ")).as_bytes());
    let (resolution, warnings) =
        resolve_github_with_its_warnings(&rig.context(), &declaration, "o/r", None)
            .expect("the newest release that is neither a draft nor a prerelease answers");
    assert_eq!(resolution.version, "2.8.0");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    for not_named in ["v2.9.9", "v2.9.8"] {
        assert!(
            !warnings[0].contains(not_named),
            "a draft or a prerelease is not a release the lookup walked past for want of a file: {not_named} in {}",
            warnings[0]
        );
    }
}

/// What:
/// A release that carries files none of which names a platform this resolver records is walked past as well,
/// and the warning says which of the two reasons it gave.
/// Why:
/// A publisher that attaches only Windows archives to one release and then publishes Linux ones is exactly the case a
/// person has to be able to read off the warning;
/// a warning saying only that the release was skipped would leave the reader to guess whether it had no file or the
/// wrong ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const list = [listed('v2.9.0', false, false, []), listed('v2.8.0', false, false, ['tool-windows-x64.zip']), listed('v2.7.0', false, false, names)];
/// expect(warnings[0]).toContain('v2.8.0 carries no asset for the platforms looked for');
/// ```
#[test]
fn a_release_whose_assets_name_no_platform_this_resolver_records_is_walked_past_and_named_so() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v2.9.0", &[]).as_bytes(),
    );
    let list: Vec<String> = vec![
        a_listed_release("v2.9.0", false, false, &[]),
        a_listed_release("v2.8.0", false, false, &["tool-2.8.0-windows-x64.zip"]),
        a_listed_release("v2.7.0", false, false, &["tool-2.7.0-linux-x64.tar.gz"]),
    ];
    let page: String = the_release_list_url(1);
    rig.http
        .serve(&page, format!("[{}]", list.join(", ")).as_bytes());
    let (resolution, warnings) =
        resolve_github_with_its_warnings(&rig.context(), &declaration, "o/r", None)
            .expect("the oldest release names a Linux archive");
    assert_eq!(resolution.version, "2.7.0");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].contains("v2.8.0 carries no asset for the platforms looked for"),
        "the warning says which of the two reasons the release gave: {}",
        warnings[0]
    );
    assert!(
        warnings[0].contains("v2.9.0 lists no release asset at all"),
        "and the empty newest release keeps its own reason: {}",
        warnings[0]
    );
}

/// What:
/// A request that names a version is never answered with an older one:
/// the pin fails with the sentence a release with no file has always given,
/// and the release list the fallback would read is never asked for.
/// Why:
/// The owner's answer of 2026-12-11 keeps a pin pinned
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`);
/// a pin that quietly moved to an older version would name a version nobody chose,
/// and a step a refusal prints (write this tag into the request) would stop meaning what it says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const error = resolveGithub(ctx, declaration, 'o/r', '2.9.0');
/// expect(error.message).toContain('github.com/o/r v2.9.0 lists no release asset at all');
/// expect(http.requests).toEqual(['/releases/tags/2.9.0', '/releases/tags/v2.9.0']);
/// ```
#[test]
fn a_pinned_release_that_lists_no_asset_at_all_says_so_and_the_pin_is_never_downgraded() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/tags/v2.9.0",
        release_json("v2.9.0", &[]).as_bytes(),
    );
    // What: the release list the fallback would read, served so that a request for it would be answered rather than 404.
    // Why: the control then proves the list was not asked for, and not that a request for it failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // serve(listUrl, [listed('v2.8.0', false, false, ['tool-2.8.0-linux-x64.tar.gz'])]);
    // ```
    let page: String = the_release_list_url(1);
    rig.http.serve(
        &page,
        format!(
            "[{}]",
            a_listed_release("v2.8.0", false, false, &["tool-2.8.0-linux-x64.tar.gz"])
        )
        .as_bytes(),
    );
    let error = resolve_github(&rig.context(), &declaration, "o/r", Some("2.9.0"))
        .expect_err("a pin whose release carries no file fails");
    assert!(
        error
            .message()
            .contains("github.com/o/r v2.9.0 lists no release asset at all"),
        "a release with no asset says it carries none: {error:?}"
    );
    assert!(
        error.message().contains(
            "platforms looked for: linux-arm64, linux-arm64-musl, linux-x64, linux-x64-musl"
        ),
        "{error:?}"
    );
    assert_eq!(
        rig.http.requests(),
        vec![
            "https://api.github.com/repos/o/r/releases/tags/2.9.0".to_string(),
            "https://api.github.com/repos/o/r/releases/tags/v2.9.0".to_string(),
        ],
        "the pin is asked for as written and with a v, and no release list is read"
    );
}

/// What:
/// When no release carries an asset for a platform this resolver records,
/// the lookup fails naming every release it walked past,
/// the newest first.
/// Why:
/// A fallback that failed with the sentence about one release would leave the rest of a repository's history unspoken;
/// the answer a person needs is the whole run of empty releases,
/// so the first release a publisher has to fix is the first one the sentence names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const list = [listed('v2.9.0', false, false, []), listed('v2.8.0', false, false, []), listed('v2.7.0', false, false, ['tool-windows-x64.zip'])];
/// const error = resolveGithub(ctx, declaration, 'o/r', undefined);
/// expect(error.message).toContain('has no release that carries an asset for the platforms looked for');
/// ```
#[test]
fn when_no_release_carries_an_asset_the_failure_names_every_empty_release() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v2.9.0", &[]).as_bytes(),
    );
    let list: Vec<String> = vec![
        a_listed_release("v2.9.0", false, false, &[]),
        a_listed_release("v2.8.0", false, false, &[]),
        a_listed_release("v2.7.0", false, false, &["tool-2.7.0-windows-x64.zip"]),
    ];
    let page: String = the_release_list_url(1);
    rig.http
        .serve(&page, format!("[{}]", list.join(", ")).as_bytes());
    let error = resolve_github(&rig.context(), &declaration, "o/r", None)
        .expect_err("no release in the list carries an archive");
    assert!(
        error.message().contains(
            "github.com/o/r has no release that carries an asset for the platforms looked for"
        ),
        "the failure says the whole list was read: {error:?}"
    );
    for named in [
        "v2.9.0 lists no release asset at all",
        "v2.8.0 lists no release asset at all",
        "v2.7.0 carries no asset for the platforms looked for",
    ] {
        assert!(
            error.message().contains(named),
            "every release walked past is named: {named} in {error:?}"
        );
    }
    assert!(
        !error.message().contains("cap"),
        "a short page ended the search, so no cap is claimed: {error:?}"
    );
}

/// What:
/// A fallback that reads its whole page budget and still finds no release with an asset says so,
/// because a release with files may sit on a page nobody read.
/// Why:
/// The prefix search states the same thing when its cap ends it,
/// and a sentence that left it out would read as "this repository published nothing" when the truth is "nothing was
/// found in the part that was read".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const page of pages(RELEASE_SEARCH_PAGES)) serve(page, fullPageOfEmptyReleases);
/// expect(resolveGithub(...).message).toContain(`stopped at its cap of ${RELEASE_SEARCH_PAGES} pages`);
/// ```
#[test]
fn a_fallback_that_reaches_its_cap_says_so() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v9.9.9", &[]).as_bytes(),
    );
    let mut entries: Vec<String> = Vec::new();
    for number in 0..RELEASES_PER_PAGE {
        entries.push(a_listed_release(
            &format!("v1.0.{number}"),
            false,
            false,
            &[],
        ));
    }
    let full_page: String = format!("[{}]", entries.join(", "));
    for page in 1..=RELEASE_SEARCH_PAGES {
        rig.http
            .serve(&the_release_list_url(page), full_page.as_bytes());
    }
    let error = resolve_github(&rig.context(), &declaration, "o/r", None)
        .expect_err("a whole page budget of releases with no asset");
    let cap: String = format!(
        "stopped at its cap of {RELEASE_SEARCH_PAGES} pages ({} releases)",
        RELEASE_SEARCH_PAGES as usize * RELEASES_PER_PAGE
    );
    assert!(error.message().contains(&cap), "{error:?}");
    assert_eq!(
        rig.http.requests().len(),
        usize::try_from(RELEASE_SEARCH_PAGES).expect("the cap fits a length") + 1,
        "the newest release, then every page of the budget"
    );
}

#[test]
fn a_brand_new_downloaded_tool_resolves_with_no_lock_at_all() {
    let rig = Rig::new();
    let declaration = {
        let mut copy = rig.tool("pnpm").declaration;
        copy.request = Request::parse("github:o/r@latest").expect("parses");
        copy
    };
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json(
            "v2.0.0",
            &["tool-linux-amd64.tar.gz", "tool-linux-arm64.tar.gz"],
        )
        .as_bytes(),
    );
    let resolution =
        resolve_tool(&rig.context(), &declaration, None).expect("no previous lock row is needed");
    assert_eq!(resolution.version, "2.0.0");
    // The release names a glibc build per CPU and no musl or macOS build, so two of the five keys are recorded.
    assert_eq!(
        platforms(&resolution.artifacts),
        vec!["linux-arm64", "linux-x64"]
    );
}

/// What:
/// The step the refusal for a platform with no artifact row names,
/// worked out against a stand-in release:
/// the plan's request pinned to a version whose release does name `musl` builds gives both `musl` platforms a row,
/// where the newest release of the same repository left them out.
/// Why:
/// `src/toolchain/install_support/the_artifact_row_of_this_host.rs` tells a person to write such a version into the plan's
/// request and run the named `update`,
/// so a step a refusal prints is worth printing only if a resolution then fills the row;
/// the lock keeps an exact request's own rows without a lookup,
/// and a version the lock does not hold yet is looked up like any other request,
/// so the pin has to name a different version than the one the lock holds for the step to reach a release.
/// The release is a stand-in the fake network serves;
/// it is built by `release_json` from the names below and stands for no real repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newest = resolveTool(ctx, declarationAt('latest'), undefined);
/// expect(platforms(newest.artifacts)).toEqual(['linux-arm64', 'linux-x64']);
/// const current = { declaration: declarationAt('latest'), version: newest.version, artifacts: newest.artifacts };
/// const pinned = resolveTool(ctx, declarationAt('9.1.0'), current);
/// expect(platforms(pinned.artifacts)).toEqual(['linux-arm64', 'linux-arm64-musl', 'linux-x64', 'linux-x64-musl']);
/// ```
#[test]
fn a_pinned_version_whose_release_names_a_musl_build_gives_a_musl_platform_its_row() {
    let rig = Rig::new();
    // What: the newest release's plan entry, which is the sample lock's `pnpm` declaration with its request pointed at
    //  the stand-in repository `o/r`; the route and the bins are the sample's and do not decide a version.
    // Why: the request is what a resolver reads, and a stand-in release is served under `o/r` alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const atTheNewest = { ...rig.tool('pnpm').declaration, request: Request.parse('github:o/r@latest') };
    // ```
    let at_the_newest: Declaration = {
        let mut copy: Declaration = rig.tool("pnpm").declaration;
        copy.request = Request::parse("github:o/r@latest").expect("the newest request parses");
        copy
    };
    // What: the same plan entry with a version written into its request, which is the edit the refusal tells a person
    //  to make; `Request::parse` splits the origin from that version.
    // Why: the lock keeps the rows of a request it already holds, so a step that changed nothing would be kept as it is
    //  and never reach a release; a version the lock does not hold is looked up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const atThePin = { ...atTheNewest, request: Request.parse('github:o/r@9.1.0') };
    // ```
    let at_the_pin: Declaration = {
        let mut copy: Declaration = at_the_newest.clone();
        copy.request = Request::parse("github:o/r@9.1.0").expect("the pinned request parses");
        copy
    };
    // What: the glibc builds the newest release names for both CPUs, and no build whose name says `musl`.
    // Why: that is the state the refusal is printed for, so the same test shows the row missing and then appearing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newestNames = ['tool-1.0.0-linux-amd64.tar.gz', 'tool-1.0.0-linux-arm64.tar.gz'];
    // ```
    let names_of_the_newest: [&str; 2] = [
        "tool-1.0.0-linux-amd64.tar.gz",
        "tool-1.0.0-linux-arm64.tar.gz",
    ];
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v1.0.0", &names_of_the_newest).as_bytes(),
    );
    let newest: Resolution =
        resolve_tool(&rig.context(), &at_the_newest, None).expect("the newest release resolves");
    assert_eq!(newest.version, "1.0.0");
    assert_eq!(
        platforms(&newest.artifacts),
        vec!["linux-arm64", "linux-x64"],
        "the newest release names no musl build, so both musl keys are absent"
    );
    // What: the lock entry the pin is resolved against: the newest declaration, its version and its two rows.
    // Why: that is what the lock holds when the refusal is printed on a musl machine, so the step is carried out on the
    //  state that met it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = { declaration: atTheNewest, version: newest.version, artifacts: newest.artifacts };
    // ```
    let current: LockedTool = LockedTool {
        declaration: at_the_newest.clone(),
        version: newest.version.clone(),
        artifacts: newest.artifacts.clone(),
    };
    // What: a stand-in release at the pinned version whose asset names do say `musl` for both CPUs.
    // Why: this is the release the step's "a version whose release carries a build this platform can take" names, and
    //  the name is the only thing the chooser reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pinnedNames = ['tool-9.1.0-linux-amd64.tar.gz', 'tool-9.1.0-linux-arm64.tar.gz',
    //   'tool-9.1.0-linux-amd64-musl.tar.gz', 'tool-9.1.0-linux-arm64-musl.tar.gz'];
    // ```
    let names_of_the_pin: [&str; 4] = [
        "tool-9.1.0-linux-amd64.tar.gz",
        "tool-9.1.0-linux-arm64.tar.gz",
        "tool-9.1.0-linux-amd64-musl.tar.gz",
        "tool-9.1.0-linux-arm64-musl.tar.gz",
    ];
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/tags/v9.1.0",
        release_json("v9.1.0", &names_of_the_pin).as_bytes(),
    );
    let pinned: Resolution = resolve_tool(&rig.context(), &at_the_pin, Some(&current))
        .expect("the pinned version resolves");
    assert_eq!(pinned.version, "9.1.0");
    assert_eq!(
        platforms(&pinned.artifacts),
        vec![
            "linux-arm64",
            "linux-arm64-musl",
            "linux-x64",
            "linux-x64-musl"
        ],
        "the pinned release names a musl build for each CPU, so both musl keys are filled"
    );
    assert_eq!(
        row(&pinned.artifacts, "linux-x64-musl").url,
        "https://github.com/o/r/releases/download/v9.1.0/tool-9.1.0-linux-amd64-musl.tar.gz",
        "the musl key holds the build whose name says musl"
    );
    assert_eq!(
        row(&pinned.artifacts, "linux-x64").url,
        "https://github.com/o/r/releases/download/v9.1.0/tool-9.1.0-linux-amd64.tar.gz",
        "the glibc key still prefers the build whose name says no musl"
    );
}

/// What:
/// The test a control starts to run one lookup whose warning it reads,
/// named the way the test binary's own filter names it.
/// Why:
/// The line has to be read off the process's own standard error,
/// and the test binary is the only program that carries the fake network a lookup needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LOOKUP_WHOSE_WARNING_IS_READ = 'toolchain::update_resolve_tests::the_lookup_whose_warning_a_control_reads';
/// ```
const THE_LOOKUP_WHOSE_WARNING_IS_READ: &str =
    "toolchain::update_resolve_tests::the_lookup_whose_warning_a_control_reads";

/// What:
/// The fallback's warning reaches standard error,
/// not only the value `resolve_github_with_its_warnings` answers with.
/// Why:
/// The resolver hands its warnings to the crate's notice writer,
/// and a control that read only the returned value would hold the text while the program could still say nothing;
/// a person reading a nightly log learns about a fallback from this line and from nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = spawnSync(process.execPath, [testBinary, '--exact', THE_LOOKUP_WHOSE_WARNING_IS_READ, '--ignored', '--nocapture']).stderr.toString();
/// expect(said).toContain('chromapm: warning: github.com/o/r v2.9.0 lists no release asset at all');
/// ```
#[test]
fn the_warning_naming_the_skipped_release_reaches_standard_error() {
    // What: the test binary, started on the one lookup below.
    // Why: the line is written by that process's own notice writer rather than by anything this one could read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(process.execPath, [testBinary, '--exact', THE_LOOKUP_WHOSE_WARNING_IS_READ, '--ignored', '--test-threads=1', '--nocapture'], { encoding: 'utf8' });
    // ```
    let output: std::process::Output =
        std::process::Command::new(std::env::current_exe().expect("the test binary's own path"))
            .arg("--exact")
            .arg(THE_LOOKUP_WHOSE_WARNING_IS_READ)
            .arg("--ignored")
            .arg("--test-threads=1")
            // What: `--nocapture` keeps the harness from taking the child's standard error for its own report.
            // Why: a captured line is printed only when the child fails, and this child is expected to succeed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // childArguments.push('--nocapture');
            // ```
            .arg("--nocapture")
            .output()
            .expect("start the lookup whose warning is read");
    assert!(
        output.status.success(),
        "the lookup resolved every tool and said its warning: {output:?}"
    );
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        said.contains("chromapm: warning: github.com/o/r v2.9.0 lists no release asset at all"),
        "the line names the release it walked past: {said}"
    );
    assert!(
        said.contains("is v2.8.0") && said.contains("version 2.8.0"),
        "and the release and version it answered with: {said}"
    );
}

/// What:
/// The lookup the control above reads the warning of:
/// one unpinned request whose newest release carries no file,
/// with the older release that carries the Linux archives served beside it.
/// Why:
/// This test refuses rather than passes when the fallback did not answer with the older release,
/// so the line the control reads is the line of a lookup that worked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the lookup whose warning a control reads', () => {
///   expect(resolveGithub(ctx, declaration, 'o/r', undefined).version).toBe('2.8.0');
/// });
/// ```
#[test]
#[ignore = "a fixture a control starts: it runs one lookup and says its warning"]
fn the_lookup_whose_warning_a_control_reads() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/latest",
        release_json("v2.9.0", &[]).as_bytes(),
    );
    let page: String = the_release_list_url(1);
    rig.http.serve(
        &page,
        format!(
            "[{}, {}]",
            a_listed_release("v2.9.0", false, false, &[]),
            a_listed_release("v2.8.0", false, false, &["tool-2.8.0-linux-x64.tar.gz"])
        )
        .as_bytes(),
    );
    let resolution = resolve_github(&rig.context(), &declaration, "o/r", None)
        .expect("the older release carries the archive");
    assert_eq!(resolution.version, "2.8.0");
}

#[test]
fn an_exact_github_pin_gains_a_new_platform_row_and_keeps_the_rows_it_held() {
    let mut rig = Rig::new();
    let mut declaration = github_declaration(&mut rig, None);
    declaration.request = Request::parse("github:o/r@1.0.0").expect("the exact request parses");
    let old_artifact = |platform: &str| {
        return Artifact {
            url: format!("https://example.invalid/old-{platform}.tar.gz"),
            sha256: sha256_hex(platform.as_bytes()),
        };
    };
    let current = LockedTool {
        declaration: declaration.clone(),
        version: "1.0.0".to_string(),
        artifacts: vec![
            ("linux-arm64".to_string(), old_artifact("linux-arm64")),
            (
                "linux-arm64-musl".to_string(),
                old_artifact("linux-arm64-musl"),
            ),
            ("linux-x64".to_string(), old_artifact("linux-x64")),
            ("linux-x64-musl".to_string(), old_artifact("linux-x64-musl")),
        ],
    };
    declaration.options.asset = Some("tool-*".to_string());
    let names = [
        "tool-1.0.0-linux-x64.tar.gz",
        "tool-1.0.0-linux-arm64.tar.gz",
        "tool-1.0.0-macos-arm64.tar.gz",
    ];
    rig.http.serve(
        "https://api.github.com/repos/o/r/releases/tags/v1.0.0",
        release_json("v1.0.0", &names).as_bytes(),
    );
    let resolution = resolve_tool(&rig.context(), &declaration, Some(&current)).expect("resolved");
    assert_eq!(resolution.version, "1.0.0");
    assert_eq!(platforms(&resolution.artifacts), PLATFORMS.to_vec());
    assert_eq!(
        row(&resolution.artifacts, "macos-arm64").url,
        "https://github.com/o/r/releases/download/v1.0.0/tool-1.0.0-macos-arm64.tar.gz"
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-x64-musl").url,
        "https://example.invalid/old-linux-x64-musl.tar.gz",
        "a pre-guard row the lock held is kept beside the rows the release now gives"
    );
}

/// What:
/// The chooser asked about a `chromapm` release whose assets are named as `.github/workflows/cargo-publish.yml` names them
/// picks the `aarch64-apple-darwin` archive for `macos-arm64`,
/// leaves the checksums file and the Intel Mac archive out,
/// and the resolver records that row beside the four Linux rows.
/// Why:
/// The release now ships the macOS arm64 archive,
/// and the lock gains a `macos-arm64` row only when the resolver chooses
/// that archive name;
/// `AGENTS.md` rule `IMB` forbids an Intel Mac row.
/// The release assets are named as the workflow names them;
/// the fake network serves a stand-in release object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = ['monochromatic-chromapm-0.3.0-alpha.8-...', ...];
/// expect(pickAsset(names, 'macos-arm64')).toBe('monochromatic-chromapm-0.3.0-alpha.8-aarch64-apple-darwin.tar.gz');
/// expect(resolveGithub(tagPrefix)).toContain('macos-arm64');
/// ```
#[test]
fn the_chromapm_release_assets_choose_and_record_the_macos_arm64_archive() {
    let tag: &str = "monochromatic-chromapm-v0.3.0-alpha.8";
    let names: [&str; 7] = [
        "monochromatic-chromapm-0.3.0-alpha.8-x86_64-unknown-linux-gnu.tar.gz",
        "monochromatic-chromapm-0.3.0-alpha.8-aarch64-unknown-linux-gnu.tar.gz",
        "monochromatic-chromapm-0.3.0-alpha.8-x86_64-unknown-linux-musl.tar.gz",
        "monochromatic-chromapm-0.3.0-alpha.8-aarch64-unknown-linux-musl.tar.gz",
        "monochromatic-chromapm-0.3.0-alpha.8-aarch64-apple-darwin.tar.gz",
        "monochromatic-chromapm-0.3.0-alpha.8-x86_64-apple-darwin.tar.gz",
        "monochromatic-chromapm-0.3.0-alpha.8-sha256sums.txt",
    ];
    let assets = assets_of(&names);
    let picked = pick_asset(
        &assets,
        "macos-arm64",
        None,
        "Aquaticats/Monochromatic",
        tag,
    )
    .expect("no tie")
    .expect("the macOS arm64 archive");
    assert_eq!(picked["name"], names[4]);
    let intel_only = assets_of(&[names[5], names[6], names[0]]);
    assert!(
        pick_asset(
            &intel_only,
            "macos-arm64",
            None,
            "Aquaticats/Monochromatic",
            tag
        )
        .expect("no tie")
        .is_none(),
        "an Intel Mac archive and the checksums file give macos-arm64 no row"
    );
    let mut rig = Rig::new();
    let mut declaration = github_declaration(&mut rig, None);
    declaration.request =
        Request::parse("github:Aquaticats/Monochromatic@latest").expect("the request parses");
    declaration.options.tag_prefix = Some("monochromatic-chromapm-v".to_string());
    rig.http.serve(
        format!("https://api.github.com/repos/o/r/releases/tags/{tag}").as_str(),
        release_json(tag, &names).as_bytes(),
    );
    let resolution = resolve_github(&rig.context(), &declaration, "o/r", Some("0.3.0-alpha.8"))
        .expect("the release resolves");
    assert_eq!(resolution.version, "0.3.0-alpha.8");
    assert_eq!(platforms(&resolution.artifacts), PLATFORMS.to_vec());
    assert_eq!(
        row(&resolution.artifacts, "macos-arm64").url,
        format!(
            "https://github.com/o/r/releases/download/{tag}/{}",
            names[4]
        )
    );
    assert_eq!(
        row(&resolution.artifacts, "macos-arm64").sha256,
        sha256_hex(names[4].as_bytes())
    );
}

#[test]
fn the_chooser_adds_macos_arm64_and_refuses_intel_and_a_mac_name_with_no_cpu() {
    let names = [
        "tool-1.3.0-aarch64-apple-darwin.tar.gz",
        "tool-1.3.0-x86_64-apple-darwin.tar.gz",
        "tool-1.3.0-universal-apple-darwin.tar.gz",
        "tool-1.3.0-linux-x64.tar.gz",
    ];
    let assets = assets_of(&names);
    let picked = pick_asset(&assets, "macos-arm64", None, "o/r", "v1.3.0")
        .expect("no tie")
        .expect("a macos asset");
    assert_eq!(picked["name"], "tool-1.3.0-aarch64-apple-darwin.tar.gz");
    let caddy = assets_of(&[
        "caddy_2.11.9_mac_arm64.tar.gz",
        "caddy_2.11.9_mac_amd64.tar.gz",
        "caddy_2.11.9_linux_arm64.tar.gz",
    ]);
    assert_eq!(
        pick_asset(&caddy, "macos-arm64", None, "o/r", "v1")
            .expect("no tie")
            .expect("the mac arm64 asset")["name"],
        "caddy_2.11.9_mac_arm64.tar.gz"
    );
    let universal = assets_of(&[
        "cmake-4.5.2-macos-universal.tar.gz",
        "cmake-4.5.2-macos10.10-universal.tar.gz",
        "cmake-4.5.2-linux-aarch64.tar.gz",
    ]);
    assert_eq!(
        pick_asset(&universal, "macos-arm64", None, "o/r", "v1")
            .expect("no tie")
            .expect("the universal macos asset")["name"],
        "cmake-4.5.2-macos-universal.tar.gz"
    );
    let intel = assets_of(&["tools-macos-x86_64.tar.gz", "tools-macos-intel.tar.gz"]);
    assert!(
        pick_asset(&intel, "macos-arm64", None, "o/r", "v1")
            .expect("no tie")
            .is_none(),
        "an Intel mac asset is never chosen for macos-arm64"
    );
    let unnamed = assets_of(&["marksman-macos"]);
    assert!(
        pick_asset(&unnamed, "macos-arm64", None, "o/r", "v1")
            .expect("no tie")
            .is_none(),
        "a mac asset whose name says no CPU is not guessed to be Apple silicon"
    );
}

//endregion github

/// An incomplete row with a higher build number is skipped,
/// not treated as the answer:
/// a complete lower-build row already found for the subdir still resolves the platform,
/// where the old `?` inside the accumulator threw it away and failed the whole platform.
#[test]
fn conda_keeps_a_complete_lower_build_row_when_a_higher_build_row_is_incomplete() {
    let rig = Rig::new();
    rig.http.serve(
        "https://api.anaconda.org/package/conda-forge/bubblewrap",
        b"{\"latest_version\": \"0.13.1\", \"files\": [\
          {\"version\": \"0.13.1\", \"basename\": \"linux-64/bubblewrap-0.13.1-h0_0.conda\", \"sha256\": \"a1\", \"attrs\": {\"subdir\": \"linux-64\", \"build_number\": 0}}, \
          {\"version\": \"0.13.1\", \"attrs\": {\"subdir\": \"linux-64\", \"build_number\": 2}}, \
          {\"version\": \"0.13.1\", \"basename\": \"linux-aarch64/bubblewrap-0.13.1-h0_0.conda\", \"sha256\": \"b1\", \"attrs\": {\"subdir\": \"linux-aarch64\", \"build_number\": 0}}]}",
    );
    let resolution = resolve_conda(&rig.context(), "bubblewrap", None)
        .expect("the complete row resolves the platform");
    assert_eq!(row(&resolution.artifacts, "linux-x64").sha256, "a1");
    assert_eq!(row(&resolution.artifacts, "linux-arm64").sha256, "b1");
}

/// A digest of another algorithm is not recorded as the artifact SHA-256:
/// the file is hashed instead,
/// so the lock row can verify at install time.
#[test]
fn a_non_sha256_asset_digest_falls_back_to_hashing_the_download() {
    let rig = Rig::new();
    let url = "https://github.com/o/r/releases/download/v1/tool.tar.gz";
    rig.http.serve(url, b"the bytes");
    let other: Value =
        serde_json::from_str("{\"name\": \"tool.tar.gz\", \"digest\": \"sha384:abcd\"}")
            .expect("a value");
    assert_eq!(
        asset_digest(&rig.context(), &other, url).expect("hashed"),
        sha256_hex(b"the bytes")
    );
    let none: Value =
        serde_json::from_str("{\"name\": \"tool.tar.gz\", \"digest\": \"\"}").expect("a value");
    assert_eq!(
        asset_digest(&rig.context(), &none, url).expect("hashed"),
        sha256_hex(b"the bytes")
    );
    let recorded: Value =
        serde_json::from_str("{\"name\": \"tool.tar.gz\", \"digest\": \"sha256:abc\"}")
            .expect("a value");
    assert_eq!(
        asset_digest(&rig.context(), &recorded, url).expect("recorded"),
        "abc"
    );
}

/// A tag is one URL path segment:
/// characters such as `#`,
/// `?` and `%` are percent-encoded,
/// so the request cannot lose its path at a fragment
/// or ask for a different tag,
/// and `+` is encoded too because a path treats it literally.
#[test]
fn a_release_tag_is_percent_encoded_as_one_path_segment() {
    let rig = Rig::new();
    let url = "https://api.github.com/repos/o/r/releases/tags/v1.0%231%2B2";
    rig.http.serve(url, b"{\"tag_name\": \"v1.0#1+2\"}");
    let release =
        release_by_tag(&rig.context(), "o/r", "v1.0#1+2").expect("the encoded tag resolves");
    assert_eq!(release["tag_name"], "v1.0#1+2");
    assert_eq!(rig.http.requests(), vec![url.to_string()]);
}

/// A checksum file that could not be read is named in the error,
/// with the reason its fetch gave,
/// and never reported as a file that lacks the archive.
#[test]
fn a_node_checksum_fetch_failure_is_named_and_never_reads_as_a_missing_row() {
    let rig = Rig::new();
    rig.http.fail(
        "https://unofficial-builds.nodejs.org/download/release/v1.0.0/SHASUMS256.txt",
        "connection refused",
    );
    let error = resolve_node(&rig.context(), Some("1.0.0")).expect_err("no checksum rows");
    let message: &str = error.message();
    assert!(
        message.contains("could not be read"),
        "the fetch that failed is named as one: {message}"
    );
    assert!(
        message.contains("HTTP 404"),
        "the primary host's non-2xx status is named: {message}"
    );
    assert!(
        message.contains("connection refused"),
        "the other file's failed fetch is named too: {message}"
    );
    assert!(
        !message.contains("has no row for"),
        "a file nobody read is never said to lack the archive: {message}"
    );
}

/// What:
/// A release appears ahead of the tag named by `releases/latest`.
/// Why:
/// A list published between the requests must not move a fallback forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serveLatest("v2.9.0", []);
/// serveList(["v3.0.0", "v2.9.0", "v2.8.0"]);
/// expect(resolve().version).toBe("2.8.0");
/// ```
#[test]
fn an_unprefixed_fallback_starts_after_the_selected_release() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    let latest: &str = "https://api.github.com/repos/o/r/releases/latest";
    rig.http
        .serve(latest, release_json("v2.9.0", &[]).as_bytes());
    let list = [
        a_listed_release("v3.1.0", false, false, &[]),
        a_listed_release("v3.0.0", false, false, &["tool-3.0.0-linux-x64.tar.gz"]),
        a_listed_release("v2.9.0", false, false, &[]),
        a_listed_release("v2.8.0", false, false, &["tool-2.8.0-linux-x64.tar.gz"]),
    ];
    rig.http.serve(
        &the_release_list_url(1),
        format!("[{}]", list.join(", ")).as_bytes(),
    );
    let (resolution, warnings) =
        resolve_github_with_its_warnings(&rig.context(), &declaration, "o/r", None)
            .expect("an archive follows the tag GitHub selected");
    assert_eq!(resolution.version, "2.8.0");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("v2.9.0 lists no release asset at all"));
    assert!(!warnings[0].contains("v3."), "{warnings:?}");
}

/// What:
/// The release list no longer contains the release GitHub selected.
/// Why:
/// Without its position even a matching archive cannot establish which release is older.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serveLatest("v2.9.0", []);
/// serveList(["v3.0.0"]);
/// expect(resolve).toThrow(/v2\.9\.0/);
/// ```
#[test]
fn an_unprefixed_fallback_requires_the_selected_tag_in_the_list() {
    let mut rig = Rig::new();
    let declaration = github_declaration(&mut rig, None);
    let latest: &str = "https://api.github.com/repos/o/r/releases/latest";
    rig.http
        .serve(latest, release_json("v2.9.0", &[]).as_bytes());
    let release = a_listed_release("v3.0.0", false, false, &["tool-3.0.0-linux-x64.tar.gz"]);
    rig.http
        .serve(&the_release_list_url(1), format!("[{release}]").as_bytes());
    let error = resolve_github(&rig.context(), &declaration, "o/r", None)
        .expect_err("no release could be shown to follow v2.9.0");
    assert!(error.message().contains("v2.9.0"), "{error:?}");
    assert!(error.message().contains("could not establish"), "{error:?}");
    assert!(
        !error.message().contains("no release that carries"),
        "{error:?}"
    );
}

/// The owned response and a borrowed response must replace the same invalid text.
#[test]
fn an_owned_registry_response_keeps_the_same_replacement_characters() {
    let http = FakeHttp::new();
    let url = "https://example.invalid/metadata";
    http.serve(url, b"\"a\xC0\x80b\"");
    let raw = super::http::HttpGet::get(&http, url, &[], 1024).expect("metadata");
    let decoded = super::update_resolve::registry_json(&http, url, &[]).expect("JSON");
    assert_eq!(raw.text(), "\"a��b\"");
    assert_eq!(decoded.as_str(), Some("a��b"));
}

#[test]
fn the_session_manager_plugin_reads_latest_version_and_hashes_each_architecture_once() {
    let rig = Rig::new();
    rig.http.serve(
        "https://s3.amazonaws.com/session-manager-downloads/plugin/latest/VERSION",
        b"1.2.936.0",
    );
    rig.http.serve(
        "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_64bit/session-manager-plugin.deb",
        b"x86 package",
    );
    rig.http.serve(
        "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_arm64/session-manager-plugin.deb",
        b"arm package",
    );
    let resolution = resolve_session_manager_plugin(&rig.context(), None).expect("resolved");
    assert_eq!(resolution.version, "1.2.936.0");
    assert_eq!(platforms(&resolution.artifacts), LINUX_PLATFORMS.to_vec());
    assert_eq!(
        row(&resolution.artifacts, "linux-x64-musl").sha256,
        sha256_hex(b"x86 package")
    );
    assert_eq!(
        row(&resolution.artifacts, "linux-arm64").sha256,
        sha256_hex(b"arm package")
    );
    assert!(
        row(&resolution.artifacts, "linux-x64")
            .url
            .contains("/1.2.936.0/ubuntu_64bit/session-manager-plugin.deb")
    );
    assert!(
        row(&resolution.artifacts, "linux-arm64-musl")
            .url
            .contains("/1.2.936.0/ubuntu_arm64/session-manager-plugin.deb")
    );
    let downloads: Vec<String> = rig
        .http
        .requests()
        .into_iter()
        .filter(|url| return url.ends_with(".deb"))
        .collect();
    assert_eq!(
        downloads.len(),
        2,
        "one download per distinct URL: {downloads:?}"
    );
}

#[test]
fn the_session_manager_plugin_exact_version_skips_the_latest_file() {
    let rig = Rig::new();
    rig.http.serve(
        "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.900.0/ubuntu_64bit/session-manager-plugin.deb",
        b"x86 package",
    );
    rig.http.serve(
        "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.900.0/ubuntu_arm64/session-manager-plugin.deb",
        b"arm package",
    );
    let resolution =
        resolve_session_manager_plugin(&rig.context(), Some("1.2.900.0")).expect("resolved");
    assert_eq!(resolution.version, "1.2.900.0");
    assert!(
        rig.http
            .requests()
            .iter()
            .all(|url| return !url.ends_with("/VERSION")),
        "the exact version reads no latest file"
    );
}
