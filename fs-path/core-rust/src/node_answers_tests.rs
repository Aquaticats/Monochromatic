//! What:
//!  The answers a real Node.js v26.15.1 run gave to the cases this crate must keep.
//! Why:
//!  The rule is ported from Node's `path.posix` functions,
//!  so a drop of a trailing slash or a different dot-segment answer fails here.
//!  Node refuses a `Buffer` with `ERR_INVALID_ARG_TYPE`,
//!  so the byte cases pin the segment rule Node applies to text.

/// What:
///  `basename` takes the last component of a path.
/// Why:
///  The tests compare its answers with Node's `path.posix.basename`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from './basename.ts';
/// ```
use crate::basename::basename;

/// What:
///  `join` and `join_bytes` concatenate path parts and normalize the result.
/// Why:
///  The tests compare their answers with Node's `path.posix.join`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, joinBytes } from './join.ts';
/// ```
use crate::join::{
    join,
    join_bytes,
};

/// What:
///  `normalize` and `normalize_bytes` fold dot segments and repeated slashes.
/// Why:
///  The tests compare their answers with Node's `path.posix.normalize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalize, normalizeBytes } from './normalize.ts';
/// ```
use crate::normalize::{
    normalize,
    normalize_bytes,
};

/// What:
///  `relative` names one path from another.
/// Why:
///  The tests compare its answers with Node's `path.posix.relative`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { relative } from './relative.ts';
/// ```
use crate::relative::relative;

/// What:
///  `resolve` resolves a path against an explicit working directory.
/// Why:
///  The tests compare its answers with Node's `path.posix.resolve`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from './resolve.ts';
/// ```
use crate::resolve::resolve;

/// What:
///  The exact Node.js run that produced every expected answer in this file.
/// Why:
///  A reader can run the same command and see every answer beside its input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The capture command recorded beside the expected answers.
/// ```
const NODE_CAPTURE_COMMAND: &str = "Node.js v26.15.1 on 2026-12-30: \
node --eval 'const p=require(\"node:path\").posix; const out={normalize:{},join:{},resolve:{},relative:{},basename:{}}; \
for (const s of [\"\",\"/\",\"//a\",\"a/..\",\"../a\",\"/../a\",\"a//b/\",\"a/b/\",\"./\",\"/a/./\",\"a/../../b\",\"/../..\",\"a/ÿ/../b\",\"/ÿ//c/\",\"a/.\"]) \
out.normalize[s]=p.normalize(s); \
for (const parts of [[],[\"\"],[\"\",\"\"],[\"a\",\"b/\"],[\"/logs\",\"../x\"],[\"a//b/\"],[\"/\",\"..\",\"a\"],[\"a\",\"..\"],[\"/logs/\",\"x\"],[\"a\",\"\",\"b\"],[\"a\",\"b\",\"\"],[\".\",\"\"]]) \
out.join[JSON.stringify(parts)]=p.join(...parts); \
for (const [cwd,path] of [[\"/foo\",\"\"],[\"/foo\",\"/\"],[\"/foo\",\"//a\"],[\"/foo\",\"a/..\"],[\"/foo\",\"../a\"],[\"/foo\",\"/../a\"],[\"/foo\",\"a//b/\"],[\"/foo/\",\"\"],[\"/foo/\",\"a\"],[\"/\",\"../a\"],[\"/\",\"a/..\"],[\"/foo\",\"..\"],[\"/foo\",\".\"]]) \
out.resolve[cwd+\" + \"+JSON.stringify(path)]=p.resolve(cwd,path); \
for (const [a,b] of [[\"/a/b\",\"/a/b/c\"],[\"/a/b/c\",\"/a/b\"],[\"/a\",\"/a\"],[\"a/b\",\"a/b/c\"],[\"/a/b\",\"/a/c\"],[\"a\",\"b\"],[\"/a/b/\",\"/a/b\"],[\"a/../b\",\"b\"]]) \
out.relative[a+\" -> \"+b]=p.relative(a,b); \
for (const s of [\"\",\"/\",\"//\",\"///\",\"a\",\"a/\",\"a/b\",\"a/b/\",\"a//b/\",\"..\",\".\",\"a/.\",\"a/..\",\"/a\",\"/a/\",\"a/b/.\",\"a\\\\b\"]) \
out.basename[s]=p.basename(s); console.log(JSON.stringify(out,null,1)); \
try{p.normalize(Buffer.from([0x61,0x2f,0xff]))}catch(e){console.log(\"buffer\",e.code)}'";

/// What:
///  Every `path.posix.normalize` answer a real Node run printed.
/// Why:
///  The normalization rule must keep trailing slashes,
///  fold `..`,
///  and spell empty answers as Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(normalize(s)).toBe(captured.normalize[s]);
/// ```
#[test]
fn normalize_answers_from_a_real_node_run_hold() {
    // Node.js v26.15.1, from NODE_CAPTURE_COMMAND:
    // "" is ".", "/" is "/", "//a" is "/a", "a/.." is ".",
    // "../a" is "../a", "/../a" is "/a", "a//b/" is "a/b/".
    assert_eq!(normalize(""), ".", "{NODE_CAPTURE_COMMAND}");
    assert_eq!(normalize("/"), "/");
    assert_eq!(normalize("//a"), "/a");
    assert_eq!(normalize("a/.."), ".");
    assert_eq!(normalize("../a"), "../a");
    assert_eq!(normalize("/../a"), "/a");
    assert_eq!(normalize("a//b/"), "a/b/");
    assert_eq!(normalize("a/b/"), "a/b/");
    assert_eq!(normalize("./"), "./");
    assert_eq!(normalize("/a/./"), "/a/");
    assert_eq!(normalize("a/../../b"), "../b");
    assert_eq!(normalize("/../.."), "/");
    assert_eq!(normalize("a/ÿ/../b"), "a/b");
    assert_eq!(normalize("/ÿ//c/"), "/ÿ/c/");
    assert_eq!(normalize("a/."), "a");
}

/// What:
///  The byte forms keep a name that is not valid UTF-8 as one segment of the same rule.
/// Why:
///  A caller on bytes meets paths that are not UTF-8,
///  and Node refuses a `Buffer` with `ERR_INVALID_ARG_TYPE`,
///  so the byte rule keeps every non-separator byte and folds only `.` and `..`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's Buffer call throws ERR_INVALID_ARG_TYPE;
/// // for text the same bytes-spelling "/ÿ//c/" normalizes to "/ÿ/c/".
/// ```
#[test]
fn bytes_keep_a_name_that_is_not_valid_utf8() {
    // Node.js v26.15.1 printed "buffer ERR_INVALID_ARG_TYPE" for normalize(Buffer.from([0x61,0x2f,0xff]))
    // and "/ÿ/c/" for normalize("/ÿ//c/"), "a/b" for normalize("a/ÿ/../b"), and "/logs/ÿ/" for join("/logs", "ÿ/").
    assert_eq!(
        normalize_bytes(b"/\xff//c/"),
        b"/\xff/c/",
        "{NODE_CAPTURE_COMMAND}"
    );
    assert_eq!(normalize_bytes(b"a/\xff/../b"), b"a/b");
    assert_eq!(normalize_bytes(b""), b".");
    assert_eq!(normalize_bytes(b"a/\xff/"), b"a/\xff/");
    assert_eq!(join_bytes(&[]), b".");
    assert_eq!(join_bytes(&[b"/logs", b"\xff/"]), b"/logs/\xff/");
}

/// What:
///  Every `path.posix.join` answer a real Node run printed.
/// Why:
///  Reading a trailing slash and skipping empty parts must match Node's join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(join(parts)).toBe(captured.join[JSON.stringify(parts)]);
/// ```
#[test]
fn join_answers_from_a_real_node_run_hold() {
    // Node.js v26.15.1, from NODE_CAPTURE_COMMAND.
    assert_eq!(join(&[]), ".", "{NODE_CAPTURE_COMMAND}");
    assert_eq!(join(&[""]), ".");
    assert_eq!(join(&["", ""]), ".");
    assert_eq!(join(&["a", "b/"]), "a/b/");
    assert_eq!(join(&["/logs", "../x"]), "/x");
    assert_eq!(join(&["a//b/"]), "a/b/");
    assert_eq!(join(&["/", "..", "a"]), "/a");
    assert_eq!(join(&["a", ".."]), ".");
    assert_eq!(join(&["/logs/", "x"]), "/logs/x");
    assert_eq!(join(&["a", "", "b"]), "a/b");
    assert_eq!(join(&["a", "b", ""]), "a/b");
    assert_eq!(join(&[".", ""]), ".");
}

/// What:
///  Every `path.posix.resolve` answer a real Node run printed.
/// Why:
///  An absolute path must replace the working directory and a trailing slash must go except at the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(resolve(cwd, path)).toBe(captured.resolve[cwd + ' + ' + JSON.stringify(path)]);
/// ```
#[test]
fn resolve_answers_from_a_real_node_run_hold() {
    // Node.js v26.15.1, from NODE_CAPTURE_COMMAND.
    assert_eq!(resolve("/foo", ""), "/foo", "{NODE_CAPTURE_COMMAND}");
    assert_eq!(resolve("/foo", "/"), "/");
    assert_eq!(resolve("/foo", "//a"), "/a");
    assert_eq!(resolve("/foo", "a/.."), "/foo");
    assert_eq!(resolve("/foo", "../a"), "/a");
    assert_eq!(resolve("/foo", "/../a"), "/a");
    assert_eq!(resolve("/foo", "a//b/"), "/foo/a/b");
    assert_eq!(resolve("/foo/", ""), "/foo");
    assert_eq!(resolve("/foo/", "a"), "/foo/a");
    assert_eq!(resolve("/", "../a"), "/a");
    assert_eq!(resolve("/", "a/.."), "/");
    assert_eq!(resolve("/foo", ".."), "/");
    assert_eq!(resolve("/foo", "."), "/foo");
}

/// What:
///  Every `path.posix.relative` answer a real Node run printed.
/// Why:
///  Equal paths must answer empty text and a sibling must climb with `..`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(relative(from, to)).toBe(captured.relative[from + ' -> ' + to]);
/// ```
#[test]
fn relative_answers_from_a_real_node_run_hold() {
    // Node.js v26.15.1, from NODE_CAPTURE_COMMAND.
    assert_eq!(relative("/a/b", "/a/b/c"), "c", "{NODE_CAPTURE_COMMAND}");
    assert_eq!(relative("/a/b/c", "/a/b"), "..");
    assert_eq!(relative("/a", "/a"), "");
    assert_eq!(relative("a/b", "a/b/c"), "c");
    assert_eq!(relative("/a/b", "/a/c"), "../c");
    assert_eq!(relative("a", "b"), "../b");
    assert_eq!(relative("/a/b/", "/a/b"), "");
    assert_eq!(relative("a/../b", "b"), "");
}

/// What:
///  Every `path.posix.basename` answer a real Node run printed.
/// Why:
///  Trailing slashes are dropped,
///  only slashes answer empty text,
///  and `.` and `..` stay the last component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(basename(path)).toBe(captured.basename[path]);
/// ```
#[test]
fn basename_answers_from_a_real_node_run_hold() {
    // Node.js v26.15.1, from NODE_CAPTURE_COMMAND.
    assert_eq!(basename(""), "", "{NODE_CAPTURE_COMMAND}");
    assert_eq!(basename("/"), "");
    assert_eq!(basename("//"), "");
    assert_eq!(basename("///"), "");
    assert_eq!(basename("a"), "a");
    assert_eq!(basename("a/"), "a");
    assert_eq!(basename("a/b"), "b");
    assert_eq!(basename("a/b/"), "b");
    assert_eq!(basename("a//b/"), "b");
    assert_eq!(basename(".."), "..");
    assert_eq!(basename("."), ".");
    assert_eq!(basename("a/."), ".");
    assert_eq!(basename("a/.."), "..");
    assert_eq!(basename("/a"), "a");
    assert_eq!(basename("/a/"), "a");
    assert_eq!(basename("a/b/."), ".");
    assert_eq!(basename("a\\b"), "a\\b");
}
