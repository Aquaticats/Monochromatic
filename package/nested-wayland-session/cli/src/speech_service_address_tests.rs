//! Unit tests for speech service address parsing and resolution.

/// Imports the items under test from the parent module.
use super::{
    SpeechServiceAddress,
    resolve_user_speech_service_address,
};

/// Imports `OsStr` for passing explicit environment values.
use std::ffi::OsStr;

/// Imports `Path` for the runtime directory fixture.
use std::path::Path;

/// Imports `PathBuf` for the expected Unix socket path.
use std::path::PathBuf;

/// Unix socket addresses keep colons in their path and canonicalize through one spelling.
#[test]
fn unix_socket_addresses_parse_and_format() {
    let runtime = Path::new("/run/user/1000");
    let default = SpeechServiceAddress::parse_environment_value("unix_socket", runtime)
        .expect("bare unix_socket uses the default path");
    assert_eq!(
        default,
        SpeechServiceAddress::UnixSocket(
            "/run/user/1000/speech-dispatcher/speechd.sock".to_owned(),
        ),
    );
    assert_eq!(
        default.configuration_text(),
        "unix_socket:/run/user/1000/speech-dispatcher/speechd.sock",
    );
    assert_eq!(
        default.describe(),
        "unix socket /run/user/1000/speech-dispatcher/speechd.sock",
    );
    let explicit = SpeechServiceAddress::parse_environment_value(
        "unix_socket:/run/user/1000/a:b/speechd.sock",
        runtime,
    )
    .expect("a colon stays inside the Unix socket path");
    assert_eq!(
        explicit.configuration_text(),
        "unix_socket:/run/user/1000/a:b/speechd.sock",
    );
    let round_trip = SpeechServiceAddress::parse_configuration_text(&explicit.configuration_text())
        .expect("canonical configuration text parses");
    assert_eq!(round_trip, explicit);
}

/// Inet socket addresses take the libspeechd defaults and an explicit host and port.
#[test]
fn inet_socket_addresses_take_defaults_and_explicit_values() {
    let runtime = Path::new("/run/user/1000");
    for (text, expected) in [
        (
            "inet_socket",
            SpeechServiceAddress::InetSocket {
                host: "127.0.0.1".to_owned(),
                port: 6560,
            },
        ),
        (
            "inet_socket:localhost",
            SpeechServiceAddress::InetSocket {
                host: "localhost".to_owned(),
                port: 6560,
            },
        ),
        (
            "inet_socket:127.0.0.1:7000",
            SpeechServiceAddress::InetSocket {
                host: "127.0.0.1".to_owned(),
                port: 7000,
            },
        ),
    ] {
        let parsed = SpeechServiceAddress::parse_environment_value(text, runtime)
            .unwrap_or_else(|error| panic!("{text:?} should parse: {error}"));
        assert_eq!(parsed, expected, "{text}");
        let round_trip = SpeechServiceAddress::parse_configuration_text(
            parsed.configuration_text().as_str(),
        )
        .expect("canonical inet text parses");
        assert_eq!(round_trip, parsed, "{text}");
    }
}

/// Malformed addresses name the variable and the expected forms.
#[test]
fn malformed_addresses_name_the_variable() {
    let runtime = Path::new("/run/user/1000");
    for text in [
        "",
        "unix_socket:",
        "inet_socket:",
        "inet_socket::7000",
        "inet_socket:host:0",
        "inet_socket:host:99999",
        "inet_socket:host:port",
        "inet_socket:host:7000:extra",
        "tcp:host:7000",
        "/run/user/1000/speechd.sock",
    ] {
        let error = SpeechServiceAddress::parse_environment_value(text, runtime)
            .expect_err("malformed address must fail");
        let message = format!("{error:#}");
        assert!(
            message.contains("SPEECHD_ADDRESS") || message.contains("user speech service"),
            "{text:?}: {message}"
        );
    }
    let no_default = SpeechServiceAddress::parse_configuration_text("unix_socket")
        .expect_err("canonical configuration needs a path");
    assert!(
        format!("{no_default:#}").contains("user speech service"),
        "{no_default:#}"
    );
}

/// Resolution uses SPEECHD_ADDRESS when present and the default socket when absent.
#[test]
fn resolution_uses_the_environment_or_the_default_socket() {
    let runtime = Path::new("/run/user/1000");
    let absent = resolve_user_speech_service_address(None, runtime)
        .expect("absence resolves to the default socket");
    assert_eq!(
        absent,
        "unix_socket:/run/user/1000/speech-dispatcher/speechd.sock",
    );
    let present = resolve_user_speech_service_address(
        Some(OsStr::new("unix_socket:/run/user/1000/private.sock")),
        runtime,
    )
    .expect("explicit address resolves");
    assert_eq!(present, "unix_socket:/run/user/1000/private.sock");
    let expected_path = PathBuf::from("/run/user/1000/speech-dispatcher/speechd.sock");
    assert_eq!(
        SpeechServiceAddress::parse_configuration_text(absent.as_str())
            .expect("default canonical text parses"),
        SpeechServiceAddress::UnixSocket(expected_path.display().to_string()),
    );
}
