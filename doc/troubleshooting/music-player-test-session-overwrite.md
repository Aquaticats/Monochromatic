# A desktop engine test replaced the saved library

## Symptom (2026-12-17T10:16:29-05:00)

The installed player's `session.json` pointed to a deleted `mp_idle_` fixture
while the running window still showed the real library.
Codex reproduced the write in a disposable configuration home.
The test passed even though it replaced the saved source root and Repeat mode.

## Cause

In `package/music-player/desktop-app/src`,
`engine_tests.rs:89` opens the test folder with a degraded peak cache.
That isolates only the cache.
Dropping the engine sends `Command::Quit` in `engine.rs:968`,
then joins the worker.
The worker calls `controller.save_session()` at `engine.rs:1215`.
`session.rs:358` resolves `identity::config_dir()?`.
The engine test had inherited the running user's config directory.
The per-test override for selected Linux session tests did not cover this worker.

## Recovery on the running machine (2026-12-17T10:18:43-05:00)

The owner chose "Restart the paused player now".
Codex closed the paused window normally,
checked its save and relaunched the same 0.1.16 install.
The correct directory,
selected track,
Repeat mode and 1.408 seconds were saved.
The new window had the same selection and mode,
paused,
but logged a zero position.
That discrepancy is a separate check.
A normal quit repairs this situation only while a running instance still has the correct state.
If the only surviving copy is a backup,
preserve it before opening the app.

## Regression control (2026-12-17T10:39:56-05:00)

Run the nextest filter `test(idle_root_emits_no_extra_queue_updates)` with a disposable configuration directory.
Seed its `musicplayer/session.json` with a distinct source root and Repeat mode and record its SHA-256.
Never run the unprotected revision against a personal profile.
The original test replaced the seed with its temporary directory and In order.
The assertion in `9c0723e8e90` caught the inherited path before writing.

Codex changed the library test build in `ba1b7b7e6ca`.
`identity.rs:167` creates a fresh directory under the test scratch root per nextest process.
Every worker shares it through `std::sync::LazyLock`.
The engine test checks the session destination before starting and reads back the worker's actual save after exit.
The production directory resolver is unchanged.
Launches of the application binary still require a separate disposable user profile.

Codex ran the engine,
session,
identity and shutdown snapshot tests.
All 39 passed and `sha256sum --check` confirmed the seed stayed intact.
This record cites no owner acceptance of the fix.
The application test owned the write,
so no upstream filing applies.
