# monochromatic-audio-file-facts

Reads everything a sound file says about itself from its header,
its tags,
its pictures and its chapters,
and gives it to both music player apps as one ordered list of rows.
It never decodes sound.

**Written by Claude**,
unapproved and non-final.

The rows follow D188 in [`package/music-player/design/decisions.md`](../../music-player/design/decisions.md).

## Use

```rust monochromatic-lint-skip-rustdoc
// in an app
use monochromatic_audio_file_facts::{KnownByTheApp, ordered_groups, read_facts};

let facts = read_facts(Box::new(file), Some("flac"));
let groups = ordered_groups(facts.as_ref(), &known_by_the_app);
```

`KnownByTheApp` carries what only the app knows:
size,
dates,
duration,
true peak and playback level.
`read_facts` reads the header once and returns `None` when the file cannot be read.
Both apps use this answer directly.
Files the reader cannot identify retain the details the app already knows.
Tests still read captured `ffprobe` answers to check earlier results.
The library does not launch a program.
