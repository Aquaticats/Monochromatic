//! Lists the application bus names registered with the real accessibility registry.
//!
//! The `speech` command uses this to tell silence caused by an application that never
//!  registered on the accessibility bus from silence of a registered application.
//! The call is bounded like every other D-Bus step in this crate.

/// Imports error context and the result channel.
use anyhow::{
    Result,
    Context,
};

/// Imports the object path type in the registry's reply.
use zbus::OwnedObjectPath;

/// Imports the accessibility service and the names of the real registry and root.
use crate::a11y_service::{
    A11yService,
    REGISTRY_NAME,
    ROOT_PATH,
};

/// Imports the bounded blocking helper and the error text helper.
use crate::{
    bus_step_bound::{
        BUS_STEP_BOUND,
        block_on_within,
    },
    lazy_error_text::with_message,
};

/// Returns the bus names of every application the accessibility registry lists.
///
/// What:
///      `pub fn registered_application_bus_names(service: &mut A11yService) -> Result<Vec<String>>`.
///  Checks the accessibility helpers first,
///  asks `at-spi2-registryd`'s desktop root for its children with `GetChildren`,
///  and returns the first field of each `(bus name, object path)` pair.
/// Why:
///       A caller can compare the names with Orca's own connection name to see whether any
///  hosted application registered at all,
///  without walking every tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registeredApplicationBusNames(service: A11yService): string[] {
///   service.checkHelpers();
///   const root = proxy(service.connection, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", "org.a11y.atspi.Accessible");
///   const children = root.call("GetChildren", []);
///   return children.map(([busName]) => busName);
/// }
/// ```
///
/// # Errors
///
/// Fails when a helper exited,
///  when the registry cannot be reached,
///  or when the reply does not arrive within `BUS_STEP_BOUND`.
pub fn registered_application_bus_names(
    service: &mut A11yService,
) -> Result<Vec<String>> {
    service.check_helpers()?;
    let connection = service.accessibility_connection().clone();
    let work = async move {
        // What: `zbus::Proxy::new(...).await` opens a typed proxy to the registry desktop root.
        // Why:  GetChildren is a method of org.a11y.atspi.Accessible at the root path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const registry = await zbus.Proxy.new(connection, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", "org.a11y.atspi.Accessible");
        // ```
        let registry = with_message(
            zbus::Proxy::new(
                &connection,
                REGISTRY_NAME,
                ROOT_PATH,
                "org.a11y.atspi.Accessible",
            )
            .await,
            format_args!("opening the desktop root of the accessibility registry"),
        )
        .context("opening the accessibility registry root")?;
        // What: `registry.call::<_, _, Vec<(String, OwnedObjectPath)>>("GetChildren", &()).await`
        //       and `with_message` name the failed call.
        // Why:  The registry answers each registered application with its bus name and root path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const applications: [string, ObjectPath][] = await registry.call("GetChildren", []);
        // ```
        let applications: Vec<(String, OwnedObjectPath)> = with_message(
            registry.call("GetChildren", &()).await,
            format_args!("asking the accessibility registry for registered applications"),
        )?;
        // What: `Vec<String>` collects only the bus name of each application pair.
        // Why:  The caller checks registration by connection name, not by tree path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return applications.map(([busName]) => busName);
        // ```
        let names: Vec<String> = applications
            .into_iter()
            .map(|(bus_name, _path)| return bus_name)
            .collect();
        return Ok::<Vec<String>, anyhow::Error>(names);
    };
    return block_on_within(
        BUS_STEP_BOUND,
        "listing the applications registered on the accessibility bus",
        work,
    );
}

/// Unit tests for the registered application listing.
#[cfg(test)]
#[path = "a11y_applications_tests.rs"]
mod tests;
