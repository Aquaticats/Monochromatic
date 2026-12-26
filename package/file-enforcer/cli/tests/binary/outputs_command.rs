//! What:
//!  The binary test for `outputs`:
//! it lists every generated path with its rule,
//! kind and whole-file flag,
//! and it writes nothing.
//! Why:
//!  Another package reads this list instead of calling `explain` per file,
//! so the event shape and the untouched tree are the contract.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe("the outputs command", () => { it("lists generated paths and writes nothing", () => { ... }); });
//! ```

use crate::support::{
    Harness,
    count_code,
};
use serde_json::Value;

/// What:
///  The config the outputs test drives:
///  a whole-file rule (`concat`),
///  a rule that owns only keys (`json-keys`),
///  a `mode-only` rule,
///  and one `mirror` rule with two outputs.
/// Why:
///  Each shape has its own expected `kind` and `wholeFile` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIG = JSON.stringify({ rules: [...] });
/// ```
const CONFIG: &str = r#"{"rules": [
    {"kind": "concat", "id": "claude", "output": "CLAUDE.md", "parts": ["body\n"]},
    {"kind": "json-keys", "id": "package-metadata", "manifests": ["pkg/package.json"],
     "edits": [{"guard": ["repository"], "path": ["repository", "type"], "value": "git"}]},
    {"kind": "mode-only", "id": "local-mode", "path": "secret.local.txt", "mode": "0600"},
    {"kind": "mirror", "id": "skills", "from": "src-skills", "to": "dst-skills"}]}"#;

/// What:
///  The outputs line naming one path,
///  or a panic showing every line that was printed.
/// Why:
///  Assertions address lines by path,
///  since the stream is sorted by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineFor(lines: object[], path: string): object {
///   const found = lines.find((line) => line.path === path);
///   if (!found) throw new Error(`no outputs line for ${path}: ${JSON.stringify(lines)}`);
///   return found;
/// }
/// ```
fn line_for<'a>(
    lines: &'a [Value],
    path: &str,
) -> &'a Value {
    for line in lines {
        if line["path"] == path {
            return line;
        }
    }
    panic!("no outputs line for {path}: {lines:?}");
}

#[test]
fn outputs_lists_every_generated_path_and_writes_nothing() {
    let harness = Harness::new();
    harness.write("file-enforcer.config.jsonc", CONFIG);
    // A stale whole-file output proves the command reports drift and leaves the file as it is.
    harness.write("CLAUDE.md", "stale\n");
    // A conforming manifest plans no write, yet its rule still owns keys in it.
    let conforming =
        "{\n  \"name\": \"pkg\",\n  \"repository\": {\n    \"type\": \"git\"\n  }\n}\n";
    harness.write("pkg/package.json", conforming);
    harness.write("src-skills/a.md", "a\n");
    harness.write("src-skills/b.md", "b\n");
    let (code, lines) = harness.run(&["outputs"]);
    assert_eq!(code, 0, "{lines:?}");
    assert_eq!(count_code(&lines, "generated-path"), 5, "{lines:?}");
    assert_eq!(lines.len(), 5, "only generated-path lines: {lines:?}");
    for line in &lines {
        assert_eq!(line["type"], "outputs", "{line}");
        assert_eq!(line["code"], "generated-path", "{line}");
    }
    let claude = line_for(&lines, "CLAUDE.md");
    assert_eq!(
        (&claude["rule"], &claude["kind"], &claude["wholeFile"]),
        (
            &Value::from("claude"),
            &Value::from("concat"),
            &Value::from(true)
        ),
        "{claude}"
    );
    let manifest = line_for(&lines, "pkg/package.json");
    assert_eq!(
        (&manifest["rule"], &manifest["kind"], &manifest["wholeFile"]),
        (
            &Value::from("package-metadata"),
            &Value::from("json-keys"),
            &Value::from(false)
        ),
        "{manifest}"
    );
    let mode = line_for(&lines, "secret.local.txt");
    assert_eq!(
        (&mode["rule"], &mode["kind"], &mode["wholeFile"]),
        (
            &Value::from("local-mode"),
            &Value::from("mode-only"),
            &Value::from(false)
        ),
        "{mode}"
    );
    for path in ["dst-skills/a.md", "dst-skills/b.md"] {
        let copied = line_for(&lines, path);
        assert_eq!(
            (&copied["rule"], &copied["kind"], &copied["wholeFile"]),
            (
                &Value::from("skills"),
                &Value::from("mirror"),
                &Value::from(true)
            ),
            "{copied}"
        );
    }
    // Nothing was written: the stale file stays stale, the conforming manifest stays byte for byte,
    // and the missing outputs and the mode-only path stay absent.
    assert_eq!(harness.read("CLAUDE.md"), "stale\n");
    assert_eq!(harness.read("pkg/package.json"), conforming);
    assert!(!harness.repo.path().join("secret.local.txt").exists());
    assert!(!harness.repo.path().join("dst-skills").exists());
}
