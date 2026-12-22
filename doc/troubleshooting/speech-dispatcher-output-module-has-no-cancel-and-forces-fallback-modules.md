# speech-dispatcher 0.12.1 has no cancel reason and starts fallback modules with AddModule set

## Symptom

A private `speech-dispatcher` 0.12.1 configured with only one `AddModule` still tries to start
`sd_espeak-ng` and `sd_dummy` from the configured module directory.
The session module directory is deliberately empty,
so the log shows:

```text
Initializing output module espeak-ng-fallback with binary .../no-modules/sd_espeak-ng
Exec of module ".../sd_espeak-ng" with config "..." failed with error 2: No such file or directory
Initializing output module dummy with binary .../no-modules/sd_dummy
Exec of module ".../sd_dummy" with config "..." failed with error 2: No such file or directory
Speech Dispatcher started with 1 output module
```

A recording output module cannot tell an interrupted utterance from a cancelled one:
`speech-dispatcher` sends the same `STOP` line to the module for a `STOP`,
a `CANCEL`,
and a priority replacement,
and the module protocol has no cancel reason.
The module reports `703 STOP` for all of them.

When those two fallback binaries are missing,
the server intermittently dies at startup with
`exit status: 141` (`128 + SIGPIPE`) or logs `ERROR: Bad syntax from output module espeak-ng-fallback 1`,
depending on whether the failed exec closes the module's stdin pipe before the server writes `INIT`.

## Root cause

The server adds the two fallback modules unconditionally after reading `speechd.conf`,
even when `module_number_of_requested_modules()` is non-zero.
`src/server/speechd.c:817-837` of upstream commit
`6781ff1709eca1c3d7f748e5361a6aa157dd5f18` (tag `0.12.1`):

```c
		/* Try to make sure we have something that can speak (with no user parameter) */
		module_add_load_request(
				g_strdup("espeak-ng-fallback"),
				g_strdup("sd_espeak-ng"),
				g_strdup(""),
```

The module's own protocol has only one stop line.
The `SIGPIPE` death is a race in `load_output_module`.
`src/server/module.c:491-516` of the same commit waits only `usleep(100)` and one `WNOHANG`
`waitpid`,
then marks the module working and sends `INIT` on its pipe:

```c
	usleep(100);		/* So that the other child has at least time to fail
				   with the execlp */
	ret = waitpid(module->pid, NULL, WNOHANG);
	if (ret != 0) {
		...
	}
	module->working = 1;
	...
	if (output_send_data("INIT\n", module, 0) != 0) {
```

The server ignores `SIGPIPE` only much later in `main` (`src/server/speechd.c:1416`):

```c
	(void)signal(SIGPIPE, SIG_IGN);
```

So a fallback module whose `execvp` failed and whose read end closed between the `waitpid` and the
write sends `SIGPIPE` to the server,
and the server dies before serving anything.

`src/modules/module_process.c:551-555` of the same commit calls `cmd_stop()` for `STOP\n`:

```c
		else if (!strcmp(line, "STOP\n"))
			cmd_stop();
```

`src/modules/module_process.c:308-312` sets a flag and calls `module_stop()`;
`src/modules/module_process.c:609-612` reports `703 STOP` to the server.
There is no cancel command on the module wire.
On the server side `CANCEL` calls `speaking_cancel` (`src/server/parse.c:734-763`),
which calls `speaking_stop` (`src/server/speaking.c:431-440`),
which calls `output_stop()`,
and `output_stop()` (`src/server/output.c:919-946`) always sends
`SEND_DATA("STOP\n")`.

`speech-dispatcher` also wraps plain-text messages and inserts index marks before the module sees
them.
`src/server/index_marking.c:49-50` and `119-120` add `<speak>` and `</speak>` in text mode,
and `src/server/index_marking.c:97-100` inserts `<mark name="__spd_N"/>` at sentence boundaries,
so a module must strip those before recording the spoken words.

`speech-dispatcher` first asks an output module to accept server-side audio with
`audio_output_method=server` (`src/server/output.c:744-764`).
A module that accepts it gets `output->audio = AUDIOID_TOOPEN`,
and `output_set_speaking_monitor` opens the host audio device through `output_open_audio`
(`src/server/output.c:111-119`),
which would make a recording test touch host audio.
Refusing that AUDIO block with a 3xx reply makes the server fall back to module-local audio
(`src/server/output.c:766-796`) without opening any device.

On this host,
`/etc/apparmor.d/speech-dispatcher` line 11 defines
`profile speech-dispatcher /{,usr/}bin/speech-dispatcher flags=(complain)`.
The exec of `speech-dispatcher` therefore enters a profile,
which clears `PR_SET_PDEATHSIG` per
[`pdeathsig-is-cleared-by-a-confined-exec.md`](pdeathsig-is-cleared-by-a-confined-exec.md).
The server must run under the session binary's supervisor process so it ends with the session even
on `SIGKILL`.

## Verification

Versions and sources:

- `speech-dispatcher` 0.12.1 installed on the host (`speech-dispatcher --version`).
- Upstream `brailcom/speechd` tag `0.12.1`,
  commit `6781ff1709eca1c3d7f748e5361a6aa157dd5f18`,
  cloned to the run scratch folder and read at the cited lines.
- The private server's own log at `.../speech-dispatcher.log` in the test directory.
- The regression tests in `package/nested-wayland-session/cli/src/speech_capture_tests.rs`
  and `src/speech_recording_module_tests.rs`.

Working catalog:

- AddModule with the hidden recording module and an empty module directory:
  the server logs the failed `sd_espeak-ng` and `sd_dummy` starts and still starts with
  `Speech Dispatcher started with 1 output module`;
  the recording module serves all speech.
- With `speech-dispatcher` started with `SIGPIPE` ignored,
  a write to a fallback module that already exited fails with an error,
  the failed load ends,
  and the server goes on.
  The test `a_helper_ignores_broken_pipes_only_when_asked` checks that the helper starts that way.
- A plain `spd-say "Hello, world! Second sentence?"` arrives at the module as
  `<speak>Hello, world!<mark name="__spd_0"/> Second sentence?</speak>`,
  and the test record
  holds `Hello, world! Second sentence?`.
- Refusing `audio_output_method=server` with `303 ERROR INVALID PARAMETER OR VALUE` makes the
  server send the module-local AUDIO block;
  no audio device is opened and no sound is played.
- A long message followed quickly by a second message gets `STOP` and `703 STOP`,
  then a new
  `SPEAK`,
  so the test records `Interrupted` when the next begin is within 500 ms.
- A long message followed by `spd-say --cancel` gets only `STOP`,
  so the test records `Cancelled`.

Failing catalog:

- Treating every `STOP` as a cancellation fails the interruption test,
  because an interrupted
  message receives the same line.
- Accepting `audio_output_method=server` makes `speech-dispatcher` call `output_open_audio` and
  log `Opening audio failed` for the host's pulse device.
- Omitting an explicit module directory or using the host's `/etc/speech-dispatcher` config
  would load the host's modules,
  which is avoided by the private `speechd.conf`.

## Verified workarounds

The package's `SpeechCapture`:

- writes a private `speechd.conf` with one `AddModule` and an empty private `--module-dir`;
- starts the server with `SIGPIPE` ignored,
  which `exec` preserves,
  so the two unconditional fallback attempts cannot end it;
- runs the hidden recording module as a mode of the session binary,
  selected by `__MONOCHROMATIC_SPEECH_RECORDING_MODULE`,
  and rejects `audio_output_method=server`;
- strips `<speak>`,
  `</speak>`,
  and `<mark name="__spd_N"/>` markers and decodes
  `&lt;`,
  `&gt;`,
  `&amp;` before writing the spoken text;
- classifies a `703 STOP` as interrupted when a newer begin arrives within 500 ms of the stop,
  and cancelled otherwise;
- starts `speech-dispatcher` under the existing supervisor process so the AppArmor profile
  transition that clears the parent-death signal cannot leave it running;
  the recording module sets its own parent-death signal on its dispatcher parent.

Tradeoffs:
the interruption window is a heuristic,
because the module wire has no cancel reason.
A cancel followed by a new utterance within 500 ms is recorded as interrupted.
A message replaced after more than 500 ms is recorded as cancelled.
The two failed fallback module starts are logged by the server but harmless.

## What did not work

Symlinking `sd_espeak-ng` and `sd_dummy` to `/bin/cat` only narrowed the race.
The server passes each module a configuration path as its argument,
`cat` cannot open it and exits at once,
and on 2026-12-22 a test run on a busy host still got `exit status: 141`.

## What does not work

- Asking `speech-dispatcher` to send a distinct cancel command to the module:
  the module protocol has none in 0.12.1.
- Leaving the module directory truly empty while the server requests its unconditional fallbacks:
  the server can die with `SIGPIPE` (status 141) before it ignores the signal.
- Relying on `PR_SET_PDEATHSIG` in the session for `speech-dispatcher` on this host:
  the host's AppArmor profile attaches at exec and clears it.
- Pointing the host's `speech-dispatcher` at a private socket through its autospawn helper:
  it collides with the host's running server and its pid file,
  so the session starts its own
  instance with `--run-single` and a private `--config-dir`,
  `--module-dir`,
  `--socket-path`,
  `--log-dir`,
  and `--pid-file`.

## Upstream filing decision

Nothing to file.

1. Is it really upstream's fault?
   No. The unconditional fallback modules are deliberate ("Try to make sure we have something that
   can speak") and harmless when the module directory is private.
   The missing cancel reason is an interface limit of the module protocol,
   not a crash or wrong
   output.
2. Can upstream fix it?
   Possibly,
   by adding an optional cancel notification to the module protocol,
   but that is a
   protocol extension and the current behavior is documented by the existing events.
3. Are they supporting this use case?
   Output modules are supported;
   recording modules are not a stated use case.
4. Would the repo welcome our contribution?
   Not assessed;
   no contribution is needed for this repository's task.
5. Will they likely fix it?
   Not requested.
6. Anything to report?
   No defect report is needed;
   the behavior is recorded here for the next investigator.

No `.out-of-scope/` entry for `speech-dispatcher` was found.
No upstream issue or comment is drafted,
and filing is not recommended.
