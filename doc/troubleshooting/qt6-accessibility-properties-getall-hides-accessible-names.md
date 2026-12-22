# Qt 6.12.1 answers Properties.Get for org.a11y.atspi.Accessible but not Properties.GetAll, so zbus's cached read returns empty accessible names

## Symptom

In a `--screen-reader orca` session hosting a Qt Quick application,
Orca 51.2 spoke the window title and the focused button,
but the session's `a11y` control command listed every Qt object with an empty `name=`:

```text
depth=0 role=application name= states=enabled,sensitive,showing,visible bounds=0,0,0,0;
depth=1 role=frame name= states=enabled,sensitive,showing,visible bounds=0,0,1280,720;
depth=2 role=filler name= states=enabled,sensitive,showing,visible bounds=0,0,1280,720;
depth=3 role=push%20button name= states=enabled,focusable,focused,sensitive,showing,visible bounds=584,336,75,32
```

The same session's `a11y` command showed names for Slint and GTK 4 applications.
Qt itself answered the name when asked with the D-Bus property `Get` method:

```text
$ busctl --address="$A11Y_BUS" call "$APP" /org/a11y/atspi/accessible/root \
    org.freedesktop.DBus.Properties Get ss org.a11y.atspi.Accessible Name
v s "Qml Runtime"

$ busctl --address="$A11Y_BUS" call "$APP" /org/a11y/atspi/accessible/root \
    org.freedesktop.DBus.Properties GetAll s org.a11y.atspi.Accessible
Call failed: Interface org.a11y.atspi.Accessible was not found in object /org/a11y/atspi/accessible/root
```

## Root cause

Qt implements `org.freedesktop.DBus.Properties` requests by rewriting the property request into a method name and dispatching it on the AT-SPI interface:

```cpp
// qtbase v6.12.1: src/gui/accessible/linux/atspiadaptor.cpp:1541-1549
    // handle properties like regular functions
    if (interface == "org.freedesktop.DBus.Properties"_L1) {
        const auto arguments = message.arguments();
        if (arguments.size() > 0) {
            interface = arguments.at(0).toString();
            if (arguments.size() > 1) // e.g. Get/Set + Name
                function = function + arguments.at(1).toString();
        }
    }
```

See [`atspiadaptor.cpp` `handleMessage`](https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/gui/accessible/linux/atspiadaptor.cpp#L1541-L1549).
For `Properties.Get("org.a11y.atspi.Accessible", "Name")` this turns the member into `GetName`.
`accessibleInterface` answers that name:

```cpp
// qtbase v6.12.1: src/gui/accessible/linux/atspiadaptor.cpp:1650-1654
    if (function == "GetRole"_L1) {
        sendReply(connection, message, (uint) getRole(interface));
    } else if (function == "GetName"_L1) {
        sendReply(connection, message, QVariant::fromValue(QDBusVariant(interface->text(QAccessible::Name))));
    } else if (function == "GetRoleName"_L1) {
```

See [`atspiadaptor.cpp` `accessibleInterface`](https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/gui/accessible/linux/atspiadaptor.cpp#L1650-L1654).
`GetAll` becomes `GetAll` too,
but `accessibleInterface` has no `GetAll` branch;
`rg -n "GetAll" src/gui/accessible/linux/atspiadaptor.cpp` returned no matches in v6.12.1.
Qt therefore fails the `Properties.GetAll` call before it can report any property.

The session's accessibility tree reader used a zbus proxy with the default property-cache mode.
zbus's default `CacheProperties::Lazily` populates the cache with `Properties.GetAll`
before `Proxy::get_property` reads a property:

```rust
// zbus 6.8.0: zbus/src/proxy/mod.rs:784-792
        if let Some(cache) = self.get_property_cache() {
            cache.ready().await?;
        }
        if let Some(value) = self.cached_property(property_name)? {
            return Ok(value);
        }

        let value = self.get_proxy_property(property_name).await?;
        convert_property_value(&value)
```

See [`zbus/src/proxy/mod.rs` `get_property`](https://github.com/z-galaxy/zbus/blob/addc0c7e2e42b2316718a1b17bf1d7d5a39a4e26/zbus/src/proxy/mod.rs#L780-L793) and [`zbus/src/proxy/builder.rs` `CacheProperties`](https://github.com/z-galaxy/zbus/blob/addc0c7e2e42b2316718a1b17bf1d7d5a39a4e26/zbus/src/proxy/builder.rs#L13-L22).
The cache's initializer sends `GetAll` in [`zbus/src/proxy/mod.rs`](https://github.com/z-galaxy/zbus/blob/addc0c7e2e42b2316718a1b17bf1d7d5a39a4e26/zbus/src/proxy/mod.rs#L340-L352).
For Qt that call returns an error,
so `cache.ready().await?` returned before the fallback `Properties.Get` line could run.
Before this change,
`package/nested-wayland-session/cli/src/a11y_tree/reading_the_tree.rs` built the proxy with `Proxy::new` and hid the error with `unwrap_or_default()`:

```rust
let name: String = accessible.get_property("Name").await.unwrap_or_default();
```

Slint and GTK 4 answer `Properties.GetAll`,
so their names came through;
Qt's names became the empty default.

Qt did connect to the session's private accessibility bus because the session passes `AT_SPI_BUS_ADDRESS` to the hosted child
(`package/nested-wayland-session/cli/src/child.rs:160-162`).
Qt 6.12.1 takes an explicit `AT_SPI_BUS_ADDRESS` as enabling its accessibility bridge:

```cpp
// qtbase v6.12.1: src/gui/accessible/linux/dbusconnection.cpp:38-44
    // If the bus is explicitly set via env var it overrides everything else.
    QByteArray addressEnv = qgetenv("AT_SPI_BUS_ADDRESS");
    if (!addressEnv.isEmpty()) {
        m_enabled = true;
        connectA11yBus(QString::fromLocal8Bit(addressEnv));
        return;
    }
```

See [`dbusconnection.cpp`](https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/gui/accessible/linux/dbusconnection.cpp#L38-L44).
No `QT_LINUX_ACCESSIBILITY_ALWAYS_ON` variable is needed when the session provides that address.

## Verification

Measured on 2026-12-22 with:

- Qt 6.12.1 (`qt6-base` 6.12.1-2,
  `qt6-declarative` 6.12.1-1,
  `qt6-wayland` 6.12.1-1;
  qml6 6.12.1).
- Orca 51.2,
  `at-spi2-core` 2.62.2,
  zbus 6.8.0.
- Session branch `test/nested-wayland-session-cli-orca-slint-qt` at `f59377f52a4` before the fix and at the fix commit.

The runnable harness starts a headless accessibility session with the Qt fixture and reads the accessibility bus address from the session's `accessibility_bus=` log line:

```sh
monochromatic-nested-wayland-session --headless --gpu software --accessibility \
  --socket /run/user/$UID/orca-probe.sock \
  -- qml6 package/nested-wayland-session/cli/tests/fixtures/qt_browser_picker.qml
```

In another terminal,
take `$A11Y_BUS` from the `accessibility_bus="unix:path=..."` line,
find the app's unique name with `busctl --address="$A11Y_BUS" list`,
and read its root object.

Working patterns:

- `org.freedesktop.DBus.Properties Get ss org.a11y.atspi.Accessible Name` on the root and frame objects returns `v s "Qml Runtime"` and `v s "Qt Browser Picker"`.
- `org.a11y.atspi.Accessible GetRole` returns `u 23` (frame) and `u 43` (push button) on the child buttons.
- Orca speech in the session contains the encoded title and `Firefox%20button`,
  and after `Tab` `Chromium%20button`,
  with the accessibility tree showing the buttons' `focused` state.

Failing pattern:

- `org.freedesktop.DBus.Properties GetAll s org.a11y.atspi.Accessible` on any Qt object returns `Call failed: Interface org.a11y.atspi.Accessible was not found in object /org/a11y/atspi/accessible/...`.
- With the cache left at zbus's default,
  the session `a11y` answer had empty `name=` for every Qt object;
  `tests/orca_screen_reader_qt.rs`'s `wait_for_focused_button` failed to find `name=Firefox` until the fix.

## Verified workarounds

Disable zbus's property cache on the accessibility tree reader's proxies by building them with `CacheProperties::No`,
so `get_property("Name")` calls `org.freedesktop.DBus.Properties.Get` directly:

```rust
let built = zbus::proxy::Builder::<Proxy<'_>>::new(connection)
    .destination(bus_name)
    .path(path)
    .interface(interface)
    .cache_properties(CacheProperties::No)
    .build();
```

This is in `package/nested-wayland-session/cli/src/a11y_tree/reading_the_tree.rs:93-120`.
Tradeoffs:
the `a11y` tree walk makes one `Properties.Get` round trip per node's name instead of one batched `GetAll` per node's interface,
and property-change events are not cached for those proxies.
The tree reader already requests each object's role,
states,
children and extents separately and does not subscribe to property changes,
so the extra round trip is the only change in behavior,
and Qt,
Slint and GTK 4 all answer `Get`.
After the fix `tests/orca_screen_reader_slint.rs` and `tests/orca_screen_reader_qt.rs` both pass with `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:test` (382 tests passed).

## What does not work

- Leaving zbus's default `CacheProperties::Lazily` on:
  `cache.ready().await?` returns the `GetAll` error and `unwrap_or_default()` turns it into an empty name.
- Relying on `GetAll` alone:
  Qt 6.12.1's `AtSpiAdaptor` has no `GetAll` request path,
  so it can never return the property map.

## Upstream filing decision

Nothing was filed;
the default policy is not to file.
`.out-of-scope/` was checked and has no Qt or AT-SPI exemption entry.
`gh search issues --repo qt/qtbase 'GetAll org.a11y.atspi.Accessible'` and
`gh search prs --repo qt/qtbase 'GetAll accessibility atspi'` on 2026-12-22 both returned no results.
The six-constraint check:

1. **Is it upstream's fault?**
   The missing `Properties.GetAll` handling is in Qt's `AtSpiAdaptor`;
   the failing call chain is Qt's response to a valid D-Bus request.
   However,
   the empty names in our tool were our own swallowed error,
   and the consumer-side fix restores every tested toolkit.
2. **Can upstream fix it?**
   Yes,
   `AtSpiAdaptor` could add a `GetAll` branch returning an `a{sv}` map for the interface's properties.
3. **Are they supporting this use case?**
   Qt exposes the AT-SPI bridge and `org.a11y` properties,
   and `org.freedesktop.DBus.Properties` is the standard D-Bus interface;
   the call is valid,
   though no Qt documentation promises `GetAll` specifically.
4. **Would the repo welcome our contribution?**
   Not checked because no filing is proposed;
   Qt's `CONTRIBUTING.md` and issue templates would need checking before any filing.
5. **Will they likely fix it?**
   Unknown;
   no duplicate or in-progress search matched Qt's tracker,
   and no maintainer statement was found.
6. **Have we prototyped a minimal fix?**
   No upstream patch was drafted;
   the verified consumer-side workaround is the `CacheProperties::No` change in "Verified workarounds".

No GitHub issue or comment is drafted,
and no filing is recommended.
If a Qt maintainer or contributor later wants a report,
any filing is the poster's decision and carries the usual trust/blocklist risk of a public issue.
