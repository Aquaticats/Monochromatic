//! Reading one application's accessibility tree over AT-SPI,
//!  and every registered application's tree inside a time budget.
//!
//! Split out of `a11y_tree.rs` to keep that file under the code-line limit.

/// Time the whole read may take.
use std::time::Duration;

/// Error handling with context.
use anyhow::{
    Context,
    Result,
};
/// Structured logging.
use tracing::{
    debug,
    warn,
};
/// The D-Bus client and server library,
///  including the proxy cache setting.
use zbus::{
    Connection,
    OwnedObjectPath,
    Proxy,
    proxy::CacheProperties,
};

/// The service that owns the private accessibility bus and the registry daemon.
use crate::a11y_service::{
    A11yService,
    REGISTRY_NAME,
    ROOT_PATH,
};
/// Wait for one blocking step inside a budget.
use crate::bus_step_bound::block_on_within;
/// Error text with the step that failed named in it.
use crate::lazy_error_text::with_message;
/// The name every failure message about the registry helper uses.
use crate::registry_daemon::REGISTRYD_NAME;

/// One accessible object,
///  one named window toplevel,
///  the two lookups that name its role and states,
///  and the budget a whole read may take.
use super::{
    NamedToplevel,
    Node,
    READ_BUDGET,
    role_name,
    state_names,
};
/// Deepest level the reader descends to.
///
/// What:
///      `const MAX_DEPTH: usize = 40;`.
/// Why:
///       A cycle or a very deep tree must end the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_DEPTH = 40;
/// ```
const MAX_DEPTH: usize = 40;

/// Most nodes one read returns.
///
/// What:
///      `const MAX_NODES: usize = 4000;`.
/// Why:
///       Bounds the answer and the time spent in the event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_NODES = 4000;
/// ```
const MAX_NODES: usize = 4000;

/// Deepest level a named-toplevel scan descends below an application root.
///
/// What:
///      `const MAX_TOPLEVEL_SCAN_DEPTH: usize = 3;`.
/// Why:
///       A window frame or dialog normally sits directly under the application root,
///  and a bounded scan cannot follow a cycle or walk a whole toolkit tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_TOPLEVEL_SCAN_DEPTH = 3;
/// ```
const MAX_TOPLEVEL_SCAN_DEPTH: usize = 3;

/// Most accessible objects one named-toplevel scan visits per application.
///
/// What:
///      `const MAX_TOPLEVEL_SCAN_NODES: usize = 64;`.
/// Why:
///       Each poll stays a small set of bus calls while still reaching a wrapped frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_TOPLEVEL_SCAN_NODES = 64;
/// ```
const MAX_TOPLEVEL_SCAN_NODES: usize = 64;

/// Build a proxy for one AT-SPI interface of one object,
///  with the zbus property cache disabled.
///
/// What:
///      `async fn proxy<'a>(connection: &Connection, bus_name: &'a str, path: &'a str, interface: &'a str) -> Result<Proxy<'a>>`.
///  The proxy reads a property with `org.freedesktop.DBus.Properties.Get`
///  instead of populating a cache through `GetAll`.
/// Why:
///       Every read goes through these proxies.
///  Qt 6 does not answer `GetAll` for `org.a11y.atspi.Accessible`,
///  and a failed cache start would hide its accessible names;
///  Slint and GTK 4 answer `Get` as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proxy(connection: Connection, busName: string, path: string, iface: string): Proxy { ... }
/// ```
async fn proxy<'a>(
    connection: &Connection,
    bus_name: &'a str,
    path: &'a str,
    interface: &'a str,
) -> Result<Proxy<'a>> {
    // What: `Builder::<Proxy>::new` starts a typed proxy, `cache_properties(No)` turns off the
    //           property cache, and `build()` performs the request with these settings.
    // Why:      Reading `Name` must use `Properties.Get`, which Qt 6 answers while `GetAll` fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = zbus.proxy.Builder.new(connection)
    //   .destination(busName).path(path).interface(iface)
    //   .cacheProperties(CacheProperties.No);
    // return await builder.build();
    // ```
    let built = zbus::proxy::Builder::<Proxy<'_>>::new(connection)
        .destination(bus_name)
        .path(path)
        .interface(interface)
        .cache_properties(CacheProperties::No)
        .build();
    return with_message(
        built.await,
        format_args!("opening {interface} of {path} on {bus_name}"),
    );
}

/// Read one node and queue its children.
///
/// What:
///      `async fn read_node(connection, bus_name, path, depth) -> Result<(Node, Vec<(String, String)>)>`.
/// Why:
///       The walk is iterative over a work list,
///  so a deep tree cannot overflow the stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readNode(connection: Connection, busName: string, path: string, depth: number): [Node, Child[]] { ... }
/// ```
async fn read_node(
    connection: &Connection,
    bus_name: &str,
    path: &str,
    depth: usize,
) -> Result<(Node, Vec<(String, String)>)> {
    let accessible = proxy(connection, bus_name, path, "org.a11y.atspi.Accessible").await?;
    let role = role_name(
        accessible
            .call::<_, _, u32>("GetRole", &())
            .await
            .context("GetRole")?,
    );
    // What: `get_property("Name")` sends `org.freedesktop.DBus.Properties.Get` because the
    //           proxy has no cache; a toolkit that does not answer the property keeps an empty name.
    // Why:      Qt 6 serves names only through `Get`, while Slint and GTK 4 serve both forms.
    let name: String = accessible.get_property("Name").await.unwrap_or_default();
    let states: Vec<u32> = accessible.call("GetState", &()).await.unwrap_or_default();
    let children: Vec<(String, OwnedObjectPath)> = accessible
        .call("GetChildren", &())
        .await
        .unwrap_or_default();
    let bounds = match proxy(connection, bus_name, path, "org.a11y.atspi.Component").await {
        Ok(component) => component
            .call::<_, _, (i32, i32, i32, i32)>("GetExtents", &(0_u32,))
            .await
            .ok(),
        Err(error) => {
            debug!("no component interface for {path}: {error:#}");
            None
        }
    };
    let node = Node {
        depth,
        role,
        name,
        states: state_names(&states),
        bounds,
    };
    let mut queued: Vec<(String, String)> = Vec::new();
    for (child_bus, child_path) in children {
        queued.push((child_bus, child_path.as_str().to_string()));
    }
    return Ok((node, queued));
}

/// Read the whole tree of one application.
///
/// What:
///      `async fn read_application(connection: &Connection, bus_name: &str, path: &str) -> Result<Vec<Node>>`.
///  Depth first,
///  parents before children,
///  stopping at `MAX_DEPTH` and `MAX_NODES`.
/// Why:
///       Gives the order a person reads a screen in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readApplication(connection: Connection, busName: string, path: string): Node[] { ... }
/// ```
async fn read_application(
    connection: &Connection,
    bus_name: &str,
    path: &str,
) -> Result<Vec<Node>> {
    let mut nodes = Vec::new();
    let mut pending = vec![(bus_name.to_owned(), path.to_owned(), 0_usize)];
    while let Some((node_bus_name, node_path, depth)) = pending.pop() {
        if nodes.len() >= MAX_NODES || depth > MAX_DEPTH {
            warn!("accessibility tree read stopped at the node or depth limit");
            break;
        }
        let (node, children) = read_node(connection, &node_bus_name, &node_path, depth).await?;
        nodes.push(node);
        for (child_bus, child_path) in children.into_iter().rev() {
            pending.push((child_bus, child_path, depth + 1));
        }
    }
    return Ok(nodes);
}

/// Whether an AT-SPI role name names a window toplevel.
///
/// What:
///      `fn is_window_toplevel_role(role: &str) -> bool`.
/// Why:
///       Only frame or dialog or window or alert or file-chooser objects are windows whose
///       accessible name is the window title a screen reader announces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWindowToplevelRole = (role: string): boolean =>
///   ["frame", "dialog", "window", "alert", "file chooser"].includes(role);
/// ```
fn is_window_toplevel_role(role: &str) -> bool {
    return matches!(
        role,
        "frame" | "dialog" | "window" | "alert" | "file chooser"
    );
}

/// Collect the named window toplevels under one application root.
///
/// What:
///      `async fn application_named_toplevels(connection, bus_name, path) -> Result<Vec<NamedToplevel>>`.
///  Iterative depth-first scan bounded in depth and node count,
///  recording each frame or dialog or window or alert or file chooser with a non-empty name.
/// Why:
///       The compositor only needs the toplevel identities and names to decide whether the
///       new window is exposed,
///  so this skips states,
///  bounds,
///  and control subtrees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function applicationNamedToplevels(connection, busName, path): Promise<NamedToplevel[]> { ... }
/// ```
async fn application_named_toplevels(
    connection: &Connection,
    bus_name: &str,
    path: &str,
) -> Result<Vec<NamedToplevel>> {
    let mut found: Vec<NamedToplevel> = Vec::new();
    let mut pending: Vec<(String, String, usize)> =
        vec![(bus_name.to_owned(), path.to_owned(), 0_usize)];
    let mut visited: usize = 0;
    while let Some((node_bus_name, node_path, depth)) = pending.pop() {
        if visited >= MAX_TOPLEVEL_SCAN_NODES || depth > MAX_TOPLEVEL_SCAN_DEPTH {
            break;
        }
        visited += 1;
        let Ok(accessible) = proxy(
            connection,
            &node_bus_name,
            &node_path,
            "org.a11y.atspi.Accessible",
        )
        .await
        else {
            continue;
        };
        let Ok(role_number) = accessible.call::<_, _, u32>("GetRole", &()).await else {
            continue;
        };
        let role = role_name(role_number);
        let name: String = accessible.get_property("Name").await.unwrap_or_default();
        if is_window_toplevel_role(&role) {
            if !name.is_empty() {
                found.push(NamedToplevel {
                    bus_name: node_bus_name,
                    object_path: node_path,
                    name,
                });
            }
            continue;
        }
        if depth >= MAX_TOPLEVEL_SCAN_DEPTH {
            continue;
        }
        let Ok(children) = accessible
            .call::<_, _, Vec<(String, OwnedObjectPath)>>("GetChildren", &())
            .await
        else {
            continue;
        };
        for (child_bus, child_path) in children.into_iter().rev() {
            pending.push((child_bus, child_path.as_str().to_owned(), depth + 1));
        }
    }
    return Ok(found);
}

/// Find every named window toplevel on the accessibility bus inside `budget`.
///
/// What:
///      `pub fn named_toplevels_within(connection: &Connection, excluded_bus_name: Option<&str>, budget: Duration) -> Result<Vec<NamedToplevel>>`.
///  Asks the real registry for registered applications,
///  skips the excluded connection (the session's own screen reader),
///  and scans each remaining application root with a bounded number of D-Bus calls.
/// Why:
///       The first-focus gate observes this list on a worker thread without holding the
///       compositor event loop,
///  and a failed application query is skipped until its object answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedToplevelsWithin(connection, excludedBusName, budget): NamedToplevel[] { ... }
/// ```
pub fn named_toplevels_within(
    connection: &Connection,
    excluded_bus_name: Option<&str>,
    budget: Duration,
) -> Result<Vec<NamedToplevel>> {
    let excluded = excluded_bus_name.map(str::to_owned);
    let scan = async move {
        let registry = with_message(
            proxy(
                connection,
                REGISTRY_NAME,
                ROOT_PATH,
                "org.a11y.atspi.Accessible",
            )
            .await,
            format_args!("opening the desktop root of {REGISTRYD_NAME}"),
        )?;
        let applications: Vec<(String, OwnedObjectPath)> = with_message(
            registry.call("GetChildren", &()).await,
            format_args!("asking {REGISTRYD_NAME} for registered applications"),
        )?;
        let mut found: Vec<NamedToplevel> = Vec::new();
        for (bus_name, object_path) in applications {
            if excluded.as_deref() == Some(bus_name.as_str()) {
                continue;
            }
            match application_named_toplevels(connection, &bus_name, object_path.as_str()).await {
                Ok(mut toplevels) => found.append(&mut toplevels),
                Err(error) => {
                    debug!(%bus_name, %error, "skipped an application while looking for a named toplevel");
                }
            }
        }
        return Ok::<Vec<NamedToplevel>, anyhow::Error>(found);
    };
    return block_on_within(budget, "listing named accessibility toplevels", scan)
        .context("an application did not answer named-toplevel listing");
}

/// Read every registered application on the calling thread inside a time budget.
///
/// What:
///      `pub fn read_all(service: &mut A11yService) -> Result<Vec<Node>>`.
///  One `zbus::block_on` call asks `at-spi2-registryd` for the registered applications and walks each tree,
///  and the walk is dropped when `READ_BUDGET` has passed.
/// Why:
///       The calls wait for another process,
///  which may be slow or stopped,
///  and the compositor's event loop must not wait forever.
///  The walk is a future now,
///  so the budget ends it where the old reader thread was left running after the wait gave up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAll(service: A11yService): Promise<Node[]> { ... } // with a 5 s timeout
/// ```
pub fn read_all(service: &mut A11yService) -> Result<Vec<Node>> {
    return read_all_within(service, READ_BUDGET);
}

/// Read every application registered with the real registry on the accessibility bus inside `budget`.
///
/// What:
///      `pub fn read_all_within(service: &mut A11yService, budget: Duration) -> Result<Vec<Node>>`.
/// Why:
///       `read_all` fixes the budget at `READ_BUDGET`;
///  a test names a short one to see a stalled application end the read.
///  The first check fails with the exited helper's name before a dead bus can look like an empty tree.
pub fn read_all_within(
    service: &mut A11yService,
    budget: Duration,
) -> Result<Vec<Node>> {
    service.check_helpers()?;
    let connection = service.accessibility_connection().clone();
    let walk = async move {
        // What:     `with_message(proxy(...).await, ...)` opens the registry's desktop root and
        //           names the helper in the error when it cannot.
        // Why:      Any failure reaching the registry must name `at-spi2-registryd`.
        let registry = with_message(
            proxy(
                &connection,
                REGISTRY_NAME,
                ROOT_PATH,
                "org.a11y.atspi.Accessible",
            )
            .await,
            format_args!("opening the desktop root of {REGISTRYD_NAME}"),
        )?;
        // What:     `registry.call("GetChildren", &())` asks the real registry for the `(bus name,
        //           object path)` pairs of the registered applications; the awaited result is
        //           wrapped as a `Result`, so `with_message` adds the helper name on failure.
        // Why:      The real registry daemon tracks `Embed` and disconnect, unlike the retired stub.
        let applications: Vec<(String, OwnedObjectPath)> = with_message(
            registry.call("GetChildren", &()).await,
            format_args!("asking {REGISTRYD_NAME} for the registered applications"),
        )?;
        let mut nodes = Vec::new();
        for (bus_name, object_path) in applications {
            nodes
                .append(&mut read_application(&connection, &bus_name, object_path.as_str()).await?);
        }
        return Ok::<Vec<Node>, anyhow::Error>(nodes);
    };
    return block_on_within(budget, "the application's accessibility tree read", walk)
        .context("the application did not answer its accessibility tree");
}
