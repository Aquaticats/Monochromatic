# Terminal recordings in every CLI README

Status:
accepted by the owner on 2026-12-21,
who chose "Yes,
start the pilot (Recommended)",
and on 2026-12-22 accepted the three pilots and the same way of work for the other packages.
Last updated 2026-12-22T10:57:08-05:00.

## Goal

The owner asked on 2026-12-21:
"Enhance the readmes in this repo:
Every cli must have asciinema recordings in README."

A reader of a CLI's README sees the command run,
without installing it.

## Decided by the owner

- Recorder:
  asciinema,
  driven by a committed scenario rather than typed by hand.
- Key presses:
  `node-pty` types into the recorded shell.
- Where the CLI runs:
  a throwaway environment.
  A Podman container with invented files and names is the default,
  and a disposable virtual machine through `mvm` serves a CLI that needs its own kernel or Windows.
- Where recordings live:
  in this repository only,
  never uploaded to asciinema.org.
- Reduced motion:
  must be supported.
- Which packages:
  those with commands that people run.
  Hooks,
  servers,
  fuzzers,
  benchmarks,
  test programs and windowed apps are out,
  except for a command in such a package that a person types,
  such as `spawn-claude`.
- What is shown:
  one short recording per main task,
  beside the text about that task.
- Other README edits:
  fix each command or output that recording proves wrong,
  and add a short opening on what the tool does and how to run it where that is missing.
- **Known defects are shown as they are**.
  The owner on 2026-12-22:
  "Many clis today have known bugs/issues;
  we present them honestly and you open gh issues or refine/update/commentOn existing ones as you go."
  A recording is never staged or cut to hide a defect,
  the README names the defect beside it with a link to its issue,
  and the defect gets a GitHub issue in this repository,
  or an update of the issue that already covers it.
  Asked for both kinds,
  "known and unknown":
  the open issues of a package are read before it is recorded,
  and what recording turns up is added to them.
- **Program names in the `wg-quicker` recordings** stay.
  Asked on 2026-12-22 whether its README may show the tool's real warning,
  which names programs such as Steam and ChatGPT,
  the owner answered "yes".
- Where recordings and checks may run:
  the owner said on 2026-12-22,
  "you are authorized to use mvm and paid cloud resources,
  and containers are preferred."
  So a container comes first,
  and a virtual machine through `mvm`,
  a paid one in the cloud included,
  is for a tool that a container cannot show.
- Virtual machines on GitHub:
  a hosted `ubuntu-latest` runner can start one with hardware virtualization.
  In a [test on 2026-12-22](https://github.com/Aquaticats/Monochromatic/actions/runs/51139721012) it had `/dev/kvm`,
  and QEMU booted the runner's own kernel with KVM,
  as far as the missing root disk.
  So nothing in the runner itself stops the weekly check from replaying a recording that needs a virtual machine.
  Whether that works is open:
  no complete guest system has been run there yet,
  and the recorder cannot start one yet.
- Outdated recordings:
  a scheduled GitHub Actions workflow replays the scenarios and reports those whose output changed.
  A person or agent then remakes and reviews them.
  The owner on 2026-12-21:
  "please make it on gh CI."
- A CLI that calls an outside service,
  needs an account or publishes something:
  the real CLI talks to a small local stand-in that returns invented answers,
  and the README says the answers are sample data.
- Every image is clickable
  and opens its recording in an asciinema player the project hosts,
  so a reader can pause,
  seek,
  change the speed and copy text.
- The player's host:
  one static page on this repository's GitHub Pages,
  using the `asciinema-player` library.
  Each link names a recording,
  and the page loads that `.cast` from this repository's `main` branch,
  accepting only files of this repository.
- **Colors and background**.
  The owner on 2026-12-31,
  looking at the player page in dark mode:
  "We must use a color scheme (with parser?)
  that's more expressive than whatever this is" and "bg in dark mode should always be oled black."
  See "Colors".
- **Every recording in every shell,
  with our prompt**.
  The owner on 2026-12-31,
  looking at the comparison page:
  "We must re-record for all shells.
  And all with our async-prompt,
  and present them all on gh.
  The ones presented directly are zsh."
  The shells are bash,
  zsh,
  fish and pwsh,
  the four that [every tool of ours works in](../decision/every-tool-of-ours-works-in-fish-bash-zsh-and-pwsh-and-installs-its-own-hook.md).
  A README shows the zsh recording directly.
- **Bash is colored after the fact**.
  Asked by the owner whether bash can do better,
  Claude proposed [ble.sh](https://github.com/akinomyoga/ble.sh),
  a line editor for bash that colors what is typed.
  The owner on 2026-12-31:
  "I changed my mind.
  Do not make bash 'do better'.
  Try to color after the fact."
  So bash is recorded as it is,
  and the typed commands get their colors in the finished recording.
  A trial on `commit-named-files` colored each of its typed commands,
  with `tree-sitter-bash`,
  the grammar `before-enter` already reads bash with.
  The recorder is to call a small Rust program of this repository for it,
  because the Rust crates `tree-sitter` and `tree-sitter-bash` are in use here already,
  while their npm packages would be new dependencies.
  Unlike zsh and fish it does not underline a file that exists,
  because the finished recording does not say which files did.
  **Written by Claude**:
  the other shells stand in a collapsed section under it,
  and `bat` takes the place of `cat`,
  as the comparison page showed.
- Order of work:
  a pilot of `watch-restart` (simple),
  `async-prompt` (key presses) and `wg-quicker` (network rights,
  see "What the pilot programs need").
  The owner answered "yes" on 2026-12-22 to recording the other packages the same way,
  about ten at a time,
  each group reviewed before the next.
  `wfwc` comes last,
  because its code is being changed now.
- **`asg` makes the SVG and the still image**.
  The owner chose "Switch to asg (Recommended)" on 2026-12-22,
  in place of `termsvg`,
  which [loses the background of highlighted text](../troubleshooting/termsvg-drops-the-background-of-reversed-text.md).
  It runs offline in a container on invented data,
  because the project is young and has one maintainer.
  The [vet of both tools](../audit/tech-termsvg-vet-2026-12-21.md) ranked `termsvg` first without testing highlighted text.

## Chosen from measurements, open to the owner's veto

- **Animated SVG**,
  made by `asg` as the next section says.
  The owner asked whether SVG is really the smallest,
  then whether GitHub and SVG can support reduced motion.
  The measurements in this document answer yes to both.
- **Plain Git,
  not LFS**,
  for the `.cast` and `.svg` files.
  They are text,
  they can be compared line by line,
  and they compress well.
- **Light and dark versions** of each image,
  picked by the same `<picture>` element as the still image.
- **The replay runs weekly** and opens an issue that names the outdated recordings.
- **The player never starts by itself** for a reader who has reduced motion on.
- Privacy:
  asciinema itself runs inside the throwaway environment,
  with an invented user,
  host name and home folder,
  and with no folder or variable of the host.
  Each `.cast` and `.svg` is scanned for private data,
  and someone views it before it is committed.
- What counts as changed output:
  the text of the whole session is compared,
  with declared masks over clocks,
  durations,
  versions and process numbers,
  and with chosen checkpoints for a full-screen program.
  Two replays of unchanged code must match,
  and a deliberate change must be reported.
- Sample hardware:
  a CLI that needs real hardware,
  such as `set-max-cpu-temp`,
  runs against labelled sample data,
  for the same reasons as a stand-in service.
- **The recorded program** is built from the current source,
  because the README on `main` describes that source.
- **The still image** is made from one chosen screen of the recording,
  with the `--at` option of `asg`.
- **Typing waits for expected output**,
  never for a fixed delay to decide readiness;
  a separate viewing pace types one character at a time and pauses for reading.
- **A rebuilt image's digest** does not count as changed output,
  because a fresh replay machine rebuilds the recording image.
- **A color theme**,
  one for light and one for dark,
  each checked for contrast;
  see "Colors" for the one in use.
- **Files** go in the package's `asset/readme/` folder,
  as the music player's pictures do.

## What was measured

Measured on 2026-12-21 with asciinema 3.2.1,
agg 1.9.0 and termsvg 0.13.0,
on three recordings of 100 columns by 30 rows.
Images made from pixels were made with a frame cap of 15 per second.

### Size

- Short help text:
  SVG 12 kB,
  lossless WebP 38 kB,
  AVIF 39 kB,
  GIF 91 kB.
- Colorful scrolling:
  SVG 267 kB (141 kB with a frame cap of 15 per second),
  AVIF 390 kB,
  lossless WebP 2.7 MB,
  GIF 6.7 MB.
- Full-screen redraw:
  SVG 90 kB,
  AVIF 190 kB,
  lossless WebP 686 kB,
  GIF 1.3 MB.
- The `.cast` files compress with gzip to 1.2 kB,
  6.7 kB and 13 kB in the same order.

### Reduced motion

- GitHub's Markdown API keeps a reduced-motion `<source>` inside `<picture>` unchanged.
- Chromium with reduced motion turned on showed the still image of that element.
  With it off,
  the animation played.
- The same media query inside the SVG did not stop the animation in that test,
  so the design does not rely on it.
- GitHub serves SVG files under a policy that allows inline styles.
- Not tested:
  a live README page on GitHub,
  and browsers other than Chromium.

### What the pilot programs need

Probed on 2026-12-22.

- `wg-quicker`:
  a rootless Podman container with `--cap-add NET_ADMIN` could add a WireGuard interface,
  bring it up,
  set a policy rule and add an `nft` table.
  Without that capability the interface was refused.
  The program itself then ran there with invented keys:
  `up wg0` made the interface and its two policy rules,
  `down wg0` removed them,
  and both exited 0.
  So it needs a container and no virtual machine.
  The container needs `--sysctl net.ipv4.conf.all.src_valid_mark=1`,
  the `flock` of util-linux (the one of BusyBox lacks an option it uses),
  and the package `string-dedent`,
  which the built file imports.
- **AppArmor on the workstation** reaches into containers,
  because its profiles match a program by path.
  Its `wg` profile reads only `/etc/wireguard`,
  and `ip` was refused a file there,
  so `up` failed with "Permission denied" while `wg` and `ip` stood at `/usr/bin`.
  With copies of the programs in the container's `/usr/local/bin` it worked,
  and the recording image now carries those copies.
  The [`ubuntu-latest` readme](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2604-Readme.md)
  documents Ubuntu 26.04.1 LTS with kernel 7.0.0-1024-azure and Podman 5.7.0.
  AppArmor is enabled by default on the Ubuntu images ([issue 10015](https://github.com/actions/runner-images/issues/10015)),
  and their [container-tools script](https://github.com/actions/runner-images/blob/main/images/ubuntu/scripts/build/install-container-tools.sh)
  patches the `pasta` profile for rootless Podman ([issue 15182](https://github.com/actions/runner-images/issues/15182));
  it does not document a WireGuard kernel module.
  Scenarios now name required capabilities,
  sysctls,
  packages and kernel modules,
  and the recorder checks each in the container before recording.
  A container lacking one writes a report and the replay reports a `missing-requirement` result
  naming the kind and value,
  not a changed recording.
  On the [weekly run from the wg-quicker branch](https://github.com/Aquaticats/Monochromatic/actions/runs/51032953492)
  the container got its rights and the WireGuard module,
  and `mistyped-name` matched;
  `up` and `down` were reported outdated at line 2
  because a parent process and its privileged child print the start notice,
  two logger fallback notices and the logger append error concurrently in varying order.
  Scenarios now declare `unorderedLines` for whole lines whose relative order has no meaning to a viewer;
  the comparison still checks their counts and every other line's order.
  On the [next weekly run](https://github.com/Aquaticats/Monochromatic/actions/runs/51058334453)
  `up` and `down` were reported outdated at line 5
  because the replay lacked the logger append error line
  ([issue 7184](https://github.com/Aquaticats/Monochromatic/issues/7184));
  the non-root parent only fails that append when its privileged child creates the day folder first.
  Scenarios now declare `knownDefectLines` with the defect's issue number and a maximum occurrence count,
  so the line may be present or absent without calling the recording outdated;
  `replay` still names an absent line and its issue in its match output,
  and the declaration is removed once the issue is closed.
  Issue [7185](https://github.com/Aquaticats/Monochromatic/issues/7185) reports that line endings of these
  concurrent logger lines depend on the terminal mode while the child runs;
  the comparison ignores trailing carriage returns on declared lines.
  Replays at CPU limits from 0.5 to 8 with three runs each for `up` and `down`
  all kept the same line order and presence locally.
- `watch-restart`:
  one restart followed a changed file,
  none followed a touched file or a write of the same bytes,
  and with `--ext .js` a new `.txt` file caused none.
  Its output also holds a line that starts with `logger file sink:`,
  which the recording shows
  ([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174),
  met in `wg-quicker` too).
- Errors of `wg-quicker` print their minified source before the message
  ([issue 7173](https://github.com/Aquaticats/Monochromatic/issues/7173)).

### The packages in scope

Found on 2026-12-22 from declared programs,
folders named `cli` and entry files.
Each is confirmed or taken out when its turn comes,
by reading what a person types.

- Commands of their own:
  `package/android-exempt-unused/cli`,
  `package/async-prompt/cli`,
  `package/backup-path/cli`,
  `package/before-enter/cli`,
  `package/cargo-shadow/cli`,
  `package/chromapm/cli`,
  `package/claude-code-plugin/session-transcript`,
  `package/claude-code-plugin/source`,
  `package/config/opensnitch-ebpf-module-rebuild`,
  `package/cpu-temperature/cli`,
  `package/css/cli`,
  `package/dependency-catalog/cli-cube`,
  `package/dependency-catalog/cli-tighten`,
  `package/deps-update/cli`,
  `package/env-local-json/core`,
  `package/file-enforcer/cli`,
  `package/firewall/ivpn-ipv6-rule-repair`,
  `package/forbidden-strings/cli`,
  `package/fs-id/cli`,
  `package/fy/cli`,
  `package/fy/cli-rust`,
  `package/git-clone-size/cli`,
  `package/git-policy/cli`,
  `package/linter/monochromatic-lint`,
  `package/llm/image-diff`,
  `package/llm/token-count`,
  `package/mutation-test/cli`,
  `package/mutation-test/cli-cargo-mutants`,
  `package/mutation-test/cli-unused-export`,
  `package/mvm/cli`,
  `package/nested-wayland-session/cli`,
  `package/open-code-review-issue/cli`,
  `package/page-weight/cli`,
  `package/pi-plugin/spawn`,
  `package/pnpm-shadow/cli`,
  `package/repository-link/check`,
  `package/repository-move/cli`,
  `package/rgffplay/cli`,
  `package/search-fetch/cli`,
  `package/search-shadow/cli`,
  `package/terminal-exec/cli`,
  `package/vmsync/cli`,
  `package/watch-restart/cli`,
  `package/wg/cli-allowedips`,
  `package/wg/cli-quicker`,
  `package/wg/cli-quicker-exempt`,
  `package/windows-firewall/command-app`.
- Tools with many commands,
  where the main tasks must be chosen first:
  `package/crate-release/cli`,
  `package/monorepo-task/core-exec`,
  `package/monorepo-task/pants-build`,
  `package/pi-shared/subagent-driver`,
  `package/browserslist/core-rust`.
- `package/backup-path/cli`,
  `package/dependency-catalog/cli-tighten`,
  `package/deps-update/cli` and `package/page-weight/cli` declare no program,
  so a search of manifests alone misses them.

## Videos of Windows tools

The owner wrote on 2026-12-22:
"mvm has screenshoting capabities and a recording is a series of screenshots."
and
"Since wfwc is partly a GUI tool,
its readme can embed true video."

- How it is made:
  by `package/terminal-recording/windows-desktop-video`.
  A committed TypeScript scenario starts an `mvm` guest of the image `windows-desktop` without network,
  puts the program into it,
  types real keys through QEMU's monitor and saves the guest's screen again and again;
  `ffmpeg` joins the pictures into an H.264 file.
  Nothing inside Windows takes part in the recording,
  so the permission window on its protected desktop is in the picture too.
- **What a trial showed** on 2026-12-22,
  with two commands and the permission window:
  30 pictures per second,
  1024 by 768,
  and 206 KB for 25 seconds.
- How a README shows it:
  GitHub removes a `<video>` that names a file of the repository,
  and plays a file of its own attachment store whose address stands alone on a line,
  also in angle brackets;
  both were seen in the answer of its Markdown API.
  `gh issue comment --attach` uploads the file,
  and [a free plan allows 10 MB for each video](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/attaching-files).
  The video file stays in this repository as well,
  because the attachment is only a published copy.
  [Issue #7260](https://github.com/Aquaticats/Monochromatic/issues/7260) holds the published copies;
  a new recording gets a new comment there,
  and its address replaces the old one in the README.
- Reduced motion:
  GitHub's player starts only when the reader presses play.
- How the weekly check notices an outdated video:
  its runner has no Windows guest,
  so it reads text and not the picture.
  The scenario lists the sentences that a viewer reads in the video,
  and the check looks for each of them in the tool's source on `main`;
  a missing one makes the video outdated.
  This suits `wfwc`,
  whose screens stand in its source as exact text.
  A changed layout,
  an added line or another look of a window is not noticed.
- What the video of `wfwc` needs:
  - The three programs `wfwc.exe`,
    `wfwc-svc.exe` and `wfwc-popup.exe` in one folder of the guest,
    built as [its README](../../package/windows-firewall/command-app/README.md) says.
  - The firewall on and set to stop what goes out,
    and a pretend network card,
    because Windows refuses nothing in a guest without any.
    Both stand under
    ["A machine to try it on"](../../package/windows-firewall/service-app/doc/what-was-measured-on-windows.md#a-machine-to-try-it-on).
  - A program that wants to go out.
    A copy of `C:\Windows\System32\curl.exe` under an invented name,
    such as `photo-backup.exe`,
    does.
- **What the videos of `wfwc` show**.
  One long video had half a minute in which only a countdown moved,
  so there are three short ones,
  each beside the text it shows:
  1.  `first-start`:
      `.\wfwc` typed for the first time,
      its question and the permission window of Windows.
  2.  `answer-the-window`:
      a program is stopped,
      and the window in the corner asks about it.
      The pointer picks one hour and clicks Allow,
      and `wfwc rules` shows the decision.
  3.  `allow-from-the-list`:
      nobody answered the window,
      which happens before the video starts.
      `wfwc` lists what was stopped.
      `wfwc allow 1`,
      `y`,
      the permission window and "Done."
      Then `wfwc rules` shows the decision,
      and `wfwc undo` takes it back.
- **Clicks** go through the mouse of the virtual machine.
  The window of `wfwc` refuses clicks made by a program and accepts these.
- The first picture:
  a player shows it until someone presses play,
  so each scenario names a picture that tells something,
  and the video opens with it for one frame.

## Limits

- An SVG uses the reader's own monospace font.
- An animated image in a README has no pause button;
  the player it links to has one.
- The player depends on GitHub's raw file service,
  which on 2026-12-21 answered with `access-control-allow-origin: *`,
  so a page on another address may read the files.
- Moving the player to another address later means changing every README link.
- [asciinema does not run on Windows](https://github.com/asciinema/asciinema#readme).
  A Windows tool gets a video,
  see "Videos of Windows tools".
- `asciinema`,
  `node-pty`,
  `asg` and `asciinema-player` are new here.
  Each was vetted,
  and the conditions its report in `doc/audit/` names must hold.

## Colors

**Written by Claude** on 2026-12-31.

### Palette

The [Modus themes](https://github.com/protesilaos/modus-themes),
Vivendi in dark mode and Operandi in light mode,
in the player page and in new README pictures.
Vivendi's background is `#000000`.
Every color that prints text has a contrast of at least 7 to 1,
and its six basic colors stand furthest apart of the palettes compared
(GitHub High Contrast,
Catppuccin Mocha,
Dracula+ High Contrast and Solarized).

### Why a palette is not enough

A palette only colors text that a recording marks with a color,
and 132 of the 152 README recordings in `asset/readme/` mark none.
The recorded prompt is plain,
bash does not color what is typed,
`cat` prints plain text,
and some scenarios turn Git's colors off with `color.ui false`.
So those recordings must be made again to gain color.

### What the recorder needed

A scenario waits for the words of a prompt whatever their color,
and the comparison masks a run time or a version that is printed in color.

### Trial

The `commit-named-files` recording of `package/git-policy/cli` made with a colored prompt,
Git's own colors and `bat` in place of `cat`,
in bash,
zsh with `zsh-syntax-highlighting`,
and fish.
The pictures are in [the comparison page](terminal-recordings-with-color-compared.html).
Zsh and fish color commands,
options,
strings and existing files as they are typed.
Bash does not.
Fish refuses 28 typed lines in 23 of the recordings,
most of them for `$?`,
which zsh reads as bash does.

### A trap in zsh

`zsh-syntax-highlighting` colors nothing when it is loaded from a start file,
because `add-zle-hook-widget` gives up while the module `zsh/zle` is not loaded.
The recorder's start file loads that module first
([the record](../troubleshooting/zsh-syntax-highlighting-colors-nothing-when-loaded-from-a-start-file.md)).

## One scenario in every shell

**Written by Claude** on 2026-12-31,
to carry out the owner's decision on every shell with `async-prompt`.
Built in `package/terminal-recording/recorder` and `package/terminal-recording/readme-images`.

### Which shells

A scenario without `shell` is recorded in bash,
zsh,
fish and pwsh,
and one that names a shell only in that one,
because it is about that shell.
The files are named `<name>-in-<shell>.cast`.

### Sample setup

Bash runs the scenario's `.bashrc` once and then starts the recorded shell in its place,
so the folder and the variables carry over and no setup is written four times.
Aliases and functions do not carry over,
so those scenarios now put a command file on `PATH`.

### The prompt

`async-prompt` is built from the checkout and staged beside the recorded program,
and each shell's start file loads it the way its README says.

### Waiting for the prompt

A new step `waitForPrompt` takes the place of waiting for `recorder@recording:~$ `.
`async-prompt` draws a prompt again when a late part arrives,
so the step only counts a prompt drawn after the last Enter.

### Commands that differ

A `type` step may give another text for a shell,
such as `$status` in fish and `$LASTEXITCODE` in pwsh for `$?`.

### Leaving the shell

Plain `exit` ends PowerShell with 0 whatever the last command returned,
so a scenario that expects a failure types `exit $LASTEXITCODE` there.

### Comparing replays

When late parts arrive differs from run to run,
and with it the raw output.
So the check compares what the terminal shows,
as `asciinema convert` writes it to text,
with the masks over clocks and durations.
The first full check on GitHub took 41 minutes for its replays on 2026-12-31,
and all 547 recordings and videos that it replayed matched
([the run](https://github.com/Aquaticats/Monochromatic/actions/runs/53025280604)).
Only `secret-store` was missing,
which was set to build without the network.

### What the four shells brought to light

A recording that ends well can still show an error:
fish printed `Unknown command: until` and went on to the next prompt.
So what each shell shows was compared with zsh for all 137 scenarios.
The differences left are the shells' own,
such as the `exit` that bash prints and the way a long command goes on.

### What a README shows

The zsh picture directly,
the other shells in a collapsed section under it.
A picture compresses to about 7 kB,
so all shells can have pictures.

## Open questions

- What the owner thinks of each finished group,
  which reaches the next group.

## Rejected

- **Images made of pixels** (GIF,
  WebP and AVIF) for terminal recordings:
  larger in every measured recording.
- Recording a Windows tool over SSH:
  it needs an SSH service in the guest,
  and it cannot show a window.
- A still image in place of the animated one:
  nothing moves in the README.
- `aquati.cat` as the player's host:
  it ties a repository tool to the blog's publishing.
- An own asciinema server:
  a service to run and back up,
  and a second place that holds the recordings.
- tmux for key presses:
  it redraws the screen itself,
  so the recording would hold its output instead of the CLI's.
- `portable-pty` for key presses:
  it would need a Rust helper beside the TypeScript scenarios.
