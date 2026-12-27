//! Focused tests for nested color-scheme portal isolation.

use super::*;

/// Imports `Context` for the option and result messages of the assertions.
use anyhow::Context;

/// Process spawning,
/// the re-executed test helpers,
/// and timing that the moved bus code no longer brings in.
use std::{
    borrow::Borrow,
    process::Command,
    sync::mpsc,
    time::Duration,
};

/// The libtest line that proves the re-executed role ran its one requested test.
/// Why:
/// a name that matches no test ends successfully and runs nothing.
const ONE_TEST_PASSED: &str = "test result: ok. 1 passed; 0 failed";

/// Fails the control unless the re-executed role passed its one test.
fn the_reexecuted_role_ran_its_test(
    output: &std::process::Output,
    role: &str,
) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "re-executed {role} failed: {}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status
    );
    assert!(
        stdout.contains(ONE_TEST_PASSED),
        "re-executed {role} ran no test\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

/// Starts the portal on a fresh private bus that lives as long as the returned portal.
///
/// What:
///      `fn start_portal(preference) -> anyhow::Result<AppearancePortal>`.
/// Why:
///       Production starts one bus and shares it;
/// each test needs its own bus to stay isolated.
fn start_portal(preference: ColorSchemePreference) -> anyhow::Result<AppearancePortal> {
    return AppearancePortal::start(preference, Arc::new(PrivateBus::start()?));
}

/// Confirms CLI accepts exact supported scheme names and rejects others.
#[test]
fn color_scheme_parser_accepts_dark_and_light() {
    assert_eq!(
        ColorSchemePreference::parse("dark").expect("dark is a valid color scheme"),
        ColorSchemePreference::Dark
    );
    assert_eq!(
        ColorSchemePreference::parse("light").expect("light is a valid color scheme"),
        ColorSchemePreference::Light
    );
    assert!(ColorSchemePreference::parse("system").is_err());
}

/// Confirms real private bus serves Slint's `ReadOne` method and cleans up.
#[test]
fn private_portal_serves_light_scheme_without_host_bus() -> anyhow::Result<()> {
    let portal = start_portal(ColorSchemePreference::Light)?;
    let directory = portal.bus.directory().to_path_buf();
    let connection = crate::bus_test_client::connect(portal.bus_address())?;
    let proxy = crate::bus_test_client::Proxy::new(
        &connection,
        PORTAL_BUS_NAME,
        PORTAL_OBJECT_PATH,
        "org.freedesktop.portal.Settings",
    )?;
    let value: OwnedVariant = proxy.call("ReadOne", &(APPEARANCE_NAMESPACE, COLOR_SCHEME_KEY))?;
    assert_eq!(value.downcast_ref::<u32>()?, 2);
    drop(proxy);
    drop(connection);
    drop(portal);
    assert!(!directory.exists());
    return Ok(());
}

/// Confirms standard `ReadAll` serves dark value for non-Slint portal clients.
#[test]
fn private_portal_serves_dark_scheme_through_read_all() -> anyhow::Result<()> {
    let portal = start_portal(ColorSchemePreference::Dark)?;
    let connection = crate::bus_test_client::connect(portal.bus_address())?;
    let proxy = crate::bus_test_client::Proxy::new(
        &connection,
        PORTAL_BUS_NAME,
        PORTAL_OBJECT_PATH,
        "org.freedesktop.portal.Settings",
    )?;
    let values: HashMap<String, HashMap<String, OwnedVariant>> =
        proxy.call("ReadAll", &Vec::<String>::new())?;
    let appearance = values
        .get(APPEARANCE_NAMESPACE)
        .context("ReadAll omitted appearance namespace")?;
    let value = appearance
        .get(COLOR_SCHEME_KEY)
        .context("ReadAll omitted color-scheme")?;
    assert_eq!(value.downcast_ref::<u32>()?, 1);
    return Ok(());
}

/// Peels the variants off one read reply and counts them.
///
/// Both read methods answer a variant holding the setting,
///  so the reply body's own `v` is what the client's deserialization consumes in both cases;
///  what this counts is therefore the variants *inside* that reply.
///  The deprecated `Read` holds one more than `ReadOne`,
///  because `xdg-desktop-portal` 1.22.1 does (`busctl call` on the host portal answers `v v u 1`
/// for `Read` and `v u 1` for `ReadOne`),
///  and libadwaita 1.10 unwraps both layers of `Read`'s body before it reads the setting.
fn variant_layers(value: &OwnedVariant) -> usize {
    // What:     `Borrow::borrow(value)` lends the borrowed `Variant` inside the owned
    //           `OwnedVariant`. `Borrow` is the standard-library trait for lending a reference
    //           to a value another type owns (its sibling `AsRef` lends one for a conversion).
    // Why:      A location expression can look inside a variant, and an owned one only yields
    //           its contents through this borrow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current = value;
    // ```
    let mut current: &Variant<'_> = Borrow::borrow(value);
    // What:     A counter of the variants met, starting at none.
    // Why:      The caller compares the two reads by this number.
    let mut layers: usize = 0;
    // What:     `while let Variant::Variant(wrapped) = current` repeats while the value at hand
    //           is itself a variant, binding the value it wraps. A plain `if let` would peel
    //           only one layer. `wrapped` is `&Box<Variant>`; assigning it to `current` needs
    //           the box reached through its reference.
    // Why:      The reply's wrapping is what this function measures, so it follows every layer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (current.kind === 'variant') { layers++; current = current.value; }
    // ```
    while let Variant::Variant(wrapped) = current {
        // One more wrapper was found.
        layers += 1;
        // Step in to the wrapped value.
        current = wrapped;
    }
    // What:     `return layers;` hands the count back to the caller. The repository's clippy
    //           configuration wants the word spelled out instead of a bare tail expression.
    // Why:      The assertions read one number per read method.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return layers;
    // ```
    return layers;
}

/// Confirms the deprecated `Read` carries the setting inside two variants and `ReadOne` in one.
#[test]
fn deprecated_read_wraps_the_setting_in_a_second_variant() -> anyhow::Result<()> {
    let portal = start_portal(ColorSchemePreference::Dark)?;
    let connection = crate::bus_test_client::connect(portal.bus_address())?;
    let proxy = crate::bus_test_client::Proxy::new(
        &connection,
        PORTAL_BUS_NAME,
        PORTAL_OBJECT_PATH,
        "org.freedesktop.portal.Settings",
    )?;
    // What:     The reply of each read method for the same setting.
    // Why:      The two must differ in exactly one variant layer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = proxy.call('Read', [NAMESPACE, KEY]);
    // const readOne = proxy.call('ReadOne', [NAMESPACE, KEY]);
    // ```
    let read: OwnedVariant = proxy.call("Read", &(APPEARANCE_NAMESPACE, COLOR_SCHEME_KEY))?;
    let read_one: OwnedVariant =
        proxy.call("ReadOne", &(APPEARANCE_NAMESPACE, COLOR_SCHEME_KEY))?;
    // What:     The setting, with no variant around it inside the reply.
    // Why:      A layer count of zero here is the control: the counter does see a bare setting, so
    //           the one below is the extra wrapper and not a counter that always finds one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(countVariants(readOne), 0);
    // ```
    assert_eq!(
        variant_layers(&read_one),
        0,
        "ReadOne answered {read_one:?}"
    );
    // What:     The reply of the deprecated `Read`: the setting inside one more variant. The third
    //           argument shows both replies when the count differs.
    // Why:      This is the layer libadwaita's second unwrap expects, and the reason a GTK 4 client
    //           drew no window before it existed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(countVariants(read), countVariants(readOne) + 1);
    // ```
    assert_eq!(variant_layers(&read), 1, "Read answered {read:?}");
    // The setting every layer holds is the scheme this portal serves, so two layers around
    // nothing would not pass.
    assert_eq!(
        read.downcast_ref::<u32>()?,
        ColorSchemePreference::Dark.portal_value()
    );
    assert_eq!(
        read_one.downcast_ref::<u32>()?,
        ColorSchemePreference::Dark.portal_value()
    );
    return Ok(());
}

/// Confirms unsupported settings return D-Bus errors instead of invented defaults.
#[test]
fn private_portal_rejects_unknown_setting() -> anyhow::Result<()> {
    let portal = start_portal(ColorSchemePreference::Dark)?;
    let connection = crate::bus_test_client::connect(portal.bus_address())?;
    let proxy = crate::bus_test_client::Proxy::new(
        &connection,
        PORTAL_BUS_NAME,
        PORTAL_OBJECT_PATH,
        "org.freedesktop.portal.Settings",
    )?;
    let result = proxy.call::<_, _, OwnedVariant>("ReadOne", &("org.example", "missing"));
    assert!(result.is_err());
    return Ok(());
}

/// Marks the re-executed test process whose data directories hold a planted service file.
const PLANTED_ROLE_VARIABLE: &str = "NESTED_WAYLAND_SESSION_TEST_PLANTED_ROLE";

/// Names the service planted where a stock session bus looks for service files.
const PLANTED_SERVICE: &str = "org.example.MonochromaticPlantedService";

/// Asks the private bus to list and start services;
///  runs only inside the re-executed process.
///
/// A client connected to the private bus is exactly what a hosted toolkit is,
///  so these are the same requests that made the stock configuration try to execute `org.a11y.Bus`.
fn run_planted_role() -> anyhow::Result<()> {
    let portal = start_portal(ColorSchemePreference::Dark)?;
    let connection = crate::bus_test_client::connect(portal.bus_address())?;
    let bus = crate::bus_test_client::block_on(zbus::fdo::DBusProxy::new(&connection))?;
    let mut activatable = Vec::new();
    for name in crate::bus_test_client::block_on(bus.list_activatable_names())? {
        activatable.push(name.to_string());
    }
    // Only the bus driver itself: no service directory was read, planted or host.
    assert_eq!(activatable, ["org.freedesktop.DBus"]);
    for service in [PLANTED_SERVICE, "org.a11y.Bus"] {
        let started = crate::bus_test_client::block_on(
            bus.start_service_by_name(zbus::names::WellKnownName::try_from(service)?, 0),
        );
        // let-else binds the refusal message or stops the test with the unexpected outcome.
        let Err(zbus::fdo::Error::ServiceUnknown(message)) = started else {
            panic!("expected ServiceUnknown for {service}, got {started:?}");
        };
        assert!(message.contains(service), "{message}");
    }
    return Ok(());
}

/// Confirms a hosted client cannot make the private bus start a service from any service file.
///
/// The test re-executes itself with `XDG_DATA_HOME` and `XDG_DATA_DIRS` naming a disposable
/// directory that holds one planted `.service` file.
///  The stock session configuration searches exactly those directories,
///  so it would list and try to start the planted service;
///  that is the positive control,
///  independent of which services this machine has installed.
#[test]
fn private_bus_never_reads_service_files() -> anyhow::Result<()> {
    if std::env::var_os(PLANTED_ROLE_VARIABLE).is_some() {
        return run_planted_role();
    }
    let root = crate::test_scratch::scratch_root().join(format!(
        "monochromatic-nested-planted-services-{}",
        std::process::id(),
    ));
    let services = root.join("dbus-1").join("services");
    std::fs::create_dir_all(&services)?;
    // The program path does not exist, so even a stock bus could never run anything here.
    std::fs::write(
        services.join(format!("{PLANTED_SERVICE}.service")),
        format!(
            "[D-BUS Service]\nName={PLANTED_SERVICE}\nExec=/nonexistent/monochromatic-planted-service\n"
        ),
    )?;
    let status = Command::new(std::env::current_exe()?)
        .arg("--exact")
        .arg("appearance_portal::tests::private_bus_never_reads_service_files")
        .arg("--nocapture")
        .env(PLANTED_ROLE_VARIABLE, "planted")
        .env("XDG_DATA_HOME", &root)
        .env("XDG_DATA_DIRS", &root)
        .output();
    std::fs::remove_dir_all(&root)?;
    the_reexecuted_role_ran_its_test(&status?, "planted-service role");
    return Ok(());
}

/// Bounds how long a test waits for a signal that must already be on the private bus.
const SIGNAL_TIMEOUT: Duration = Duration::from_secs(2);

/// Marks the re-executed test process that switches under a decoy session-bus environment.
const SWITCH_ROLE_VARIABLE: &str = "NESTED_WAYLAND_SESSION_TEST_SWITCH_ROLE";

/// Opens a second client connection and Settings proxy the way a hosted toolkit does.
///
/// The destination is the well-known portal name,
///  so zbus applies the same sender filter Slint's `receive_signal("SettingChanged")` subscription relies on.
fn settings_proxy(
    portal: &AppearancePortal
) -> anyhow::Result<crate::bus_test_client::Proxy<'static>> {
    let connection = crate::bus_test_client::connect(portal.bus_address())?;
    let proxy = crate::bus_test_client::Proxy::new(
        &connection,
        PORTAL_BUS_NAME,
        PORTAL_OBJECT_PATH,
        SETTINGS_INTERFACE,
    )?;
    return Ok(proxy);
}

/// Reads the color scheme through `ReadOne`,
///  deprecated `Read`,
///  and `ReadAll`,
///  in that order.
fn served_values(proxy: &crate::bus_test_client::Proxy<'_>) -> anyhow::Result<[u32; 3]> {
    let read_one: OwnedVariant =
        proxy.call("ReadOne", &(APPEARANCE_NAMESPACE, COLOR_SCHEME_KEY))?;
    let read: OwnedVariant = proxy.call("Read", &(APPEARANCE_NAMESPACE, COLOR_SCHEME_KEY))?;
    let all: HashMap<String, HashMap<String, OwnedVariant>> =
        proxy.call("ReadAll", &Vec::<String>::new())?;
    let read_all = all
        .get(APPEARANCE_NAMESPACE)
        .context("ReadAll omitted appearance namespace")?
        .get(COLOR_SCHEME_KEY)
        .context("ReadAll omitted color-scheme")?;
    return Ok([
        read_one.downcast_ref::<u32>()?,
        read.downcast_ref::<u32>()?,
        read_all.downcast_ref::<u32>()?,
    ]);
}

/// Decodes one `SettingChanged` body exactly as Slint 1.18.1 does,
///  plus its wire signature.
fn decode_setting_changed(
    message: &zbus::Message
) -> anyhow::Result<(String, String, u32, String)> {
    let body = message.body();
    // The wire header carries the body signature without the outer tuple parentheses.
    let signature = body.signature().to_string_no_parens();
    let (namespace, key, value): (String, String, OwnedVariant) = body.deserialize()?;
    return Ok((namespace, key, value.downcast_ref::<u32>()?, signature));
}

/// Confirms every read method serves the switched value,
///  in both directions.
#[test]
fn runtime_switch_changes_value_served_by_every_read_method() -> anyhow::Result<()> {
    let portal = start_portal(ColorSchemePreference::Dark)?;
    let proxy = settings_proxy(&portal)?;
    assert_eq!(served_values(&proxy)?, [1, 1, 1]);
    assert_eq!(
        portal.set_color_scheme(ColorSchemePreference::Light)?,
        SwitchOutcome::Changed
    );
    assert_eq!(served_values(&proxy)?, [2, 2, 2]);
    assert_eq!(
        portal.set_color_scheme(ColorSchemePreference::Dark)?,
        SwitchOutcome::Changed
    );
    assert_eq!(served_values(&proxy)?, [1, 1, 1]);
    return Ok(());
}

/// Confirms `SettingChanged` reaches a toolkit-style subscriber for real changes only.
///
/// Signals arrive in emission order,
///  so the unchanged requests are the negative control:
/// had either emitted,
///  its value would arrive before the value asserted next.
#[test]
fn runtime_switch_emits_setting_changed_only_for_real_changes() -> anyhow::Result<()> {
    let portal = start_portal(ColorSchemePreference::Dark)?;
    let proxy = settings_proxy(&portal)?;
    // Subscribe before switching, as Slint subscribes before its initial read.
    let signals = proxy.receive_signal("SettingChanged")?;
    let reader = settings_proxy(&portal)?;
    let (sender, receiver) = mpsc::sync_channel(8);
    // The blocking iterator has no timeout, so a helper thread forwards into a bounded wait.
    let _forwarder = std::thread::Builder::new()
        .name("setting-changed-forwarder".to_owned())
        .spawn(move || {
            for message in signals {
                // Read back at notification time, as a client that re-reads on change would.
                let read_back = served_values(&reader);
                if sender.send((message, read_back)).is_err() {
                    return;
                }
            }
        })?;

    assert_eq!(
        portal.set_color_scheme(ColorSchemePreference::Dark)?,
        SwitchOutcome::Unchanged
    );
    assert_eq!(
        portal.set_color_scheme(ColorSchemePreference::Light)?,
        SwitchOutcome::Changed
    );
    let (first, first_read_back) = receiver
        .recv_timeout(SIGNAL_TIMEOUT)
        .context("no SettingChanged arrived after switching dark to light")?;
    // The served value must already be the announced one when the signal is delivered.
    assert_eq!(first_read_back?, [2, 2, 2]);
    assert_eq!(
        decode_setting_changed(&first)?,
        (
            APPEARANCE_NAMESPACE.to_owned(),
            COLOR_SCHEME_KEY.to_owned(),
            2,
            "ssv".to_owned()
        ),
    );

    assert_eq!(
        portal.set_color_scheme(ColorSchemePreference::Light)?,
        SwitchOutcome::Unchanged
    );
    assert_eq!(
        portal.set_color_scheme(ColorSchemePreference::Dark)?,
        SwitchOutcome::Changed
    );
    let (second, second_read_back) = receiver
        .recv_timeout(SIGNAL_TIMEOUT)
        .context("no SettingChanged arrived after switching light to dark")?;
    assert_eq!(second_read_back?, [1, 1, 1]);
    assert_eq!(
        decode_setting_changed(&second)?,
        (
            APPEARANCE_NAMESPACE.to_owned(),
            COLOR_SCHEME_KEY.to_owned(),
            1,
            "ssv".to_owned()
        ),
    );
    return Ok(());
}

/// Performs one complete private switch;
///  runs only inside the re-executed test process.
fn run_switch_role() -> anyhow::Result<()> {
    let portal = start_portal(ColorSchemePreference::Dark)?;
    let proxy = settings_proxy(&portal)?;
    assert_eq!(
        portal.set_color_scheme(ColorSchemePreference::Light)?,
        SwitchOutcome::Changed
    );
    assert_eq!(served_values(&proxy)?, [2, 2, 2]);
    return Ok(());
}

/// Confirms a runtime switch never connects to the session bus named by the environment.
///
/// A disposable decoy bus stands in for the host session bus.
///  This test re-executes itself with `DBUS_SESSION_BUS_ADDRESS` naming the decoy,
///  so code that consults the environment would connect there,
///  never to a real desktop.
///  Every connection to a bus is announced by a `NameOwnerChanged` signal in order;
///  the sentinel connection made afterwards is the positive control,
///  and it must be the first connection the decoy reports.
#[test]
fn runtime_switch_never_contacts_environment_session_bus() -> anyhow::Result<()> {
    if std::env::var_os(SWITCH_ROLE_VARIABLE).is_some() {
        return run_switch_role();
    }
    let decoy = PrivateBus::start()?;
    let watcher = crate::bus_test_client::connect(decoy.address())?;
    let bus = crate::bus_test_client::block_on(zbus::fdo::DBusProxy::new(&watcher))?;
    let mut connections = crate::bus_test_client::block_on(bus.receive_name_owner_changed())?;

    let output = Command::new(std::env::current_exe()?)
        .arg("--exact")
        .arg("appearance_portal::tests::runtime_switch_never_contacts_environment_session_bus")
        .arg("--nocapture")
        .env(SWITCH_ROLE_VARIABLE, "switch")
        .env("DBUS_SESSION_BUS_ADDRESS", decoy.address())
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE")
        .output()?;
    the_reexecuted_role_ran_its_test(&output, "switch role");

    let sentinel = crate::bus_test_client::connect(decoy.address())?;
    let sentinel_name = sentinel
        .unique_name()
        .context("sentinel connection has no unique name")?
        .to_string();
    let first = crate::bus_step_bound::block_on_bounded(
        "waiting for the decoy bus to report a connection",
        async {
            return futures_util::StreamExt::next(&mut connections)
                .await
                .context("decoy bus stopped before reporting the sentinel connection");
        },
    )?;
    let arguments = first.args()?;
    assert_eq!(
        arguments.name().to_string(),
        sentinel_name,
        "something connected to the environment session bus before the sentinel",
    );
    return Ok(());
}
