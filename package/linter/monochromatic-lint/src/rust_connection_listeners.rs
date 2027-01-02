//! What:
//!  Walk one parsed Rust file and report calls that take connections outside the shared library.
//! Why:
//!  The rule names every listener API outside tests,
//!  while comments,
//!  strings and tests stay silent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // collect listener imports, walk call nodes, and report each listener call with its span
//! ```

/// Import the rule id and message paths from the parent module.
/// What:
///  The parent module holds the rule identifier and the two paths its message names.
/// Why:
///  One spelling of each path keeps every finding and help sentence in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DECISION, LIBRARY, RULE } from './rust_only_the_library_takes_connections.ts';
/// ```
use super::{
    DECISION,
    LIBRARY,
    RULE,
};
/// Import owned findings,
/// severity,
/// test detection and the source model.
/// What:
///  `Diagnostic` carries the finding,
/// `Severity` its level,
/// `is_test_only` skips test items,
///  `RustSource` holds the parse and `is_sidecar_path` recognizes test files.
/// Why:
///  One parsed source supplies both findings and spans without reparsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Diagnostic, Severity } from './diagnostic.ts';
/// import { isTestOnly } from './layout_source_facts.ts';
/// import { RustSource } from './rust_source.ts';
/// import { isSidecarPath } from './rust_tests_in_sidecars.ts';
/// ```
use crate::{
    diagnostic::{
        Diagnostic,
        Severity,
    },
    layout_source_facts::is_test_only,
    rust_source::RustSource,
    rust_tests_in_sidecars::is_sidecar_path,
};
/// Import syntax node types and attributes for one preorder walk.
/// What:
///  `SyntaxNode`,
/// tokens and `WalkEvent` drive the walk,
/// `SyntaxKind` recognizes `as`,
/// and `ast` casts calls and paths.
/// Why:
///  Comments and strings are not call nodes,
/// so the walk reports only written calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AstNode, NodeOrToken, SyntaxKind, SyntaxNode, WalkEvent, ast } from 'ra_ap_syntax';
/// ```
use ra_ap_syntax::{
    AstNode,
    NodeOrToken,
    SyntaxKind,
    SyntaxNode,
    WalkEvent,
    ast,
};
/// Import ordered sets for aliases.
/// What:
///  `BTreeSet<String>` keeps each imported alias sorted and unique.
/// Why:
///  The file asks membership questions for each call path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const aliases = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The listener types whose associated calls create or adopt a listening socket.
const LISTENER_TYPES: &[&str] = &["UnixListener", "TcpListener", "ListeningSocketSource"];
/// The Windows named-pipe functions that create or accept a pipe instance.
const WINDOWS_PIPE_CALLS: &[&str] = &["CreateNamedPipeA", "CreateNamedPipeW", "ConnectNamedPipe"];
/// The D-Bus builder methods that publish an object or claim a bus name.
const BUS_CALLS: &[&str] = &["serve_at", "request_name", "request_name_with_flags"];

/// The local names and imports that make a bare or aliased call a listener.
#[derive(Default)]
struct ListeningImports {
    /// Local aliases for the listener types,
    /// from `use ... as ...`.
    listener_aliases: BTreeSet<String>,
    /// Local aliases for rustix/libc `listen`,
    /// from `use ... as ...`.
    listen_aliases: BTreeSet<String>,
    /// Whether the file imports rustix or libc `listen` without a rename.
    bare_listen: bool,
}

/// What:
///  Read the use declarations that could make listeners appear under another name.
/// Why:
///  A syntax-only rule sees the local spelling,
///  not the resolved declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectImports(root: SyntaxNode): ListeningImports;
/// ```
fn collect_imports(root: &SyntaxNode) -> ListeningImports {
    let mut imports: ListeningImports = ListeningImports::default();
    for node in root.descendants() {
        let Some(use_node): Option<ast::Use> = ast::Use::cast(node) else {
            continue;
        };
        let mut words: Vec<String> = Vec::<String>::new();
        for element in use_node.syntax().descendants_with_tokens() {
            let NodeOrToken::Token(token) = element else {
                continue;
            };
            if token.kind() == SyntaxKind::IDENT {
                words.push(String::from(token.text()));
            } else if token.kind() == SyntaxKind::AS_KW {
                words.push(String::from("as"));
            }
        }
        let mut from_network: bool = false;
        for word in &words {
            if word == "rustix" || word == "libc" {
                from_network = true;
                break;
            }
        }
        let mut index: usize = 0;
        while index < words.len() {
            let word: &str = words[index].as_str();
            if LISTENER_TYPES.contains(&word)
                && words.get(index + 1).map(String::as_str) == Some("as")
                && let Some(alias) = words.get(index + 2)
            {
                imports.listener_aliases.insert(alias.clone());
            }
            if from_network && word == "listen" {
                if words.get(index + 1).map(String::as_str) == Some("as") {
                    if let Some(alias) = words.get(index + 2) {
                        imports.listen_aliases.insert(alias.clone());
                    }
                } else {
                    imports.bare_listen = true;
                }
            }
            index += 1;
        }
    }
    return imports;
}

/// What:
///  Spell one path's segments from the root to the last name.
/// Why:
///  The rule recognizes listener types and syscall crates by their written path segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathNames(path: ast.Path): string[];
/// ```
fn path_names(path: &ast::Path) -> Vec<String> {
    let mut reversed: Vec<String> = Vec::<String>::new();
    let mut current: Option<ast::Path> = Some(path.clone());
    while let Some(part) = current {
        if let Some(segment) = part.segment() {
            if let Some(name) = segment.name_ref() {
                reversed.push(String::from(name.text().as_str()));
            } else {
                reversed.push(segment.syntax().text().to_string());
            }
        }
        current = part.qualifier();
    }
    reversed.reverse();
    return reversed;
}

/// What:
///  Name the listener API a called path uses,
///  or nothing when it listens nowhere.
/// Why:
///  The message names the call that bypasses the shared library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listeningLabelForPath(path: ast.Path, imports: ListeningImports): string | undefined;
/// ```
fn listening_label_for_path(
    path: &ast::Path,
    imports: &ListeningImports,
) -> Option<String> {
    let names: Vec<String> = path_names(path);
    let last: &String = names.last()?;
    if WINDOWS_PIPE_CALLS.contains(&last.as_str()) {
        return Some(last.clone());
    }
    if names.len() >= 2 {
        for qualifier in names.iter().take(names.len() - 1) {
            if LISTENER_TYPES.contains(&qualifier.as_str())
                || imports.listener_aliases.contains(qualifier)
            {
                return Some(format!("{qualifier}::{last}"));
            }
        }
        if last.as_str() == "listen" {
            for prefix in names.iter().take(names.len() - 1) {
                if prefix == "rustix" || prefix == "libc" || prefix == "net" {
                    return Some(last.clone());
                }
            }
        }
        return None;
    }
    if last.as_str() == "listen" && imports.bare_listen {
        return Some(String::from("listen"));
    }
    if imports.listen_aliases.contains(last) {
        return Some(last.clone());
    }
    return None;
}

/// What:
///  Name the listener API a method call uses,
///  or nothing when the method is another call.
/// Why:
///  Socket methods and D-Bus builder methods listen without naming a listener type in the callee.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listeningLabelForMethod(call: ast.MethodCallExpr): string | undefined;
/// ```
fn listening_label_for_method(call: &ast::MethodCallExpr) -> Option<String> {
    let name_ref: ast::NameRef = call.name_ref()?;
    let method_name: String = String::from(name_ref.text().as_str());
    if BUS_CALLS.contains(&method_name.as_str()) {
        return Some(method_name);
    }
    if method_name != "bind" && method_name != "listen" {
        return None;
    }
    let receiver: ast::Expr = call.receiver()?;
    let text: String = receiver.syntax().text().to_string();
    if text.contains("Socket") || text.contains("socket") {
        return Some(format!(".{method_name}"));
    }
    return None;
}

/// What:
///  Build one finding pointing at the listener call.
/// Why:
///  Every finding names the library and the decision so its reader knows where listening belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingFor(context: RustSource, severity: Severity, anchor: SyntaxNode, label: string): Diagnostic;
/// ```
fn finding_for(
    context: &RustSource,
    severity: Severity,
    anchor: &SyntaxNode,
    label: &str,
) -> Diagnostic {
    let offset: usize = usize::from(anchor.text_range().start());
    let length: usize = usize::from(anchor.text_range().len());
    let message: String = format!(
        "`{label}` listens here outside `{LIBRARY}`; {DECISION} requires every program of ours to take connections only through that library."
    );
    let mut finding: Diagnostic = Diagnostic::new(
        RULE,
        severity,
        message,
        context.filename.clone(),
        context.span(offset, length),
    );
    finding.help = Some(format!(
        "Use `{LIBRARY}` for these connections, or add this file or package to the rule's allow list in the configuration with its reason."
    ));
    return finding;
}

/// What:
///  Report each listener call in one Rust source outside tests.
/// Why:
///  Names in comments and strings never form call nodes,
///  and test items are skipped whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOnlyTheLibraryTakesConnections(context: RustSource, severity: Severity): Diagnostic[];
/// ```
pub fn check_only_the_library_takes_connections(
    context: &RustSource,
    severity: Severity,
) -> Vec<Diagnostic> {
    let mut findings: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    if is_sidecar_path(context.filename.as_str()) {
        return findings;
    }
    let imports: ListeningImports = collect_imports(context.syntax());
    let mut walk = context.syntax().preorder_with_tokens();
    while let Some(event) = walk.next() {
        let node: SyntaxNode = match event {
            WalkEvent::Leave(_) | WalkEvent::Enter(NodeOrToken::Token(_)) => {
                continue;
            }
            WalkEvent::Enter(NodeOrToken::Node(found)) => found,
        };
        if node.parent().is_some() && is_test_only(&node) {
            walk.skip_subtree();
            continue;
        }
        if let Some(path_call) = ast::CallExpr::cast(node.clone())
            && let Some(ast::Expr::PathExpr(path_expr)) = path_call.expr()
            && let Some(path) = path_expr.path()
            && let Some(label) = listening_label_for_path(&path, &imports)
        {
            findings.push(finding_for(
                context,
                severity,
                path.syntax(),
                label.as_str(),
            ));
        }
        if let Some(method_call) = ast::MethodCallExpr::cast(node.clone())
            && let Some(label) = listening_label_for_method(&method_call)
            && let Some(name_ref) = method_call.name_ref()
        {
            findings.push(finding_for(
                context,
                severity,
                name_ref.syntax(),
                label.as_str(),
            ));
        }
    }
    return findings;
}
