# Nitrokey App 1.4.2 says no key is connected when the key is a Nitrokey FIDO2

## Symptom

The Nitrokey App (`nitrokey-app`) reports that no Nitrokey is connected,
while the key is plugged in and works.
Updating the key's firmware does not change this.

## Root cause

The app does not support this model.
[Its readme][app-readme] lists the Nitrokey Pro and the Nitrokey Storage as supported.

The app finds keys through `libnitrokey`,
which [turns a USB product number into a model][lib-model] and knows no number for the Nitrokey FIDO2:

```cpp
// libnitrokey device.cc
case NITROKEY_VID:
  switch (product_id) {
  case NITROKEY_PRO_PID:
    return DeviceModel::PRO;
  case NITROKEY_STORAGE_PID:
    return DeviceModel::STORAGE;
  default:
    return {};
  }
```

The only other model it knows is Purism's Librem Key.
A Nitrokey FIDO2 has the product number `42b1`,
so it takes the `default` branch and the app behaves as if nothing were plugged in.

Nitrokey App 2 does not help either:
[its readme][app2-readme] names the Nitrokey 3 and the Nitrokey Passkey.

## Verification

Observed on 2026-12-25 with `nitrokey-app` 1.4.2-3.1,
`libnitrokey` 3.8-4.1 and `nitrokey-udev-rules` 1.1.1-1.

```bash
# the key is present, and its model is in the name
lsusb -d 20a0:
# the current user may open it
getfacl /dev/hidraw10
# the FIDO library sees it
fido2-token -L
```

What works with a Nitrokey FIDO2:

- `lsusb` and `fido2-token -L` list it.
- Websites can use it through a browser.
- `nitropy fido2 list` and `nitropy fido2 version` read it,
  once its firmware is 2.4.0.

What fails:

- The Nitrokey App shows no key with firmware 2.2.0.
- The Nitrokey App shows no key with firmware 2.4.0.

## Verified workarounds

Use `nitropy`,
Nitrokey's command-line tool,
from the `python-pynitrokey` package.
It covers the Nitrokey FIDO2.
The tradeoff is that it has no window.
With firmware 2.2.0 it crashes first:
see [the page on that firmware's reply order][reply-order].

## What does not work

- Changing udev rules:
  the packaged rules already gave the user read and write access.
- Updating the firmware:
  the product number stays `42b1`.
- Starting `pcscd`:
  the app looks for the key over USB HID,
  not as a smart card.

## Upstream filing decision

Nothing to file.
The app does what its readme says,
so the first constraint (upstream's fault) fails.
The remaining constraints were not weighed.

[app-readme]: https://github.com/Nitrokey/nitrokey-app/blob/a37762162a1da638406ec01de6f9176b435870e1/README.md?plain=1#L6-L9
[lib-model]: https://github.com/Nitrokey/libnitrokey/blob/0378956d846aca6aa7fa4590e58c3b05dc2b6df4/device.cc#L55-L76
[app2-readme]: https://github.com/Nitrokey/nitrokey-app2/blob/0532742fb521c516f8a3e14cc2fcc8889fd3df71/README.md?plain=1#L3
[reply-order]: nitrokey-fido2-firmware-2-2-0-reply-order-crashes-nitropy-and-turns-off-fido2-in-libfido2.md
