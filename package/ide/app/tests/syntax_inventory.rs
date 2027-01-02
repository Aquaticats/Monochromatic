//! Every language measured in the repository is recognized and painted by the bundled runtime.
//! Paths mirror real repository file shapes;
//!  the selection evidence is recorded in `doc/planning/slint-ide-runtime-languages.md`.

use monochromatic_empty_home as _;

/// What:
///  `mod syntax_support;` compiles the sibling file `syntax_support/mod.rs` into this
///       test program as a module named `syntax_support`.
/// Why:
///   Cargo builds each file in `tests/` as its own program,
///  so shared helpers are included as a module rather than imported from a package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as syntaxSupport from './syntax_support/mod';
/// ```
mod syntax_support;

/// The one shared assertion:
///  recognized language plus one painted fragment.
use syntax_support::assert_reads_as;

/// What:
///  `#[test]` marks the function below as a test the harness runs;
///  the function takes nothing and passes unless it panics.
/// Why:
///   TypeScript source is the largest measured language.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('typescript source is read as typescript', () => { /* ... */ });
/// ```
#[test]
fn typescript_source_is_read_as_typescript() {
    assert_reads_as(
        "/project/src/index.ts",
        "const cat: string = 'cat';\n",
        "typescript",
        "keyword",
        "const",
    );
}

/// JavaScript modules use the `.mjs` and `.cjs` extensions as well as `.js`.
#[test]
fn javascript_module_is_read_as_javascript() {
    assert_reads_as(
        "/project/bin/tool.mjs",
        "const value = 42;\n",
        "javascript",
        "constant",
        "42",
    );
}

/// TSX stays bundled from the initial slice although no `.tsx` file is currently measured.
#[test]
fn tsx_component_is_read_as_tsx() {
    assert_reads_as(
        "/project/App.tsx",
        "const view = <div className=\"a\">cat</div>;\n",
        "tsx",
        "tag",
        "div",
    );
}

/// Rust source.
#[test]
fn rust_source_is_read_as_rust() {
    assert_reads_as(
        "/project/src/main.rs",
        "fn main() {}\n",
        "rust",
        "keyword",
        "fn",
    );
}

/// Ordinary JSON data such as `package.json`.
#[test]
fn json_data_is_read_as_json() {
    assert_reads_as(
        "/project/package.json",
        "{\"name\": \"cat\", \"private\": true}\n",
        "json",
        "constant",
        "true",
    );
}

/// `tsconfig.json` is JSON with comments,
///  a separate Helix language on the JSON grammar.
#[test]
fn typescript_project_configuration_is_read_as_jsonc() {
    assert_reads_as(
        "/project/tsconfig.json",
        "{\n  // note\n  \"strict\": true\n}\n",
        "jsonc",
        "comment",
        "// note",
    );
}

/// TOML manifests such as `Cargo.toml`.
#[test]
fn toml_manifest_is_read_as_toml() {
    assert_reads_as(
        "/project/Cargo.toml",
        "[package]\nname = \"ide\"\n",
        "toml",
        "type",
        "package",
    );
}

/// `mise.toml` is a separate Helix language on the TOML grammar.
/// The editor opens other people's projects,
/// which may hold one.
#[test]
fn mise_configuration_is_read_as_miseconfig() {
    assert_reads_as(
        "/project/package/mise.toml",
        "[vars]\nimage = \"ide\"\n",
        "miseconfig",
        "type",
        "vars",
    );
}

/// Ordinary YAML data such as `pnpm-workspace.yaml`.
#[test]
fn yaml_data_is_read_as_yaml() {
    assert_reads_as(
        "/project/pnpm-workspace.yaml",
        "packages:\n  - 'package/*'\ncount: 3\n",
        "yaml",
        "constant",
        "3",
    );
}

/// Workflow files are a separate Helix language on the YAML grammar.
#[test]
fn workflow_is_read_as_github_action() {
    assert_reads_as(
        "/project/.github/workflows/ci.yml",
        "name: \"ci\"\non: push\n",
        "github-action",
        "string",
        "\"ci\"",
    );
}

/// Compose files are a separate Helix language on the YAML grammar.
#[test]
fn compose_file_is_read_as_docker_compose() {
    assert_reads_as(
        "/project/docker-compose.yml",
        "services:\n  web:\n    image: \"nginx\"\n",
        "docker-compose",
        "string",
        "\"nginx\"",
    );
}

/// HTML pages.
#[test]
fn html_page_is_read_as_html() {
    assert_reads_as(
        "/project/index.html",
        "<p class=\"a\">cat</p>\n",
        "html",
        "attribute",
        "class",
    );
}

/// CSS stylesheets.
#[test]
fn stylesheet_is_read_as_css() {
    assert_reads_as(
        "/project/site.css",
        "a { color: red; }\n",
        "css",
        "tag",
        "a",
    );
}

/// Kotlin source.
#[test]
fn kotlin_source_is_read_as_kotlin() {
    assert_reads_as(
        "/project/Main.kt",
        "fun main() { val cat = \"cat\" }\n",
        "kotlin",
        "keyword",
        "fun",
    );
}

/// Slint markup,
///  the language of this application's own interface.
#[test]
fn slint_markup_is_read_as_slint() {
    assert_reads_as(
        "/project/ui/app.slint",
        "export component App inherits Window { }\n",
        "slint",
        "keyword",
        "component",
    );
}

/// QML markup uses the `qmljs` grammar under the `qml` language name.
#[test]
fn qml_markup_is_read_as_qml() {
    assert_reads_as(
        "/project/Main.qml",
        "import QtQuick\nItem { width: 100 }\n",
        "qml",
        "keyword",
        "import",
    );
}

/// OpenTofu and Terraform configuration.
#[test]
fn terraform_configuration_is_read_as_hcl() {
    assert_reads_as(
        "/project/main.tf",
        "resource \"server\" \"web\" {\n  count = 1\n}\n",
        "hcl",
        "constant",
        "1",
    );
}

/// SQL schema and queries.
#[test]
fn sql_schema_is_read_as_sql() {
    assert_reads_as(
        "/project/schema.sql",
        "SELECT id FROM cats WHERE id = 1;\n",
        "sql",
        "keyword",
        "SELECT",
    );
}

/// Shell scripts with an extension.
#[test]
fn shell_script_is_read_as_bash() {
    assert_reads_as(
        "/project/run.sh",
        "echo \"cat\" # note\n",
        "bash",
        "comment",
        "# note",
    );
}

/// Fish scripts use the pinned fish grammar.
///
/// What:
///  `fish_script_is_read_as_fish` checks that a `.fish` file is recognized as the `fish` language
///       and that its `# note` comment is painted with the `comment` role.
/// Why:
///   A fish user's hook and configuration files are `.fish` files,
///  so they must paint like a `.sh` file instead of staying plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('fish script is read as fish', () => {
///   assertReadsAs('/project/run.fish', 'echo "cat" # note\n', 'fish', 'comment', '# note');
/// });
/// ```
#[test]
fn fish_script_is_read_as_fish() {
    assert_reads_as(
        "/project/run.fish",
        "echo \"cat\" # note\n",
        "fish",
        "comment",
        "# note",
    );
}

/// PowerShell scripts use the pinned PowerShell grammar.
///
/// What:
///  `powershell_script_is_read_as_powershell` checks that a `.ps1` file is recognized as the `powershell` language
///       and that its `# note` comment is painted with the `comment` role.
/// Why:
///   A PowerShell 7 user's hook and configuration files are `.ps1` files,
///  so they must paint like a `.sh` file instead of staying plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('powershell script is read as powershell', () => {
///   assertReadsAs('/project/run.ps1', "$name = 'cat' # note\n", 'powershell', 'comment', '# note');
/// });
/// ```
#[test]
fn powershell_script_is_read_as_powershell() {
    assert_reads_as(
        "/project/run.ps1",
        "$name = 'cat' # note\n",
        "powershell",
        "comment",
        "# note",
    );
}

/// Pants `BUILD` files use the pinned `python` grammar through Helix's `starlark` language.
///
/// What:
///  `starlark_build_file_is_read_as_starlark` checks that a `BUILD` file is recognized as the
///       `starlark` language and that its `py_library` call is painted with the `function` role.
/// Why:
///   The repository's build files are Pants `BUILD` files,
///  so they must paint as code instead of staying plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('starlark build file is read as starlark', () => {
///   assertReadsAs(
///     '/project/package/app/BUILD',
///     'load("@rules_python//python:defs.bzl", "py_library")\n\npy_library(name = "cat")\n',
///     'starlark',
///     'function',
///     'py_library',
///   );
/// });
/// ```
#[test]
fn starlark_build_file_is_read_as_starlark() {
    assert_reads_as(
        "/project/package/app/BUILD",
        "load(\"@rules_python//python:defs.bzl\", \"py_library\")\n\npy_library(name = \"cat\")\n",
        "starlark",
        "function",
        "py_library",
    );
}

/// Python source uses the pinned python grammar.
///
/// What:
///  `python_source_is_read_as_python` checks that a `.py` file is recognized as the `python`
///       language and that its `def` keyword is painted with the `keyword` role.
/// Why:
///   Python tools and scripts in the repository are `.py` files,
///  so they must paint like code instead of staying plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('python source is read as python', () => {
///   assertReadsAs('/project/tools/count.py', 'def describe(name):\n    return name\n', 'python', 'keyword', 'def');
/// });
/// ```
#[test]
fn python_source_is_read_as_python() {
    assert_reads_as(
        "/project/tools/count.py",
        "def describe(name):\n    return name\n",
        "python",
        "keyword",
        "def",
    );
}

/// Java source uses the pinned java grammar.
///
/// What:
///  `java_source_is_read_as_java` checks that a `.java` file is recognized as the `java`
///       language and that its `class` keyword is painted with the `keyword` role.
/// Why:
///   Java sources in the repository are `.java` files,
///  so they must paint like code instead of staying plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('java source is read as java', () => {
///   assertReadsAs('/project/app/src/Cat.java', 'class Cat { int age = 1; }\n', 'java', 'keyword', 'class');
/// });
/// ```
#[test]
fn java_source_is_read_as_java() {
    assert_reads_as(
        "/project/app/src/Cat.java",
        "class Cat { int age = 1; }\n",
        "java",
        "keyword",
        "class",
    );
}

/// WGSL shaders use the pinned wgsl grammar.
///
/// What:
///  `wgsl_shader_is_read_as_wgsl` checks that a `.wgsl` file is recognized as the `wgsl`
///       language and that its `fn` keyword is painted with the `keyword` role.
/// Why:
///   The game's shaders are `.wgsl` files,
///  so they must paint like code instead of staying plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('wgsl shader is read as wgsl', () => {
///   assertReadsAs('/project/src/render/shader.wgsl', 'fn main() -> f32 { return 1.0; }\n', 'wgsl', 'keyword', 'fn');
/// });
/// ```
#[test]
fn wgsl_shader_is_read_as_wgsl() {
    assert_reads_as(
        "/project/src/render/shader.wgsl",
        "fn main() -> f32 { return 1.0; }\n",
        "wgsl",
        "keyword",
        "fn",
    );
}

/// The repository's extensionless Gradle wrappers are recognized only by their shebang.
#[test]
fn extensionless_shell_wrapper_is_read_as_bash_by_shebang() {
    assert_reads_as(
        "/project/gradlew",
        "#!/bin/sh\necho cat\n",
        "bash",
        "function",
        "echo",
    );
}

/// C source.
#[test]
fn c_source_is_read_as_c() {
    assert_reads_as(
        "/project/probe.c",
        "int main(void) { return 0; }\n",
        "c",
        "keyword",
        "return",
    );
}

/// C++ source inherits the C highlighting rules.
#[test]
fn cpp_source_is_read_as_cpp() {
    assert_reads_as(
        "/project/bridge.cpp",
        "class Cat { public: int age() { return 1; } };\n",
        "cpp",
        "keyword",
        "class",
    );
}

/// Windows batch wrappers.
#[test]
fn batch_wrapper_is_read_as_batch() {
    assert_reads_as(
        "/project/gradlew.bat",
        "@echo off\nset NAME=cat\n",
        "batch",
        "keyword",
        "set",
    );
}

/// Dockerfiles and both Containerfile spellings use the Dockerfile grammar.
#[test]
fn container_definitions_are_read_as_dockerfile() {
    let source = "FROM fedora:44\nRUN echo cat\n";
    assert_reads_as(
        "/project/Dockerfile",
        source,
        "dockerfile",
        "keyword",
        "FROM",
    );
    assert_reads_as(
        "/project/Containerfile",
        source,
        "dockerfile",
        "keyword",
        "FROM",
    );
    assert_reads_as(
        "/project/test.Containerfile",
        source,
        "dockerfile",
        "keyword",
        "FROM",
    );
}

/// XML documents and SVG images share the XML grammar.
#[test]
fn xml_and_svg_are_read_as_xml() {
    let source = "<a b=\"c\">cat</a>\n";
    assert_reads_as("/project/layout.xml", source, "xml", "tag", "a");
    assert_reads_as("/project/icon.svg", source, "xml", "tag", "a");
}

/// Markdown and MDX share the Markdown language;
///  a fenced block is painted by its own grammar.
#[test]
fn markdown_and_mdx_are_read_as_markdown() {
    let source = "# Title\n\n```rust\nfn main() {}\n```\n";
    assert_reads_as("/project/README.md", source, "markdown", "keyword", "fn");
    assert_reads_as("/project/page.mdx", source, "markdown", "keyword", "fn");
}
