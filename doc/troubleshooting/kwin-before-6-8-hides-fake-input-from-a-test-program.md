# KWin before 6.8 hides its fake input service from a test program, and the test ends with `NotPresent`

**Written by Claude** on 2027-01-01.

## Symptom

A test that sends keys or clicks into a hidden KWin ends half a second after its start:

```text
package/hidden-kwin-session/starting-a-program-in-a-test-rust/src/kwin_fake_input.rs:234:10:
find org_kde_kwin_fake_input: NotPresent
```

It happened on GitHub's runner with Ubuntu 26.04 and `kwin-wayland` 6.6.7
([run 53194014322](https://github.com/Aquaticats/Monochromatic/actions/runs/53194014322)),
in `music-player::a_song_menu_takes_the_keyboard_in_a_hidden_kwin`.
The same test passes on a computer with KWin 6.8.4.
Tests in the same session that send no input pass in both.

## Root cause

KWin does not list `org_kde_kwin_fake_input` for a program it does not permit.
For that program the service does not exist,
so there is no message about a permission.

In 6.6.7 the service stands in
[a list of services that need a permission](https://github.com/KDE/kwin/blob/6446224f5304796d9855400ff0ade3b213b16437/src/wayland_server.cpp#L137-L139):

```cpp
// src/wayland_server.cpp of KWin 6.6.7
const QSet<QByteArray> interfacesBlackList = {
    // ...
    QByteArrayLiteral("org_kde_kwin_fake_input"),
```

For each service in that list KWin
[looks for a desktop file of the program](https://github.com/KDE/kwin/blob/6446224f5304796d9855400ff0ade3b213b16437/src/wayland_server.cpp#L171-L196)
that names it under `X-KDE-Wayland-Interfaces`,
unless one variable is set:

```cpp
// src/wayland_server.cpp of KWin 6.6.7
static bool permissionCheckDisabled = qEnvironmentVariableIntValue("KWIN_WAYLAND_NO_PERMISSION_CHECKS") == 1;
```

A test program has no desktop file.

KWin 6.8.0 removed that check.
Since then [only a sandboxed program is refused](https://github.com/KDE/kwin/blob/0fc378024a1bc85c6105a347cba626e2e9051bb6/src/wayland_server.cpp#L160-L162):

```cpp
// src/wayland_server.cpp of KWin 6.8.4
if (client->isSandboxed()) {
    return !restrictedInterfaces.contains(interfaceName);
}
```

Read in the sources of 6.6.7,
6.7.0,
6.7.5,
6.8.0 and 6.8.4:
the first three have the variable and the check,
the last two have neither.

## Workaround

`package/hidden-kwin-session/starting-a-program-in-a-test-rust` starts its KWin with
`KWIN_WAYLAND_NO_PERMISSION_CHECKS=1`.
That switches the check off for every program in that session.
The session is hidden,
has a home folder of its own that is thrown away,
and holds only what the test starts.
Never set the variable for the KWin of a desktop somebody uses:
any program there could then send keys and clicks.

## What does not work

- A newer KWin on the runner:
  Ubuntu 26.04 has none in its archive,
  and a test should hold on the KWin people have.
- Waiting and asking again:
  the service never appears for that program.

## Upstream filing decision

Nothing is to be filed:
the check was KWin's intended protection,
it has a switch for tests,
and 6.8 replaced it.
