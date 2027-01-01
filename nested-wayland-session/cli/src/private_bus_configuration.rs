//! The `dbus-daemon` configuration of the private buses:
//!  the stock session bus with no service directories,
//! and XML escaping for a service directory path.

/// Configuration of the private bus:
///  the stock session bus minus every service directory.
///
/// What:
///      `pub(crate) const PRIVATE_BUS_CONFIG: &str = r#"..."#;`.
///  A string baked into the binary.
///           `r#"..."#` is a raw string literal:
///  backslashes and quotes inside it are literal text,
///  so the XML needs no escaping.
///  It keeps the stock `session.conf` elements that make this a session bus (`<type>`,
///  `<keep_umask/>`,
///  `<auth>`,
///  the allow-all policy,
///  the `<limit>` values,
///  without which the daemon's built-in limits apply and Orca runs out of pending replies) and omits `<standard_session_servicedirs/>`,
///  every `<servicedir>`,
///  and every `<include>`/`<includedir>`,
///  which could add service directories back.
/// Why:
///       Without a service directory the daemon has no `.service` file to read,
///  so a hosted client asking it to start a name (as `slint-viewer` did for `org.a11y.Bus`)
///           gets `org.freedesktop.DBus.Error.ServiceUnknown` at once,
///  and no host program is ever executed for it.
///  `dbus-daemon` refuses a configuration without `<listen>`,
///           so the element names a path that cannot be bound;
///  the `--address` option,
///  which the daemon documents as overriding `<listen>`,
///  supplies the real socket.
/// Gotcha:
///    No path is interpolated into this text,
///  so no XML escaping is needed.
///  Adding one later would make the text a syntax boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_BUS_CONFIG = `<busconfig>...</busconfig>`;
/// ```
pub(crate) const PRIVATE_BUS_CONFIG: &str = r#"<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <keep_umask/>
  <listen>unix:path=/dev/null/replaced-by-the-address-option</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
  <limit name="max_incoming_bytes">1000000000</limit>
  <limit name="max_incoming_unix_fds">250000000</limit>
  <limit name="max_outgoing_bytes">1000000000</limit>
  <limit name="max_outgoing_unix_fds">250000000</limit>
  <limit name="max_message_size">1000000000</limit>
  <limit name="service_start_timeout">120000</limit>
  <limit name="auth_timeout">240000</limit>
  <limit name="pending_fd_timeout">150000</limit>
  <limit name="max_completed_connections">100000</limit>
  <limit name="max_incomplete_connections">10000</limit>
  <limit name="max_connections_per_user">100000</limit>
  <limit name="max_pending_service_starts">10000</limit>
  <limit name="max_names_per_connection">50000</limit>
  <limit name="max_match_rules_per_connection">50000</limit>
  <limit name="max_replies_per_connection">50000</limit>
</busconfig>
"#;

/// Escape a path for use inside one XML element.
///
/// What:
///      `pub(crate) fn xml_escape(text: &str) -> String`.
/// Why:
///       The service directory path is interpolated into the D-Bus XML configuration
///  and must not break its syntax when a runtime path holds an ampersand or angle bracket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const xmlEscape = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&apos;");
/// ```
pub(crate) fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    return out;
}
