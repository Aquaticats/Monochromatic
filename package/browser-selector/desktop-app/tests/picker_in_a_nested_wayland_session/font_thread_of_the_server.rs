//! Which thread of the server reads the installed fonts,
//! counted from the file calls `strace` records:
//! the main thread must read none of them,
//! because Slint's own font thread is what keeps them off the link's way.

/// The harness of a running server.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     Each test starts a server of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runningServer from './running_server.ts';
/// ```
use crate::running_server;
/// One recorded call.
/// What:
///     `Call` of the hidden KWin session's crate is one line of an `strace` record,
///     with the call's thread number and its path.
/// Why:
///     The test asks which thread opened each font file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Call } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::files_and_programs_opened::Call;
/// Reading a record.
/// What:
///     `calls_in` of the same module turns the text of a record into its calls.
/// Why:
///     The record is text when it is read from the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { callsIn } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::files_and_programs_opened::calls_in;

/// What:
///     Whether `path` is fontconfig's configuration,
///     its cache or an installed font file.
///     `&str` is text lent to read.
/// Why:
///     Fontconfig's own files and the fonts' files are the reads the prefetched thread moves off the main thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAFontFile(path: string): boolean;
/// ```
fn is_a_font_file(path: &str) -> bool {
    // What:     `.starts_with` and `.contains` ask about parts of the path; `||` is "or".
    // Why:      Fontconfig's configuration stands under `/etc/fonts`, its cache under a `fontconfig` folder,
    //           and the fonts under a `fonts` folder or with a font file's ending wherever else they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path.startsWith('/etc/fonts') || path.includes('/fontconfig') || path.includes('/fonts')
    //   || path.includes('/.fonts') || /\.(ttf|otf|ttc|otc|pfb|pcf|pcf\.gz|woff2?)$/i.test(path);
    // ```
    if path.starts_with("/etc/fonts")
        || path.contains("/fontconfig/")
        || path.ends_with("/fontconfig")
        || path.contains("/fonts/")
        || path.ends_with("/fonts")
        || path.contains("/.fonts/")
    {
        return true;
    }
    // `.to_ascii_lowercase()` copies the text with ASCII letters small, so upper-case endings match too.
    let small = path.to_ascii_lowercase();
    for ending in [
        ".ttf", ".otf", ".ttc", ".otc", ".pfb", ".pcf", ".pcf.gz", ".woff", ".woff2",
    ] {
        if small.ends_with(ending) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether `call` opened a file,
///     and not just looked at one.
/// Why:
///     The question is which thread reads the fonts into Slint's collection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Call } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// const opensAFile = (call: Call) => ['open', 'openat', 'openat2', 'creat'].includes(call.called);
/// ```
fn opens_a_file(call: &Call) -> bool {
    return matches!(
        call.called.as_str(),
        "open" | "openat" | "openat2" | "creat"
    );
}

/// What:
///     Waits until the server has a thread named `accept`,
///     which it starts after it set up Slint and read the fonts.
///     `u32` is the server's process number.
/// Why:
///     Only then has the server finished the font work the test judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheAcceptingThread(process: number): void;
/// ```
fn wait_for_the_accepting_thread(process: u32) {
    running_server::wait_without_a_session("the server's accepting thread", || {
        // What:     `read_dir` lists the server's threads; a failed read means the process is not there yet.
        // Why:      The kernel names each thread in a file `comm` inside the thread's folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = tryReaddir(`/proc/${process}/task`); if (!entries) return false;
        // ```
        let Ok(entries) = std::fs::read_dir(format!("/proc/{process}/task")) else {
            return false;
        };
        // `for entry in entries` walks the folder; `let Ok(thread) = entry else { continue; }` skips a failure.
        for entry in entries {
            let Ok(thread) = entry else {
                continue;
            };
            // `thread.path().join("comm")` is the file with the thread's name; `.trim()` drops its line end.
            let Ok(name) = std::fs::read_to_string(thread.path().join("comm")) else {
                continue;
            };
            if name.trim() == "accept" {
                return true;
            }
        }
        return false;
    });
}

/// What:
///     The server opens the font configuration and the font files on a thread other than its main thread,
///     counted from the `strace` record of its start:
///     the main thread opens none of them,
///     and another thread opens some.
/// Why:
///     The main thread opens the window;
///     reading every installed font there delays the first link on a computer with many fonts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the server reads fonts off its main thread', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_server_reads_fonts_off_its_main_thread() {
    let server = running_server::start_with_recorded_calls("fonts-off-the-main-thread", 300);
    // What:     `server.listening_server()` reads the number of the process that listens, or nothing until it
    //           does; `wait_for_the_accepting_thread` waits until the server answers connections.
    // Why:      The font work happens before that thread starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitFor(() => server.listeningServer() !== undefined);
    // waitForTheAcceptingThread(server.listeningServer()!);
    // ```
    running_server::wait_without_a_session("the server to listen", || {
        return server.listening_server().is_some();
    });
    let process = server
        .listening_server()
        .expect("the server listens after the wait");
    wait_for_the_accepting_thread(process);
    // What:     Wait until the record holds a font open, so the tracer has flushed its lines.
    // Why:      Reading the record while the tracer still holds its last block could miss the lines it holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitFor(() => callsIn(tryRead(server.callRecord()) ?? '').some((call) => isAFontFile(call.path)));
    // ```
    running_server::wait_without_a_session("the server's recorded font calls", || {
        let Ok(record) = std::fs::read_to_string(server.call_record()) else {
            return false;
        };
        return calls_in(&record).iter().any(|call| {
            return !call.runs_a_program && opens_a_file(call) && is_a_font_file(&call.path);
        });
    });
    // `.call_record()` is where `strace` writes; `read_to_string` reads it; `.expect` stops the test on failure.
    let text =
        std::fs::read_to_string(server.call_record()).expect("read the server's call record");
    let calls = calls_in(&text);
    // What:     `main_thread_opens` collects the paths the server's main thread opened; `font_opens` counts
    //           every font open by any thread. `Vec::new()` is an empty list.
    // Why:      Both halves of the judgement are counted, and the list names what the main thread read when it fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mainThreadOpens: string[] = [];
    // let fontOpens = 0;
    // ```
    let mut main_thread_opens: Vec<String> = Vec::new();
    let mut font_opens: usize = 0;
    for call in &calls {
        if call.runs_a_program || !opens_a_file(call) || !is_a_font_file(&call.path) {
            continue;
        }
        font_opens += 1;
        if call.process == process {
            main_thread_opens.push(format!("{} {}", call.called, call.path));
        }
    }
    // What:     `assert!` fails with its message when the condition is false; `font_opens > 0` says the record
    //           saw the font reads at all.
    // Why:      A record cut before the fonts were read would hide the fault.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(fontOpens > 0, 'the record holds no font file open');
    // ```
    assert!(
        font_opens > 0,
        "the server's call record holds no open of a font configuration or font file, so it saw too little"
    );
    // `.join("\n")` writes each path on its own line.
    assert!(
        main_thread_opens.is_empty(),
        "the server's main thread opened {} font file or configuration file(s), which the font thread must do:\n{}",
        main_thread_opens.len(),
        main_thread_opens.join("\n")
    );
}
