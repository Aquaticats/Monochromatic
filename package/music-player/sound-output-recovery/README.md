# sound-output-recovery

What the desktop and Android music players share when the sound output goes away:
when it is opened again,
when a person is told,
and how the samples not yet played outlive the output that was closed,
and whether an output was pulled out or only moved.
Nothing here opens an output or reads the clock:
each player does that and hands in points in time,
so the tests need no waiting.

## Public surface

- `OutputWatch`:
  is told what a PipeWire-like system reports (sinks,
  devices,
  links,
  routes,
  the session manager),
  and keeps in doubt for `SETTLE_BEFORE_VERDICT` whether the sink that played is gone:
  - pulled out:
    the sink went with its device (or had none),
    or its route lists nothing plugged in
    and nothing else was just plugged into the same device;
  - still there:
    the person moved the stream,
    the session manager went too (a restart),
    a device changed its profile,
    or another route was plugged in.
  The player stays silent while `in_doubt`.
- `Recovery`:
  one stretch without an output.
  An attempt is due at once or after a delay,
  then after waits that double from `FIRST_RETRY_WAIT` to `LONGEST_RETRY_WAIT`.
  A play,
  a seek or a load starts the waits over.
  A person is told once,
  after `TELL_AFTER`.
- `RingHome` and `LentRing`:
  the read end of the sample ring.
  The output borrows it,
  and closing the output sends it home with every sample not yet played.
