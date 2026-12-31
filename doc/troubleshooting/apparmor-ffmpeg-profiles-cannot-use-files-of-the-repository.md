# `ffmpeg`, `ffprobe` and `ffplay` 9.1 under AppArmor cannot open files of the repository

## Symptom

Observed 2026-12-23 on CachyOS with ffmpeg `2:9.1-4.1`,
apparmor `5.0.2-2` and apparmor.d `0.4918.0-2`.
The [Windows video tool](../../package/terminal-recording/windows-desktop-video/README.md)
joins its pictures with `ffmpeg` in a folder beside the finished video.
In the repository that failed:

```text
# terminal, path shortened
[in#0] Error opening input: Permission denied
Error opening input file <repository>/package/<package>/asset/readme/videos/<work folder>/frames.ffconcat.
```

The file belonged to the user and the shell could read it.
`ffprobe` and `ffplay` printed `Permission denied` for a video of the repository as well.
`ffplay` exits 0 when that happens.
`ffmpegthumbnailer` worked.

The audit log holds no line for these refusals,
because it had stopped:
[auditd stays silent after a full drive](auditd-stays-silent-after-a-full-drive-until-told-to-resume.md).

## Root cause

The profiles name the music,
video and download folders,
and no folder for projects.
[Upstream's `ffmpeg` profile](https://github.com/roddhjav/apparmor.d/blob/5c86da22a0b40270c1cb5b3ae8174acc21ef8b18/apparmor.d/profiles-a-f/ffmpeg#L34-L40):

```text
# apparmor.d/profiles-a-f/ffmpeg
  owner @{user_music_dirs}/** rw,
  owner @{user_videos_dirs}/** rw,

  owner @{tmp}/*.@{image_ext} rw,  # To generate thumbnails in some apps
  owner @{tmp}/vidcutter/** rw, # TMP files for apps using ffmpeg

  include if exists <local/ffmpeg>
```

The installed `/etc/apparmor.d/ffmpeg`,
`ffprobe` and `ffplay` hold the same two folder lines.
`ffmpegthumbnailer` includes `user-read-strict` and `user-write-strict` instead,
and those list `@{user_projects_dirs}`,
to which this machine adds `Monochromatic` in `/etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d/local`.

## Verification

Run before and after the change,
with a video and a sound file of the repository:

```sh
# repository root
v=package/windows-firewall/command-app/asset/readme/videos/first-start.mp4
a=package/music-player/desktop-app/fixture/tone.he-aac.m4a
ffmpeg -v error -y -ss 1 -i "$v" -frames:v 1 package/windows-firewall/command-app/target/check.png
ffprobe -v error -show_entries format=duration "$v"
SDL_AUDIODRIVER=dummy ffplay -v error -nodisp -autoexit -t 1 "$a"
```

- Works after the change:
  all three,
  and `ffprobe` on the same sound file inside a worktree under `.claude/worktrees/`.
- Fails before the change:
  `ffmpeg` and `ffprobe` with these commands,
  and `ffplay` on the video.
- Still refused after the change:
  `ffprobe` on a video under `~/temp/agent`.

`aa-status --json` showed the three profiles in enforce mode.

## Workaround

The owner asked for it on 2026-12-23:
"Widen apparmor:
Allow ffmpeg and ffprobe and so on on the repo.
"

```text
# /etc/apparmor.d/local/ffmpeg, /etc/apparmor.d/local/ffprobe and /etc/apparmor.d/local/ffplay
owner @{HOME}/Monochromatic/{,**} rw,
```

Each file was installed with `sudo install --owner=root --group=root --mode=0644`,
parsed with `apparmor_parser --skip-kernel-load --skip-cache --skip-read-cache --stdout`,
and loaded with `sudo apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/<name>`.
In `local/ffmpeg` the rule replaces the one for the single file `tone.he-aac.m4a`,
which it covers.

Tradeoff:
these programs parse files that may come from elsewhere,
and they can now read and overwrite every file of the repository,
its worktrees and its `.git` folder included.
To undo,
delete the line and load the profile again.

## What does not work

Writing the video to `~/temp/agent` and copying it works for `ffmpeg` alone,
and leaves the next program of the repository that calls `ffmpeg` with the same refusal.

## Upstream filing decision

Nothing to add;
no draft.
`.out-of-scope/` has no AppArmor entry.
`gh search issues --repo roddhjav/apparmor.d ffmpeg` on 2026-12-23 returned closed issues only,
and `gh search prs` returned none.

1.  Upstream's fault:
    no.
    A strict profile that leaves out a private folder is intended.
2.  Upstream can fix it:
    not for a folder name of this machine.
3.  Supported use case:
    the profile supports the music,
    video and download folders.
4.  Contribution welcome:
    not checked,
    since constraint 1 fails.
5.  Likely to fix:
    not checked,
    for the same reason.
6.  Prototyped fix:
    the local file is the supported place for such a rule;
    no upstream patch.

The readiness check was not run,
since nothing is to be filed.

## Music Player test file under Cargo's build folder, 2026-12-31T06:27:06-05:00

The owner asked “apparmor?”
after the Music Player drive tests could not start HE-AAC playback.
Codex reproduced the read failure directly.
The old desktop code discarded FFmpeg's error output,
so the WAV parser at the other end reported `core (probe): no suitable format reader found`.
That message did not identify the input failure.

- Reading `package/music-player/desktop-app/fixture/tone.he-aac.m4a` with the player's FFmpeg arguments
  produced 704,592 bytes on the WAV pipe.
- Reading the identical file under `~/.cargo/build/` in the test process's `test-scratch` directory gave
  `Error opening input files: Permission denied`.
  `cmp` checked the inputs and the user could read the copy with mode `0644`.
  Both runs used `/usr/bin/ffmpeg -nostdin -v error -xerror -protocol_whitelist file -f mov -ss 0.000000000`
  followed by `-i INPUT -map 0:i:1 -vn -sn -dn -c:a pcm_f32le -f wav pipe:1`.

The running FFmpeg process's `/proc/PID/attr/current` read `ffmpeg (enforce)`.
The local profile allowed the repository and agent scratch directory,
with no corresponding grant for the Cargo build path.
This points to AppArmor.
The audit event was inaccessible because `sudo --non-interactive` required authentication.
An `aa_query_file_path` read query returned a denial even for the successful control,
so it did not distinguish the cases.
The precise denying rule remains unconfirmed.

No security setting changed.
[D202](../../package/music-player/design/decisions.md) already called for replacing the installed decoder.
The [Rust HE-AAC path](../../package/audio-decode/core-rust/src/aac.rs) reads the player's selected packets.
The [drive tests](../../package/music-player/desktop-app/src/controller_drive_leaving_tests.rs)
passed in the same build directory,
including ejection,
resume and seeking with no FFmpeg child.
