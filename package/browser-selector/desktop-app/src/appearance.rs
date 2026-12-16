//! Reads the desktop color scheme before the picker window is shown.

// What: Brings the GLib conversion trait into scope.
// Why: The portal call needs a tuple converted into a GVariant argument.
use gio::glib::prelude::ToVariant;
// What: Names the shared Slint color-scheme enum.
// Why: The context and this module must speak about the same three states.
use slint::language::ColorScheme;

// What: Names the portal service that owns desktop appearance settings.
// Why: The color-scheme key lives under this well-known bus name.
const PORTAL_SERVICE: &str = "org.freedesktop.portal.Desktop";
// What: Names the portal object path.
// Why: Method calls must address the settings object by its fixed path.
const PORTAL_OBJECT_PATH: &str = "/org/freedesktop/portal/desktop";
// What: Names the portal settings interface.
// Why: The appearance read method belongs to this interface.
const SETTINGS_INTERFACE: &str = "org.freedesktop.portal.Settings";
// What: Names the namespace holding the appearance keys.
// Why: The color-scheme key is namespaced with the desktop appearance group.
const APPEARANCE_NAMESPACE: &str = "org.freedesktop.appearance";
// What: Names the key reporting the preferred color scheme.
// Why: The portal stores dark/light preference under this key.
const COLOR_SCHEME_KEY: &str = "color-scheme";
// What: Tells Gio not to time out the portal query.
// Why: A slow portal must delay the window instead of letting a wrong ground show.
const PORTAL_NO_TIMEOUT_MSEC: i32 = i32::MAX;

/// What: Asks the portal for the preferred color scheme without a deadline.
/// Why: The window must know its ground before it is mapped on slow disks.
/// In TS: `initialColorScheme(): ColorScheme`
pub(crate) fn initial_color_scheme() -> ColorScheme {
    // What: Reads the portal value, or `None` when the portal is unavailable.
    // Why: A failed query falls back to Slint's own unknown-scheme handling.
    let value = portal_color_scheme();
    // What: Maps the raw portal answer onto Slint's scheme.
    // Why: Value 1 is dark and value 2 is light; every other answer is unknown.
    match value {
        // What: A dark preference is forwarded to Slint.
        // Why: The first frame then paints the dark palette.
        Some(1) => return ColorScheme::Dark,
        // What: A light preference is forwarded to Slint.
        // Why: The first frame then paints the light palette.
        Some(2) => return ColorScheme::Light,
        // What: Any other or absent answer stays unknown.
        // Why: Slint's winit backend then applies its own portal query.
        _ => return ColorScheme::Unknown,
    }
}

/// What: Reads the color-scheme key through the portal's settings interface.
/// Why: Wraps the D-Bus details so the caller only sees an optional value.
/// In TS: `portalColorScheme(): number | undefined`
fn portal_color_scheme() -> Option<u32> {
    // What: Opens the session bus connection.
    // Why: Without a session bus there is no portal to ask.
    let connection = gio::bus_get_sync(gio::BusType::Session, None::<&gio::Cancellable>).ok()?;
    // What: Packs the namespace and key into the method argument tuple.
    // Why: Settings methods take the key as two separate strings.
    let parameters = (APPEARANCE_NAMESPACE, COLOR_SCHEME_KEY).to_variant();
    // What: Declares the reply as a single-element tuple holding a variant.
    // Why: The portal wraps every setting value in a D-Bus variant.
    let reply_type = gio::glib::VariantTy::new("(v)").ok()?;
    // What: Tries the current method name first.
    // Why: Newer portals expose `ReadOne` while older ones only have `Read`.
    let reply = match call_read(&connection, "ReadOne", &parameters, reply_type) {
        // What: A successful read returns its reply tuple.
        // Why: The value still needs unwrapping below.
        Ok(reply) => reply,
        // What: An unknown-method error falls back to the older method name.
        // Why: Older portals reject `ReadOne` but answer `Read`.
        Err(error) if is_unknown_method(&error) => {
            call_read(&connection, "Read", &parameters, reply_type).ok()?
        }
        // What: Any other error means the value is unavailable.
        // Why: The caller keeps the unknown scheme on failure.
        Err(_) => return None,
    };
    // What: Pulls the setting value out of the `(v)` reply and any extra variant layer.
    // Why: `ReadOne` wraps once while old `Read` wraps twice.
    let mut inner = reply.try_child_value(0)?;
    // What: Unboxes every enclosing variant container.
    // Why: The color-scheme key itself is a uint32, not a variant.
    while inner.is::<gio::glib::Variant>() {
        // What: Replaces the variant container with its payload.
        // Why: Old portals may nest the payload twice.
        inner = inner.as_variant()?;
    }
    // What: Reads the unboxed value as an unsigned integer.
    // Why: The color-scheme key is defined as a uint32.
    return inner.get::<u32>();
}

/// What: Calls one synchronous portal read method without a timeout.
/// Why: Keeps both method names on the same call shape and timeout.
/// In TS: `callRead(connection, method, parameters, replyType): Variant`
fn call_read(
    // What: The open session bus connection.
    // Why: The call goes through this connection.
    connection: &gio::DBusConnection,
    // What: The method name (`ReadOne` or `Read`).
    // Why: Older and newer portals disagree on the method name.
    method: &str,
    // What: The already packed key argument tuple.
    // Why: Both calls share the same key payload.
    parameters: &gio::glib::Variant,
    // What: The expected `(v)` reply type.
    // Why: Asking Gio to check the type rejects malformed replies early.
    reply_type: &gio::glib::VariantTy,
) -> Result<gio::glib::Variant, gio::glib::Error> {
    // What: Runs the blocking call with the wait cap.
    // Why: The reply must arrive within the cap or be abandoned.
    return connection.call_sync(
        // What: Addresses the portal service.
        // Why: The portal owns the settings object.
        Some(PORTAL_SERVICE),
        // What: Addresses the portal object path.
        // Why: Methods live on the fixed path.
        PORTAL_OBJECT_PATH,
        // What: Addresses the settings interface.
        // Why: The read methods belong to it.
        SETTINGS_INTERFACE,
        // What: Chooses the method variant under test.
        // Why: Callers try `ReadOne` then `Read`.
        method,
        // What: Sends the key tuple as arguments.
        // Why: The portal needs namespace and key.
        Some(parameters),
        // What: Checks the reply type.
        // Why: A malformed reply then yields a clear error.
        Some(reply_type),
        // What: Uses default call flags.
        // Why: No special routing or auto-start behavior is needed.
        gio::DBusCallFlags::NONE,
        // What: Applies the no-timeout setting.
        // Why: A late portal must not release the window with an unknown scheme.
        PORTAL_NO_TIMEOUT_MSEC,
        // What: Passes no cancellable.
        // Why: The bounded timeout already ends the wait.
        None::<&gio::Cancellable>,
    );
}

/// What: Checks whether an error means the portal lacks the chosen method.
/// Why: Only an unknown-method error justifies retrying the older name.
/// In TS: `isUnknownMethod(error): boolean`
fn is_unknown_method(
    // What: The failed portal call's error.
    // Why: Its D-Bus error name decides whether to fall back.
    error: &gio::glib::Error,
) -> bool {
    // What: Reads the error through the D-Bus error domain.
    // Why: The D-Bus name is unavailable through the generic error message.
    return matches!(
        // What: Extracts the D-Bus error value.
        // Why: The remote error name lives on that type.
        error.kind::<gio::DBusError>(),
        // What: Only `UnknownMethod` triggers the fallback.
        // Why: Other failures mean the portal cannot answer at all.
        Some(gio::DBusError::UnknownMethod)
    );
}
