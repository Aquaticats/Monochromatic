# Helium 0.23.4.1 says "touch your key" and never contacts it, because apparmor.d 0.4918.0 hides the key's udev record

## Symptom

Adding a passkey in Helium opens its window,
which says to touch the security key.
The key does not blink,
and touching it does nothing.
`fido2-token` and `nitropy` use the same key without trouble.

## Root cause

Helium runs under the enforcing AppArmor profile `helium`.
When a key is plugged in,
Helium asks `libudev` for the properties of the key's HID parent device.
`libudev` keeps those in `/run/udev/data/+hid:<bus>:<vendor>:<product>.<number>`,
and the profile did not allow reading that file:

```text
apparmor="DENIED" operation="open" class="file" profile="helium" name="/run/udev/data/+hid:0003:20A0:42B1.0011" requested_mask="r" denied_mask="r"
```

Helium then leaves the device out of its list,
so its window waits for a key it does not know about.

The profile takes its security-key rules from the `devices-u2f` abstraction of `apparmor.d`.
That file allows the key's `/dev/hidraw` node,
its `report_descriptor` and the `c<major>:<minor>` udev record,
and has no rule for the `+hid` record.
[Upstream's copy][upstream] had none either when read on 2026-12-25.

The denial is logged once per plug-in and once per browser start,
not when a page asks for the key.
Reading the audit log only for the minutes of a failed attempt therefore shows nothing.

## Verification

Observed on 2026-12-25 with `helium-browser-bin` 0.23.4.1-1,
`apparmor.d` 0.4918.0-2,
`apparmor` 5.0.2-2 and a Nitrokey FIDO2 with firmware 2.4.0.

A listener opened the key's `hidraw` node read-only and printed the type of each reply.
Every program that has the node open receives a copy of the replies,
so the listener shows whether anything contacts the key.
`fido2-token -I` was the positive control and its replies appeared.

An empty Helium profile then asked for a passkey for `localhost`:

- Helium under the profile as shipped:
  no reply from the key.
- A copy of the same Helium at a path no profile covers:
  the key answered within the first seconds.
- Helium under the profile with the added rule:
  the key answered within the first seconds.

Each ran once.
The owner then replugged the key,
added the passkey and wrote "Yes,
fixed."

## Verified workarounds

Append the rule and reload:

```text
# /etc/apparmor.d/local/helium
@{run}/udev/data/+hid:* r,
```

```bash
sudo apparmor_parser --replace --write-cache /etc/apparmor.d/helium
```

Then unplug the key and plug it in again,
because Helium already skipped it.
Helium does not need a restart.

The tradeoff is that Helium may read the udev record of every HID device,
keyboards and mice included.
A record holds properties such as the seat and tags,
not what is typed.

## What does not work

- Turning off passkeys in the KeePassXC browser extension:
  it was off already or turned off during the search,
  and the key still got no request afterwards.
- Reloading the page or trying again:
  the key stays missing until it is plugged in again with the rule in place.
- Updating or resetting the key.

## Upstream filing decision

Nothing was filed,
and this record makes no recommendation to file.
A search of `roddhjav/apparmor.d` for "hid udev security key" found no report.

1.  **Upstream's fault:**
    yes,
    the abstraction is meant to allow security keys.
2.  **Can upstream fix it:**
    yes,
    with one line in `devices-u2f`.
3.  **Supported use:**
    yes,
    the abstraction says it allows access to U2F devices.
4.  **Contributions welcome:**
    not checked.
5.  **Likely to be fixed:**
    not checked.
6.  **Prototype:**
    the same line works in the local file.
    It was not tried in the abstraction,
    nor with a profile that ships upstream:
    the `helium` profile is this computer's own.

Filing puts a person's account in front of maintainers,
so it stays the owner's decision.
Draft,
do not file as-is:

```markdown
`devices-u2f` does not allow the udev record of the key's HID parent, `/run/udev/data/+hid:<bus>:<vendor>:<product>.<number>`. A Chromium-based browser confined with this abstraction logs a denied read of that file when a key is plugged in, then never contacts the key.

Adding `@{run}/udev/data/+hid:* r,` to the browser's local file fixed it.

This report was written with AI assistance.
```

[upstream]: https://github.com/roddhjav/apparmor.d/blob/5c86da22a0b40270c1cb5b3ae8174acc21ef8b18/apparmor.d/abstractions/devices-u2f
