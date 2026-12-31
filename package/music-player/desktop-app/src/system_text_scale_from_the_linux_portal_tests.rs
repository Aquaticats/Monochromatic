//! The text scale is read and followed from a portal on a connection of the test's own,
//! one end of a socket pair,
//! so no session bus is asked.

/// The other end of the connection,
/// serving.
use std::os::unix::net::UnixStream;
/// Where the answers are collected.
use std::sync::mpsc;
/// A value shared between the test and the stand-in portal.
use std::sync::{
    Arc,
    Mutex,
};

/// A D-Bus value of any type.
use zbus::Variant;

/// Captures the log records the following thread writes.
use crate::logging::log_capture::capture_records;

/// What is under test.
use super::{
    GNOME_KEY,
    GNOME_NAMESPACE,
    KDE_KEY,
    KDE_NAMESPACE,
    LARGEST_FONT_SCALE,
    PATH,
    SETTINGS,
    SMALLEST_FONT_SCALE,
    listen,
    tell_no_answer,
};

/// The KDE font string the portal answered on the owner's desktop on 2026-12-31,
/// with its second field replaced by the size under test.
fn kde_font(points: &str) -> String {
    return format!("Inter Variable,{points},-1,5,400,0,0,0,0,0,0,0,0,0,0,1,,0,0");
}

/// The portal,
/// in a module of its own so the lint's expectation covers what the macro writes.
mod portal {
    #![expect(
        clippy::disallowed_methods,
        reason = "the unwrap is written by zbus's interface macro, not here"
    )]

    /// A D-Bus value of any type.
    use zbus::{
        OwnedVariant,
        Variant,
    };

    /// A value shared between the test and this stand-in portal.
    use std::sync::{
        Arc,
        Mutex,
    };

    /// The setting's namespaces and keys.
    use super::{
        GNOME_KEY,
        GNOME_NAMESPACE,
        KDE_KEY,
        KDE_NAMESPACE,
    };

    /// What the stand-in portal currently answers.
    pub(super) struct Answers {
        /// GNOME's factor,
        /// or nothing when the key is absent.
        pub(super) gnome: Option<f64>,
        /// KDE's General font string,
        /// or nothing when the key is absent.
        pub(super) kde_font: Option<String>,
        /// Whether GNOME answers text instead of a double.
        pub(super) gnome_as_text: bool,
        /// Whether KDE answers a double instead of a font string.
        pub(super) kde_as_number: bool,
    }

    /// A portal whose two settings answer with what `answers` holds.
    pub(super) struct Portal {
        /// The answers the test changes between signals.
        pub(super) answers: Arc<Mutex<Answers>>,
    }

    #[zbus::interface(name = "org.freedesktop.portal.Settings")]
    impl Portal {
        /// Answers one setting's value,
        /// or an unknown-property error when that key is absent.
        fn read_one(
            &self,
            namespace: &str,
            key: &str,
        ) -> zbus::fdo::Result<OwnedVariant> {
            let stored = self
                .answers
                .lock()
                .expect("the stand-in portal answers are readable");
            if namespace == GNOME_NAMESPACE && key == GNOME_KEY {
                let Some(scale) = stored.gnome else {
                    return Err(zbus::fdo::Error::UnknownProperty(format!(
                        "Unknown property '{namespace} {key}'"
                    )));
                };
                let value: Variant<'static> = if stored.gnome_as_text {
                    Variant::from("1.5")
                } else {
                    Variant::from(scale)
                };
                return OwnedVariant::try_from(value)
                    .map_err(|error| return zbus::fdo::Error::Failed(error.to_string()));
            }
            if namespace == KDE_NAMESPACE && key == KDE_KEY {
                let Some(font) = stored.kde_font.as_ref() else {
                    return Err(zbus::fdo::Error::UnknownProperty(format!(
                        "Unknown property '{namespace} {key}'"
                    )));
                };
                let value: Variant<'static> = if stored.kde_as_number {
                    Variant::from(15.0_f64)
                } else {
                    Variant::from(font.to_owned())
                };
                return OwnedVariant::try_from(value)
                    .map_err(|error| return zbus::fdo::Error::Failed(error.to_string()));
            }
            return Err(zbus::fdo::Error::UnknownProperty(format!(
                "Unknown property '{namespace} {key}'"
            )));
        }
    }
}

/// The stand-in portal under test.
use portal::{
    Answers,
    Portal,
};

/// One stand-in portal and one listener over a socket pair.
struct Session {
    /// The serving end,
    /// dropped to end the listener.
    serving: zbus::Connection,
    /// The stand-in portal's answers,
    /// changed before each signal.
    answers: Arc<Mutex<Answers>>,
    /// The factors the listener was told.
    heard: mpsc::Receiver<f32>,
    /// The listening thread and what it logged.
    client: std::thread::JoinHandle<(zbus::Result<()>, String)>,
}

/// Methods of the test session.
impl Session {
    /// Starts the stand-in portal with the two answers and one listener.
    fn start(
        gnome: Option<f64>,
        kde_font: Option<&str>,
    ) -> Session {
        let answers: Arc<Mutex<Answers>> = Arc::new(Mutex::new(Answers {
            gnome,
            kde_font: kde_font.map(|font: &str| -> String {
                return font.to_owned();
            }),
            gnome_as_text: false,
            kde_as_number: false,
        }));
        let (near, far) = UnixStream::pair().expect("a socket pair");
        let served_answers = Arc::clone(&answers);
        let server = std::thread::spawn(move || {
            return zbus::block_on(async move {
                far.set_nonblocking(true).expect("non-blocking");
                return zbus::connection::Builder::unix_stream(far)
                    .server(zbus::Guid::generate())
                    .p2p()
                    .serve_at(
                        PATH,
                        Portal {
                            answers: served_answers,
                        },
                    )
                    .build()
                    .await
                    .expect("the server's end");
            });
        });
        let (told, heard) = mpsc::channel::<f32>();
        let client = std::thread::spawn(move || {
            near.set_nonblocking(true).expect("non-blocking");
            let mut outcome: zbus::Result<()> = Ok(());
            let records: String = capture_records(None, || {
                outcome = zbus::block_on(async move {
                    let connection = zbus::connection::Builder::unix_stream(near)
                        .p2p()
                        .build()
                        .await?;
                    return listen(&connection, move |factor: f32| {
                        let _ = told.send(factor);
                    })
                    .await;
                });
            });
            return (outcome, records);
        });
        let serving = server.join().expect("the server thread");
        return Session {
            serving,
            answers,
            heard,
            client,
        };
    }

    /// The next factor the listener is told.
    fn heard(&self) -> f32 {
        return self
            .heard
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the listener is told");
    }

    /// Changes GNOME's factor and signals it.
    fn change_gnome(
        &self,
        scale: f64,
    ) {
        let mut answers = self
            .answers
            .lock()
            .expect("the stand-in portal answers are writable");
        answers.gnome = Some(scale);
        answers.gnome_as_text = false;
        drop(answers);
        self.emit(GNOME_NAMESPACE, GNOME_KEY, Variant::from(scale));
    }

    /// Changes KDE's General font and signals it.
    fn change_kde_font(
        &self,
        font: &str,
    ) {
        let mut answers = self
            .answers
            .lock()
            .expect("the stand-in portal answers are writable");
        answers.kde_font = Some(font.to_owned());
        answers.kde_as_number = false;
        drop(answers);
        self.emit(KDE_NAMESPACE, KDE_KEY, Variant::from(font.to_owned()));
    }

    /// Emits one `SettingChanged` signal.
    fn emit(
        &self,
        namespace: &str,
        key: &str,
        value: Variant<'static>,
    ) {
        zbus::block_on(self.serving.emit_signal(
            None::<&str>,
            PATH,
            SETTINGS,
            "SettingChanged",
            &(namespace, key, value),
        ))
        .expect("the change is told");
    }

    /// Ends the listening and returns what it logged.
    /// The connection closing makes the listener return its socket error;
    /// the test only reads what was logged before that.
    fn finish(self) -> String {
        drop(self.serving);
        let (_outcome, records) = self.client.join().expect("the client thread");
        return records;
    }
}

#[test]
fn what_the_portal_says_is_told_at_once_and_at_every_change() {
    let fifteen_points: String = kde_font("15");
    let session = Session::start(Some(1.25), Some(&fifteen_points));
    assert_eq!(
        session.heard(),
        1.875_f32,
        "GNOME's factor times KDE's font factor"
    );
    let ten_points: String = kde_font("10");
    session.change_kde_font(&ten_points);
    assert_eq!(
        session.heard(),
        1.25_f32,
        "the KDE font at its default 10 pt"
    );
    session.emit("org.example", GNOME_KEY, Variant::from(1.5_f64));
    session.change_gnome(2.0);
    assert_eq!(session.heard(), 2.0_f32, "an unrelated setting is not told");
    let twelve_points: String = kde_font("12");
    session.change_kde_font(&twelve_points);
    assert_eq!(session.heard(), 2.4_f32, "both settings multiply again");
    drop(session.finish());
}

#[test]
fn a_kde_font_size_of_any_shape_stays_inside_the_table() {
    let twelve_and_a_half: String = kde_font("12.5");
    let session = Session::start(Some(1.0), Some(&twelve_and_a_half));
    assert_eq!(session.heard(), 1.25_f32, "a decimal font size");
    session.change_kde_font("Inter Variable");
    assert_eq!(session.heard(), 1.0_f32, "a font with no size field");
    let fifteen_points: String = kde_font("15");
    session.change_kde_font(&fifteen_points);
    assert_eq!(session.heard(), 1.5_f32, "a larger font");
    let zero_points: String = kde_font("0");
    session.change_kde_font(&zero_points);
    assert_eq!(session.heard(), 1.0_f32, "a zero font size");
    session.change_kde_font(&fifteen_points);
    assert_eq!(session.heard(), 1.5_f32, "the larger font again");
    session.change_kde_font("Inter Variable,nonsense,-1");
    assert_eq!(session.heard(), 1.0_f32, "a nonsense font size");
    let huge_font: String = kde_font("1000");
    session.change_kde_font(&huge_font);
    assert_eq!(
        session.heard(),
        LARGEST_FONT_SCALE as f32,
        "a huge font size stays in the table"
    );
    let tiny_font: String = kde_font("1");
    session.change_kde_font(&tiny_font);
    assert_eq!(
        session.heard(),
        SMALLEST_FONT_SCALE as f32,
        "a tiny font size stays in the table"
    );
    let negative_font: String = kde_font("-5");
    session.change_kde_font(&negative_font);
    assert_eq!(session.heard(), 1.0_f32, "a negative font size");
    drop(session.finish());
}

#[test]
fn a_missing_setting_counts_as_100_percent() {
    let session = Session::start(Some(1.5), None);
    assert_eq!(
        session.heard(),
        1.5_f32,
        "a missing KDE font leaves GNOME's factor"
    );
    session.change_gnome(1.0);
    assert_eq!(session.heard(), 1.0_f32, "GNOME's answer changes");
    drop(session.finish());
}

#[test]
fn the_log_line_names_the_factor_and_where_it_came_from() {
    let fifteen_points: String = kde_font("15");
    let session = Session::start(Some(1.25), Some(&fifteen_points));
    assert_eq!(session.heard(), 1.875_f32);
    let records: String = session.finish();
    assert!(
        records.contains("factor=1.875"),
        "the factor is logged: {records:?}"
    );
    assert!(
        records.contains("org.gnome.desktop.interface text-scaling-factor")
            && records.contains("org.kde.kdeglobals.General font"),
        "the settings it came from are logged: {records:?}"
    );
    let silent = Session::start(None, None);
    assert_eq!(silent.heard(), 1.0_f32, "no answer is 100%");
    let silent_records: String = silent.finish();
    assert!(
        silent_records.contains("factor=1.0"),
        "the fallback factor is logged: {silent_records:?}"
    );
    assert!(
        silent_records.contains("no answer from the settings portal"),
        "the source is logged: {silent_records:?}"
    );
}

#[test]
fn a_missing_gnome_setting_leaves_only_kde_s_font() {
    let fifteen_points: String = kde_font("15");
    let session = Session::start(None, Some(&fifteen_points));
    assert_eq!(session.heard(), 1.5_f32, "only the KDE font counts");
    let records: String = session.finish();
    assert!(
        records.contains("org.kde.kdeglobals.General font")
            && !records.contains("org.gnome.desktop.interface"),
        "the source names only KDE: {records:?}"
    );
}

#[test]
fn a_gnome_factor_outside_google_s_table_stays_inside_it() {
    let ten_points: String = kde_font("10");
    let session = Session::start(Some(0.1), Some(&ten_points));
    assert_eq!(
        session.heard(),
        SMALLEST_FONT_SCALE as f32,
        "a tiny GNOME factor clamps to the smallest"
    );
    session.change_gnome(100.0);
    assert_eq!(
        session.heard(),
        LARGEST_FONT_SCALE as f32,
        "a huge GNOME factor clamps to the largest"
    );
    session.change_gnome(0.0);
    assert_eq!(
        session.heard(),
        1.0_f32,
        "a zero GNOME factor counts as 100%"
    );
    drop(session.finish());
}

#[test]
fn a_setting_of_the_wrong_type_counts_as_no_answer() {
    let fifteen_points: String = kde_font("15");
    let session = Session::start(Some(2.0), None);
    assert_eq!(session.heard(), 2.0_f32, "GNOME's factor alone");
    {
        let mut answers = session
            .answers
            .lock()
            .expect("the stand-in portal answers are writable");
        answers.gnome_as_text = true;
        drop(answers);
    }
    session.emit(GNOME_NAMESPACE, GNOME_KEY, Variant::from("1.5"));
    assert_eq!(
        session.heard(),
        1.0_f32,
        "a wrongly typed GNOME answer is ignored"
    );
    session.change_kde_font(&fifteen_points);
    assert_eq!(session.heard(), 1.5_f32, "KDE's font still answers");
    {
        let mut answers = session
            .answers
            .lock()
            .expect("the stand-in portal answers are writable");
        answers.kde_as_number = true;
        drop(answers);
    }
    session.emit(KDE_NAMESPACE, KDE_KEY, Variant::from(15.0_f64));
    assert_eq!(
        session.heard(),
        1.0_f32,
        "a wrongly typed KDE answer is ignored"
    );
    drop(session.finish());
}

#[test]
fn no_portal_connection_tells_100_percent_and_logs_it() {
    let (told, heard) = mpsc::channel::<f32>();
    let records: String = capture_records(None, || {
        tell_no_answer(&|factor: f32| {
            let _ = told.send(factor);
        });
    });
    assert_eq!(
        heard.recv_timeout(monochromatic_waiting_in_tests::A_HANG),
        Ok(1.0_f32)
    );
    assert!(
        records.contains("factor=1.0"),
        "the factor is logged: {records:?}"
    );
    assert!(
        records.contains("no answer from the settings portal"),
        "the source is logged: {records:?}"
    );
}
