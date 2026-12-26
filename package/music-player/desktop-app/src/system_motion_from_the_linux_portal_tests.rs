//! The setting is read and followed from a portal on a connection of the test's own,
//! one end of a socket pair,
//! so no session bus is asked.

/// The other end of the connection,
/// serving.
use std::os::unix::net::UnixStream;
/// Where the answers are collected.
use std::sync::mpsc;
/// How long an answer may take before the test gives up.
use std::time::Duration;

/// A D-Bus value of any type.
use zbus::Variant;

/// What is under test.
use super::{
    APPEARANCE,
    KEY,
    PATH,
    SETTINGS,
    listen,
};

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

    /// The setting's namespace and key.
    use super::{
        APPEARANCE,
        KEY,
    };

    /// A portal whose setting reads as `reduced`.
    pub(super) struct Portal {
        pub(super) reduced: u32,
    }

    #[zbus::interface(name = "org.freedesktop.portal.Settings")]
    impl Portal {
        fn read_one(
            &self,
            namespace: &str,
            key: &str,
        ) -> zbus::fdo::Result<OwnedVariant> {
            assert_eq!((namespace, key), (APPEARANCE, KEY));
            return OwnedVariant::try_from(Variant::from(self.reduced))
                .map_err(|error| return zbus::fdo::Error::Failed(error.to_string()));
        }
    }
}

/// The portal under test.
use portal::Portal;

#[test]
fn what_the_portal_says_is_told_at_once_and_at_every_change() {
    let (near, far) = UnixStream::pair().expect("a socket pair");
    let (told, heard) = mpsc::channel::<bool>();
    let server = std::thread::spawn(move || {
        return zbus::block_on(async move {
            far.set_nonblocking(true).expect("non-blocking");
            let serving = zbus::connection::Builder::unix_stream(far)
                .server(zbus::Guid::generate())
                .p2p()
                .serve_at(
                    PATH,
                    Portal {
                        reduced: 1,
                    },
                )
                .build()
                .await
                .expect("the server's end");
            return serving;
        });
    });
    let client = std::thread::spawn(move || {
        near.set_nonblocking(true).expect("non-blocking");
        let outcome: zbus::Result<()> = zbus::block_on(async move {
            let connection = zbus::connection::Builder::unix_stream(near)
                .p2p()
                .build()
                .await?;
            return listen(&connection, move |less| {
                let _ = told.send(less);
            })
            .await;
        });
        return outcome;
    });
    let serving = server.join().expect("the server thread");
    let wait = Duration::from_secs(10);
    assert_eq!(heard.recv_timeout(wait), Ok(true), "read at the start");
    for (namespace, value, expected) in [
        (APPEARANCE, 0_u32, Some(false)),
        ("org.example", 1, None),
        (APPEARANCE, 1, Some(true)),
        (APPEARANCE, 7, Some(false)),
    ] {
        zbus::block_on(serving.emit_signal(
            None::<&str>,
            PATH,
            SETTINGS,
            "SettingChanged",
            &(namespace, KEY, Variant::from(value)),
        ))
        .expect("the change is told");
        if let Some(less) = expected {
            assert_eq!(heard.recv_timeout(wait), Ok(less), "{namespace} {value}");
        }
    }
    drop(serving);
    drop(client);
}
