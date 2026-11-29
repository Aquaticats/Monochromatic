# Bowers & Wilkins Px7 S2e Pass-Through mode sounds like the PC looping the microphone into the headphones

Diagnosed 2026-11-29T05:48:18-05:00 to 2026-11-29T05:51:50-05:00 on CachyOS,
kernel `7.3.6-3-cachyos`,
PipeWire 1.6.12,
WirePlumber 0.5.19,
BlueZ 5.88,
with the Px7 S2e connected over Bluetooth in the `a2dp-sink` profile (codec aptX HD).
The headphones' firmware version could not be read from the PC:
BlueZ reports their modalias as `bluetooth:v19B5p0030dFFFF`,
whose device-version field `FFFF` carries no version,
BlueZ exposes no GATT services for them (so no Device Information service),
and `sdptool` is not installed to dump the raw SDP records.
The vendor's own app is the route left;
it was not tried.

This record is unapproved and not final.
An agent session ran every probe in "Verification";
the user ran the button test and reported what they heard during the positive control.
Open:
the firmware version,
why an A2DP stream quietens Pass-Through,
and a live manufacturer page describing the button.

## Symptom

The user heard microphone sound in the Px7 S2e
and reported it as "something seems to be putting what my mic gets directly into my headphones".
Nothing on the PC was playing at the time.

## Root cause

The headphones' own Pass-Through mode was on.
Pass-Through feeds the earcups' outside microphones into the drivers so the wearer hears their surroundings;
the PC takes no part in it.
The user pressed a button on the headphones and the sound stopped:
"Oh I just pressed the button and it worked."
That report arrived between 2026-11-29T05:49:54-05:00 and 2026-11-29T05:50:10-05:00.
Which button was pressed was not recorded;
on the Px7 S2e the button that cycles the noise-control modes is the Quick Action button on the left earcup.

The firmware is closed,
so no source trace exists for this behaviour.
The manufacturer's support article that described the button's default cycle
(noise cancellation on,
Pass-Through on,
both off) was found only in a search index:
its Italian copy did not resolve from this machine at 2026-11-29T05:50:55-05:00,
at `support-it.bowerswilkins.com/app/answers/detail/a_id/14698`
(`net::ERR_NAME_NOT_RESOLVED` in `agent-browser`,
and no answer from `getent hosts`),
and at 2026-11-29T05:51:18-05:00 the English `support.bowerswilkins.com` copy of the same answer id returned
"This answer is no longer available."
No live manufacturer page was found to link with a text fragment;
the button test is the deciding evidence.

### One observation that made the PC look guilty

While the PC sent nothing,
the Bluetooth audio transport was idle and the Pass-Through sound was audible.
During a two-second stream of digital silence sent to the headphones (the positive control in "Verification"),
the user reported:
"Yeah the silence makes it silent."
So the effect appeared exactly when the PC was idle,
which reads like a PC-side loopback.
This was a single observation;
why the firmware quietens Pass-Through while an A2DP stream runs is not known.

## Verification

Each of these was run before the user switched the mode,
so Pass-Through was still on;
each "expected for a PC loopback" line says what would have shown a PC path.

### Commands

```sh
# doc/troubleshooting/bowers-and-wilkins-px7-s2e-pass-through-sounds-like-a-pc-mic-loopback.md
pactl list short modules | rg loopback
pw-link --links
pactl list short sinks; pactl list short sink-inputs; pactl list short source-outputs
pactl list cards | rg --after-context=2 'bluez_card|Active Profile'
busctl tree org.bluez --list | rg '/fd[0-9]+$'
busctl get-property org.bluez /org/bluez/hci0/dev_<headphones-address>/sep7/fd0 org.bluez.MediaTransport1 State
```

### What each showed

- No `module-loopback` was loaded,
  and no user PipeWire or WirePlumber configuration exists
  (`~/.config/pipewire` and `~/.config/wireplumber` are absent;
  `/etc/pipewire/*.conf.d` folders are empty).
  Expected for a PC loopback:
  a loopback module or a filter config.
- `pw-link --links` listed only the KWin screencast link to `plasmashell`,
  no audio links.
  Expected for a PC loopback:
  a link from a microphone source,
  or from a stream reading it,
  to `bluez_output`.
- The headphones' sink and every source were `SUSPENDED`,
  with no sink inputs and no source outputs,
  sampled once a second for five seconds.
  Expected for a PC loopback:
  the sink `RUNNING` and a source output on the microphone.
- The Bluetooth card's active profile was `a2dp-sink`,
  which has no microphone channel,
  so the headset microphone was not streaming to the PC and no hands-free sidetone could apply.
- BlueZ reported the A2DP transport `State` as `"idle"`:
  no audio was crossing the Bluetooth link at all.
- The only PCI audio controllers are HDMI and DisplayPort outputs (`ATI R6xx HDMI` codecs);
  there is no analog codec whose mixer could route a microphone to an output.

### Positive control

To show the probes could see a PC path,
two seconds of silence were played to the headphones:

```sh
# doc/troubleshooting/bowers-and-wilkins-px7-s2e-pass-through-sounds-like-a-pc-mic-loopback.md
head --bytes=384000 /dev/zero | pw-cat --playback --raw --format=s16 --rate=48000 --channels=2 -
```

During it the sink turned `RUNNING`,
a sink input appeared,
and `pw-link --links` showed `pw-cat:output_FL` and `pw-cat:output_FR` linked to the headphones' playback ports.
Afterwards the sink went back to `SUSPENDED`.

## Verified workarounds

### Turn Pass-Through off on the headphones

Press the Quick Action button on the left earcup until the mode is noise cancellation or off.
The user confirmed a button press stopped the sound.
Tradeoff:
the wearer no longer hears their surroundings through the earcups.
The Bowers & Wilkins Music app can also set the mode and change what the button cycles through;
that route was not tried here.

## What does not work

These were checked and excluded as causes;
none needed changing.

- A PipeWire loopback or filter:
  none loaded,
  no audio links,
  sink suspended.
- A browser or call app monitoring the microphone:
  no source outputs existed.
- Hands-free sidetone from the headset microphone:
  the card was in the A2DP profile.
- An onboard analog codec's microphone-to-output mixer path:
  the machine has no analog codec.

## Upstream filing decision

Default policy is not to file,
and this does not reach the first constraint.

1.  Is it really upstream's fault?
    No. Pass-Through is an intended headphone feature the wearer switches with a button.
2.  Can upstream fix it?
    Not applicable:
    nothing is broken.
3.  Are they supporting this use case?
    Yes;
    the manufacturer's localized Px7 S2e product pages list "Ambient Pass-Through",
    seen in search results only;
    the `en-us` product page returned a 404 page.
4.  Would the repo welcome our contribution?
    Not checked:
    there is no public repository for the firmware.
5.  Will they likely fix it?
    Not applicable.
6.  Have we prototyped a minimal fix?
    Not applicable.

`.out-of-scope/` holds no entry for Bowers & Wilkins or PipeWire;
no duplicate search was run because there is nothing to report.
The quieting of Pass-Through during an A2DP stream is a single observation and not worth a report on its own.

Nothing to file.
