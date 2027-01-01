//! Tests for the accessibility toplevel readiness probe.

/// Imports the result channel and early failure helper.
use anyhow::{
    Result,
    bail,
};

/// Imports shared state for the delayed fake application and the time types.
use std::{
    sync::{
        Arc,
        Mutex,
        PoisonError,
        atomic::{
            AtomicBool,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
    },
};

/// Imports the probe and focus decision under test.
use crate::{
    a11y_service::{
        A11yService,
        REGISTRY_NAME,
        ROOT_PATH,
    },
    bus_test_client,
    first_focus_when_accessible::{
        LATE_ACCESSIBILITY_RECOVERY_BOUND,
        WINDOW_READINESS_BOUND,
        first_focus_is_due,
        late_activation_is_due,
    },
    private_bus::PrivateBus,
    toplevel_accessibility_readiness::{
        ToplevelAccessibilityProbe,
        ToplevelAccessibilityProbeStart,
        toplevel_name_matches,
    },
};

/// The old fixed focus delay the readiness wait replaces.
const OLD_FIXED_FOCUS_DELAY: Duration = Duration::from_millis(100);

/// How long the fake application withholds its dialog accessible object.
const ACCESSIBLE_OBJECT_DELAY: Duration = Duration::from_millis(150);

/// How long a test waits for the probe to see the exposed dialog.
const READY_DEADLINE: Duration = Duration::from_secs(5);

/// How long a test sleeps between ready-flag polls.
const TEST_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Object path of the delayed dialog accessible object.
const DIALOG_PATH: &str = "/org/a11y/atspi/accessible/delayed_dialog";

/// The AT-SPI role number for an application root.
const APPLICATION_ROLE: u32 = 75;

/// The AT-SPI role number for a dialog.
const DIALOG_ROLE: u32 = 16;

/// The accessible name the probe waits for.
const DIALOG_NAME: &str = "Question dialogue";

/// A fake application root that publishes its dialog child only when told to.
struct DelayedRoot {
    /// Whether the dialog child is listed by `GetChildren`.
    visible: Arc<AtomicBool>,
    /// Unique bus name of this application connection.
    bus_name: Arc<Mutex<String>>,
}

/// A fake toolkit application interface served at the application root.
struct FakeApplication;

/// A fake dialog accessible object exposed at the delayed child path.
struct DelayedDialog;

// The zbus::interface expansion below calls Result::unwrap, which the repository clippy.toml bans;
// the allow covers only this block. The reason is in
// doc/troubleshooting/zbus-interface-macro-clippy-disallowed-unwrap.md.
#[allow(
    clippy::disallowed_methods,
    reason = "zbus::interface expands to writeln!(..).unwrap() in its generated introspection method"
)]
const _: () = {
    /// The properties a toolkit exposes on its application root.
    #[zbus::interface(name = "org.a11y.atspi.Application")]
    impl FakeApplication {
        /// The toolkit name.
        #[zbus(property)]
        async fn toolkit_name(&self) -> String {
            return "fake-toolkit".to_owned();
        }

        /// The toolkit version.
        #[zbus(property)]
        async fn version(&self) -> String {
            return "1".to_owned();
        }

        /// The AT-SPI version.
        #[zbus(property)]
        async fn atspi_version(&self) -> String {
            return "2.1".to_owned();
        }

        /// The application id the registry sets.
        #[zbus(property)]
        async fn id(&self) -> i32 {
            return 0;
        }

        /// Accepts the application id the registry sets.
        #[zbus(property)]
        async fn set_id(
            &mut self,
            _id: i32,
        ) {
        }
    }

    /// The application root accessible calls the probe makes.
    #[zbus::interface(name = "org.a11y.atspi.Accessible")]
    impl DelayedRoot {
        /// The application role number.
        async fn get_role(&self) -> u32 {
            return APPLICATION_ROLE;
        }

        /// The state words.
        async fn get_state(&self) -> Vec<u32> {
            return vec![0, 0];
        }

        /// Lists the dialog child only after it was exposed.
        async fn get_children(&self) -> Vec<(String, zbus::OwnedObjectPath)> {
            if !self.visible.load(Ordering::Relaxed) {
                return Vec::new();
            }
            let bus_name = self
                .bus_name
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            let Ok(path) = zbus::OwnedObjectPath::try_from(DIALOG_PATH) else {
                return Vec::new();
            };
            return vec![(bus_name, path)];
        }

        /// The application root's accessible name.
        #[zbus(property)]
        async fn name(&self) -> String {
            return "Delayed App".to_owned();
        }
    }

    /// The delayed dialog object's accessible calls.
    #[zbus::interface(name = "org.a11y.atspi.Accessible")]
    impl DelayedDialog {
        /// The dialog role number.
        async fn get_role(&self) -> u32 {
            return DIALOG_ROLE;
        }

        /// The state words.
        async fn get_state(&self) -> Vec<u32> {
            return vec![0, 0];
        }

        /// The dialog has no shown children.
        async fn get_children(&self) -> Vec<(String, zbus::OwnedObjectPath)> {
            return Vec::new();
        }

        /// The dialog's accessible name.
        #[zbus(property)]
        async fn name(&self) -> String {
            return DIALOG_NAME.to_owned();
        }
    }
};

/// Starts the service and a fake application whose dialog child starts hidden.
fn start_delayed_application() -> Result<(A11yService, Arc<AtomicBool>, zbus::Connection)> {
    let bus = Arc::new(PrivateBus::start()?);
    let service = A11yService::start(Arc::clone(&bus))?;
    let visible = Arc::new(AtomicBool::new(false));
    let bus_name = Arc::new(Mutex::new(String::new()));
    let root = DelayedRoot {
        visible: Arc::clone(&visible),
        bus_name: Arc::clone(&bus_name),
    };
    let application = crate::bus_step_bound::build_bounded(
        zbus::connection::Builder::address(service.accessibility_address())
            .serve_at(ROOT_PATH, root)
            .serve_at(ROOT_PATH, FakeApplication)
            .serve_at(DIALOG_PATH, DelayedDialog),
        "starting the delayed fake application",
    )?;
    let unique = application
        .unique_name()
        .map(ToString::to_string)
        .unwrap_or_default();
    *bus_name.lock().unwrap_or_else(PoisonError::into_inner) = unique.clone();
    let registry = bus_test_client::Proxy::new(
        &application,
        REGISTRY_NAME,
        ROOT_PATH,
        "org.a11y.atspi.Socket",
    )?;
    let plug = (unique, zbus::OwnedObjectPath::try_from(ROOT_PATH)?);
    let _desktop: (String, zbus::OwnedObjectPath) =
        registry.call("Embed", &zbus::DynamicTuple((plug,)))?;
    return Ok((service, visible, application));
}

/// Waits until the probe reports ready or fails naming the last probe error.
fn wait_until_ready(probe: &ToplevelAccessibilityProbe) -> Result<()> {
    let deadline = Instant::now() + READY_DEADLINE;
    loop {
        if probe.is_ready() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "the delayed accessible toplevel was not observed in time; last probe error: {:?}",
                probe.error()
            );
        }
        std::thread::sleep(TEST_POLL_INTERVAL);
    }
}

/// A dialog accessible object exposed later than the old fixed delay holds first focus
/// until it appears and then releases it before the fallback bound.
#[test]
fn a_delayed_accessible_toplevel_holds_first_focus_past_the_fixed_delay() -> Result<()> {
    let (service, visible, _application) = start_delayed_application()?;
    let started = Instant::now();
    let deadline = started + WINDOW_READINESS_BOUND;
    let probe = ToplevelAccessibilityProbe::start(ToplevelAccessibilityProbeStart {
        accessibility_address: service.accessibility_address(),
        expected_name: Some(DIALOG_NAME),
        excluded_bus_name: None,
    })?;
    std::thread::sleep(ACCESSIBLE_OBJECT_DELAY);
    assert!(
        !probe.is_ready(),
        "the hidden dialog must not mark the window ready"
    );
    assert!(
        !first_focus_is_due(started + OLD_FIXED_FOCUS_DELAY, deadline, Some(&probe)),
        "first focus would have been given at the old fixed 100 ms delay before the accessible object appeared"
    );
    visible.store(true, Ordering::Relaxed);
    wait_until_ready(&probe)?;
    assert!(
        first_focus_is_due(Instant::now(), deadline, Some(&probe)),
        "first focus must be due once the named accessible toplevel appeared"
    );
    return Ok(());
}

/// A dialog accessible object exposed after the fallback focus requests focus a second time
/// once its named toplevel appears.
#[test]
fn a_toplevel_that_appears_after_the_fallback_focus_requests_activation_again() -> Result<()> {
    let (service, visible, _application) = start_delayed_application()?;
    let started = Instant::now();
    let deadline = started + WINDOW_READINESS_BOUND;
    let probe = ToplevelAccessibilityProbe::start(ToplevelAccessibilityProbeStart {
        accessibility_address: service.accessibility_address(),
        expected_name: Some(DIALOG_NAME),
        excluded_bus_name: None,
    })?;
    std::thread::sleep(OLD_FIXED_FOCUS_DELAY);
    assert!(!probe.is_ready(), "the hidden dialog must stay unready");
    assert!(
        first_focus_is_due(deadline, deadline, Some(&probe)),
        "the fallback bound must release first focus before the object appeared"
    );
    assert!(
        !late_activation_is_due(true, Some(&probe)),
        "an unready toplevel must not request a second focus"
    );
    visible.store(true, Ordering::Relaxed);
    wait_until_ready(&probe)?;
    assert!(
        late_activation_is_due(true, Some(&probe)),
        "a toplevel appearing after fallback focus must request focus again"
    );
    assert!(
        !late_activation_is_due(false, Some(&probe)),
        "a toplevel ready before fallback focus must not request a second focus"
    );
    assert!(
        LATE_ACCESSIBILITY_RECOVERY_BOUND > WINDOW_READINESS_BOUND,
        "the late recovery wait must outlast the initial fallback bound"
    );
    return Ok(());
}

/// A registered application that never exposes a matching named toplevel becomes due at the bound.
#[test]
fn a_registered_app_without_a_named_toplevel_becomes_due_at_the_readiness_bound() -> Result<()> {
    let (service, _visible, _application) = start_delayed_application()?;
    let started = Instant::now();
    let deadline = started + WINDOW_READINESS_BOUND;
    let probe = ToplevelAccessibilityProbe::start(ToplevelAccessibilityProbeStart {
        accessibility_address: service.accessibility_address(),
        expected_name: Some(DIALOG_NAME),
        excluded_bus_name: None,
    })?;
    std::thread::sleep(OLD_FIXED_FOCUS_DELAY);
    assert!(!probe.is_ready(), "the hidden dialog must stay unready");
    assert!(
        !first_focus_is_due(started + OLD_FIXED_FOCUS_DELAY, deadline, Some(&probe)),
        "first focus must wait before the fallback bound while no accessible toplevel appeared"
    );
    assert!(
        first_focus_is_due(deadline, deadline, Some(&probe)),
        "first focus must be due at the fallback bound so a registered app without a toplevel still gets focus"
    );
    return Ok(());
}

/// An application that never registers on the accessibility bus still becomes due at the bound.
#[test]
fn an_unregistered_application_becomes_due_at_the_readiness_bound() -> Result<()> {
    let bus = Arc::new(PrivateBus::start()?);
    let service = A11yService::start(bus)?;
    let started = Instant::now();
    let deadline = started + WINDOW_READINESS_BOUND;
    let probe = ToplevelAccessibilityProbe::start(ToplevelAccessibilityProbeStart {
        accessibility_address: service.accessibility_address(),
        expected_name: Some(DIALOG_NAME),
        excluded_bus_name: None,
    })?;
    std::thread::sleep(OLD_FIXED_FOCUS_DELAY);
    assert!(!probe.is_ready(), "no application means no named toplevel");
    assert!(
        first_focus_is_due(deadline, deadline, Some(&probe)),
        "first focus must be due at the fallback bound so an unregistered application still gets focus"
    );
    return Ok(());
}

/// A toplevel with another name does not satisfy the expected window title.
#[test]
fn a_different_accessible_name_does_not_match_the_window() {
    assert!(toplevel_name_matches(DIALOG_NAME, Some(DIALOG_NAME)));
    assert!(!toplevel_name_matches("Other window", Some(DIALOG_NAME)));
    assert!(!toplevel_name_matches("", Some(DIALOG_NAME)));
    assert!(toplevel_name_matches("Any named window", None));
    assert!(!toplevel_name_matches("", None));
}
