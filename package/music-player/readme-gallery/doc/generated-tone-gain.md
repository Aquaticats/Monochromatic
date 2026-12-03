### The generated tones' gain is measured, not assumed

Recorded 2026-12-03T04:34-05:00 for `package/music-player/readme-gallery`,
from two real captures of the release build.

The brief for the round said a full-scale sine reads 0 dBTP,
so "the gain for a target true peak is the target itself".
The first capture disproved it:
`7/01 Q`,
written for -1.6 dBTP with a gain of -1.6 dB,
read **-19.7 dBTP** in the app's own peak column,
which is -1.6 minus 18.06.

So `ffmpeg`'s `sine` source,
with no amplitude given,
writes at an eighth of full scale,
which is -18.06 dBFS.
`library-spec.data.ts` holds that as `FULL_SCALE_SINE_TRUE_PEAK_DB`,
`volumeFilter` subtracts it,
and the next capture reads the number each row is written for:
`03 Paper Lanterns` at -3.5 dBTP,
and its folder's seven other rows at -3.2,
-5.6,
-7.4,
-2.8,
-6.1,
-8.2 and -1.7 dBTP,
each the value its spec row asks for.

The wrong reading was invisible in the files themselves:
a tone 18 dB below its record is still a tone,
and only the app's peak column showed it.
