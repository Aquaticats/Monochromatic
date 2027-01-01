//! What:
//!     How many processor cycles the start of `wfwc-svc` uses until it has answered one question on its read channel,
//!     as a multiple of what an empty Rust program uses.
//! Why:
//!     A person starts the PC or the service and waits for its first answer.
//!     `wfwc-svc run` is the service's own console start:
//!     it checks the data and program folders,
//!     loads the stored state,
//!     reads the clock,
//!     BootId and audit setting through `windows-access-rust`,
//!     starts both named pipes and the refusal watch,
//!     and answers `ReadState` on the read channel.
//!     It installs no Windows service and changes no firewall rule while the stored state is empty.
//!     Processor cycles are compared and not time on the clock,
//!     because a busy computer can make either program wait without changing what each used,
//!     and `GetProcessTimes` counts a short program in whole 15.625 ms ticks
//!     (doc/troubleshooting/windows-getprocesstimes-counts-short-programs-in-ticks.md).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (process.platform !== 'win32') process.exit(0);
//! ```
#![cfg(windows)]

use monochromatic_empty_home as _;

/// Import the whole comparison of a program against an empty one.
/// What:
///     `compare_two_programs` takes turns of a subject against two control arms,
///     prints every counted turn in its report,
///     and judges the ratio and the control's spread.
///     It is from the repository's own crate for comparing programs by turns,
///     `package/speed-comparison-in-turns/core-rust`.
/// Why:
///     The service and the empty program take turns in one run,
///     and the shared crate owns the turn order and the verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::compare_two_programs;

/// Import how many rounds the shared comparison takes.
/// What:
///     `Rounds` says how many warm-up rounds come first,
///     how many counted rounds come before the first verdict,
///     and how many counted rounds are taken at most.
/// Why:
///     One uncounted round puts both programs in the file cache before the counted ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rounds } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Rounds;

/// Import which side of the shared comparison a turn is for.
/// What:
///     `Side` is the subject or the control of `TimeASide`.
/// Why:
///     A turn asks for it and starts the matching program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Side } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Side;

/// Import the interface the shared comparison takes turns through.
/// What:
///     `TimeASide` is a trait:
///     a value with one method that times one turn of a side.
/// Why:
///     This file implements it by starting the service or the empty program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimeASide } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::TimeASide;

/// Import what the subject is held to.
/// What:
///     `Bounds` holds the figure compared,
///     the most times the subject may take of the control,
///     and the most the control's two arms may differ.
/// Why:
///     The service's bound comes from this test's measurements on GitHub's Windows runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Bounds;

/// Import which turn stands for an arm.
/// What:
///     `Figure` is the fastest counted turn or the middle one.
/// Why:
///     The fastest turn is nearest to what the program itself takes,
///     because a busy computer only adds time to a turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Figure } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Figure;

/// Import the untyped pointer type the Win32 handle conversion takes.
/// What:
///     `c_void` is the C pointer's target type with no value behind it.
/// Why:
///     `HANDLE` wraps a raw `*mut c_void` in the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native pointer type.
/// ```
use std::ffi::c_void;

/// Import the owned and borrowed path types.
/// What:
///     `Path` lends a filesystem path and `PathBuf` owns one.
/// Why:
///     The copied service and empty program run from a trusted folder,
///     and that folder and both program paths must be cleaned up after the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the way to read text from a child's error stream.
/// What:
///     `Read` is the trait that gives a stream `read_to_string`.
/// Why:
///     When the service ends before answering,
/// its error text explains why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `stream.read().toString()`.
/// ```
use std::io::Read;

/// Import the way to read a child process's Win32 handle.
/// What:
///     `AsRawHandle` is a trait giving the raw handle value of an owned Win32 handle.
/// Why:
///     `QueryProcessCycleTime` takes the child's process handle while it lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child.processHandle.raw
/// ```
use std::os::windows::io::AsRawHandle;

/// Import the Windows-only settings of a process start.
/// What:
///     `CommandExt` is a trait adding `creation_flags` to `Command`.
/// Why:
///     Both programs are started without a visible console window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `windowsHide` option of `spawnSync`.
/// ```
use std::os::windows::process::CommandExt;

/// Import the record of a started program.
/// What:
///     `Child` is a program that already runs and can be waited for,
/// killed and read from.
///     Its sibling `Output` holds what a finished program wrote.
/// Why:
///     The service runs until it answers and is then stopped,
///     while the empty program is waited for until it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;

/// Import the builder that starts another program.
/// What:
///     `Command` collects a program,
///     its words and its streams,
///     and then starts it.
/// Why:
///     Every turn starts one of the two programs with its own settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the record of a finished program's status.
/// What:
///     `ExitStatus` says whether a program ended well or with which code.
/// Why:
///     An empty program that failed at once would look fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode
/// ```
use std::process::ExitStatus;

/// Import the choice of what a program's stream is connected to.
/// What:
///     `Stdio::null()` connects a stream to nothing,
///     `Stdio::piped()` connects it to a pipe the test reads,
///     and its sibling `inherit()` connects it to the test's own stream.
/// Why:
///     Nobody answers the timed programs,
///     and the service's error text is kept for a failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `stdio` option of `spawn`.
/// ```
use std::process::Stdio;

/// Import sleeping between connection tries.
/// What:
///     `std::thread` is the standard library's thread module,
///     whose `sleep` pauses this test thread.
/// Why:
///     The read pipe does not exist yet when the service has just started,
///     so the test tries again shortly after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `await new Promise((resolve) => setTimeout(resolve, 10))`.
/// ```
use std::thread;

/// Import the span of time and the clock that measures elapsed time.
/// What:
///     `Duration` is an amount of time in Rust's standard library,
///     and `Instant` is a monotonic clock for measuring how much passed.
/// Why:
///     The shared comparison takes one duration per turn,
///     and the startup wait has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds and `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the Windows handle type.
/// What:
///     `HANDLE` is a reference to an operating-system object as a raw pointer.
/// Why:
///     `QueryProcessCycleTime` takes the process handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HANDLE } from 'win32-api';
/// ```
use windows::Win32::Foundation::{
    ERROR_SUCCESS,
    HANDLE,
    HLOCAL,
    LocalFree,
};

/// Import the Windows security types and calls that make a program folder trusted.
/// What:
///     `ConvertStringSecurityDescriptorToSecurityDescriptorW` turns SDDL text into a descriptor,
///     `GetSecurityDescriptorDacl` reads its DACL,
///     `ConvertStringSidToSidW` turns an account SID text into a SID,
///     and `SetNamedSecurityInfoW` writes the owner and DACL onto a path.
/// Why:
///     The service refuses to run from a folder an ordinary account can change,
///     and the hosted runner's `D:\` root is such a folder,
///     so the test copies the service and control into its own trusted folder under Program Files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Win32 security calls for setting an owner and DACL.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    ConvertStringSidToSidW,
    SDDL_REVISION_1,
    SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
use windows::Win32::Security::{
    ACL,
    DACL_SECURITY_INFORMATION,
    GetSecurityDescriptorDacl,
    OWNER_SECURITY_INFORMATION,
    PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
    PSID,
};

/// Import the Win32 wide-string types for the security calls.
/// What:
///     `HSTRING` owns a null-terminated UTF-16 string and `PCWSTR` lends one to a Win32 call.
/// Why:
///     The security calls take UTF-16 paths,
/// SDDL text and account SID text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 strings for Win32.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// Import the Windows flag that starts a program without a console window.
/// What:
///     `CREATE_NO_WINDOW` is the process-creation flag for a console program with no visible window.
/// Why:
///     Both programs are started without a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // CREATE_NO_WINDOW from Win32 process creation.
/// ```
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// Import the Windows call that reads the processor cycles a process used.
/// What:
///     `QueryProcessCycleTime` asks Windows for the number of processor clock cycles a process has used.
///     Windows counts these cycles much more finely than the tick-sized processor times of `GetProcessTimes`,
///     which read zero or one 15.625 ms tick for a short program.
/// Why:
///     This is how Windows reports the processor work the service and the empty program did,
///     and it tells an empty program's start from the service's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // QueryProcessCycleTime from kernel32.
/// ```
use windows::Win32::System::WindowsProgramming::QueryProcessCycleTime;

/// Import the service's message values and its client call of the read channel.
/// What:
///     `Request::ReadState` asks the service whether it runs and what it holds,
///     `Reply::ServiceState` is that answer,
///     and `call_read` connects to the read pipe,
///     sends one request and waits for its final reply.
/// Why:
///     `ReadState` is the first question `wfwc` asks a starting service,
///     and the shared client connects with the same owner check and time limit a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request, callRead } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    Reply,
    Request,
    call_read,
};

/// What:
///     The word that runs the service in this console instead of installing it as a Windows service.
///     `&str` is borrowed text built into the program;
///     its sibling `String` owns text that can change.
/// Why:
///     `run` starts the same runtime the service runs,
///     installs no service and leaves no service behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_WORD = 'run';
/// ```
const RUN_WORD: &str = "run";

/// What:
///     How long the test waits for the service's first answer.
///     `Duration` is a span of time.
/// Why:
///     The service answered 0.7 to 0.8 s after its start on Windows
///     (doc/what-was-measured-on-windows.md);
///     30 s leaves room for a busy GitHub runner while still ending a stuck service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_TIMEOUT = 30_000;
/// ```
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

/// What:
///     How long the test pauses after an answer attempt found no pipe yet.
///     `Duration` is a span of time.
/// Why:
///     The service creates its pipe within a few milliseconds,
///     so this retries soon without spinning the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_PAUSE = 10;
/// ```
const RETRY_PAUSE: Duration = Duration::from_millis(10);

/// What:
///     One round of all arms thrown away first,
///     while both programs get into the file cache and the service creates its data folder.
///     `usize` is a whole number sized for counting (siblings:
///     `u32`,
///     `u64`,
///     `i32`).
/// Why:
///     A cold first start of each program must not count in the times,
///     and one round takes one turn of every arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// What:
///     Counted rounds before the first verdict.
/// Why:
///     Five turns of the service against ten of the control give the fastest turn of each side,
///     and one disturbed turn does not set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 5;
/// ```
const COUNTED_ROUNDS: usize = 5;

/// What:
///     Counted rounds at most,
///     when the first verdict is not within the bound.
/// Why:
///     A busy moment on a shared runner costs more rounds and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 15;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 15;

/// What:
///     How far the control's two arms may differ before the run says nothing.
///     `f64` is the number with a fraction (siblings:
///     `f32`,
///     with half the digits,
///     and the whole-number types).
/// Why:
///     Five measurements in one GitHub run (run 51879793218) gave control spreads 1.004,
///     1.018,
///     1.020,
///     1.015 and 1.013.
///     The highest is 1.020 and 1.25 leaves room above it on a busy runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_THE_EMPTY_PROGRAM = 1.25;
/// ```
const MOST_SPREAD_OF_THE_EMPTY_PROGRAM: f64 = 1.25;

/// What:
///     Most processor cycles a service answer may use,
///     as a multiple of what the empty Rust program uses.
/// Why:
///     Five measurements in one GitHub run (run 51879793218) gave ratios 12.017,
///     11.770,
///     11.533,
///     11.737 and 11.581.
///     One and a half times the highest,
///     12.017,
///     is 18.0255.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_OF_AN_EMPTY_PROGRAM = 18.0255;
/// ```
const MOST_TIMES_OF_AN_EMPTY_PROGRAM: f64 = 18.0255;

/// What:
///     The trusted folder under Program Files that holds the copied service and control during the test.
///     The process id keeps it apart from any other run on the machine.
/// Why:
///     The built programs live under the checkout's `target` folder on `D:\`,
///     whose root an ordinary account can re-permission on GitHub's runners.
///     Program Files is the folder the installed service runs from,
///     and the test removes its own folder after the last turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAFE_PROGRAM_FOLDER_PREFIX = 'C:\\Program Files\\wfwc-service-speed-test';
/// ```
const SAFE_PROGRAM_FOLDER_PREFIX: &str = r"C:\Program Files\wfwc-service-speed-test";

/// What:
///     The SDDL text for the trusted program folder:
///     a protected list giving SYSTEM and Administrators full control and Users read and execute.
/// Why:
///     The service's program-folder check accepts this owner and rights list,
///     and copying a program into such a folder does not expose the folder to ordinary writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_FOLDER_SAFE_SDDL = 'D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)';
/// ```
const PROGRAM_FOLDER_SAFE_SDDL: &str = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)";

/// What:
///     The SDDL text for each copied executable:
///     a protected list giving SYSTEM and Administrators full control and Users read and execute.
/// Why:
///     The service's program-file check accepts this rights list on the executable itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_FILE_SAFE_SDDL = 'D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;GRGX;;;BU)';
/// ```
const PROGRAM_FILE_SAFE_SDDL: &str = "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;GRGX;;;BU)";

/// What:
///     The SID text of Builtin Administrators,
///     the owner the service's checks trust.
/// Why:
///     Setting the copied folder and programs to this owner makes the service accept them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADMINISTRATORS_SID = 'S-1-5-32-544';
/// ```
const ADMINISTRATORS_SID: &str = "S-1-5-32-544";

/// What:
///     `enable_restore_privilege` enables the token's restore and take-ownership privileges.
///     The token is the test process's access token.
/// Why:
///     Windows needs these privileges to set the owner of the copied folder and programs to Administrators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enableRestorePrivilege(): void
/// ```
fn enable_restore_privilege() {
    use windows::Win32::Foundation::LUID;
    use windows::Win32::Security::{
        AdjustTokenPrivileges,
        LUID_AND_ATTRIBUTES,
        LookupPrivilegeValueW,
        SE_PRIVILEGE_ENABLED,
        TOKEN_ADJUST_PRIVILEGES,
        TOKEN_PRIVILEGES,
    };
    use windows::Win32::System::Threading::{
        GetCurrentProcess,
        OpenProcessToken,
    };
    let mut token: HANDLE = HANDLE::default();
    let _ = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) };
    for name in [
        windows::Win32::Security::SE_RESTORE_NAME,
        windows::Win32::Security::SE_TAKE_OWNERSHIP_NAME,
    ] {
        let mut luid: LUID = LUID::default();
        let _ = unsafe { LookupPrivilegeValueW(PCWSTR::null(), name, &mut luid) };
        let privileges: TOKEN_PRIVILEGES = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        let _ = unsafe { AdjustTokenPrivileges(token, false, Some(&privileges), 0, None, None) };
    }
    let _ = token;
}

/// What:
///     `apply_admin_sddl` writes one SDDL DACL and Administrators ownership onto one path.
///     `path` names an existing folder or file and `sddl` is its security descriptor text.
/// Why:
///     The service refuses a folder or program whose owner or DACL an ordinary account can change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyAdminSddl(path: string, sddl: string): void
/// ```
fn apply_admin_sddl(
    path: &Path,
    sddl: &str,
) {
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let sddl_text: HSTRING = HSTRING::from(sddl);
    // SAFETY: the SDDL text outlives the call and the descriptor is freed before return.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl_text.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    }
    .expect("parse the program folder security text");
    let mut present = windows::core::BOOL(0);
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut defaulted = windows::core::BOOL(0);
    // SAFETY: the descriptor is valid while its DACL is read.
    unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) }
        .expect("read the program folder DACL");
    let owner_text: HSTRING = HSTRING::from(ADMINISTRATORS_SID);
    let mut owner_sid: PSID = PSID::default();
    // SAFETY: the SID text outlives the call and the SID is freed before return.
    unsafe { ConvertStringSidToSidW(PCWSTR(owner_text.as_ptr()), &mut owner_sid) }
        .expect("parse the Administrators SID");
    let path_text: HSTRING = HSTRING::from(path.as_os_str());
    // SAFETY: the wide path, SID and descriptor's DACL outlive the call.
    let status = unsafe {
        SetNamedSecurityInfoW(
            PCWSTR(path_text.as_ptr()),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION
                | DACL_SECURITY_INFORMATION
                | PROTECTED_DACL_SECURITY_INFORMATION,
            Some(owner_sid),
            None,
            Some(dacl),
            None,
        )
    };
    // SAFETY: the SID and descriptor are owned allocations freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(owner_sid.0)));
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    assert_eq!(
        status,
        ERROR_SUCCESS,
        "set the trusted rights on {}",
        path.display()
    );
}

/// What:
///     `SafeProgramFolder` owns the copied service and empty program in a trusted folder
///     and removes that folder when the test ends.
/// Why:
///     Both programs must start from a folder only administrators can write,
///     and no copied program or folder may be left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SafeProgramFolder { servicePath: string; emptyPath: string; [Symbol.dispose](): void }
/// ```
struct SafeProgramFolder {
    /// The trusted folder holding both copied programs.
    folder: PathBuf,
    /// The copied built service program.
    service_program: PathBuf,
    /// The copied built empty program.
    empty_program: PathBuf,
}

impl SafeProgramFolder {
    /// What:
    ///     `new` creates the trusted folder,
    ///     copies both built programs into it and secures each one.
    /// Why:
    ///     The service checks its folder,
    ///     ancestors and executable before running,
    ///     while the control runs beside it under the same conditions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): SafeProgramFolder
    /// ```
    fn new() -> Self {
        enable_restore_privilege();
        let folder: PathBuf = PathBuf::from(format!(
            "{SAFE_PROGRAM_FOLDER_PREFIX}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("create the trusted test program folder");
        apply_admin_sddl(folder.as_path(), PROGRAM_FOLDER_SAFE_SDDL);
        let service_program: PathBuf = folder.join("wfwc-svc.exe");
        let empty_program: PathBuf = folder.join("wfwc-svc-empty-program.exe");
        std::fs::copy(env!("CARGO_BIN_EXE_wfwc-svc"), &service_program)
            .expect("copy the built service into the trusted folder");
        std::fs::copy(env!("CARGO_BIN_EXE_wfwc-svc-empty-program"), &empty_program)
            .expect("copy the built empty program into the trusted folder");
        apply_admin_sddl(service_program.as_path(), PROGRAM_FILE_SAFE_SDDL);
        apply_admin_sddl(empty_program.as_path(), PROGRAM_FILE_SAFE_SDDL);
        return Self {
            folder,
            service_program,
            empty_program,
        };
    }
}

impl Drop for SafeProgramFolder {
    /// What:
    ///     `drop` removes the copied programs and their trusted folder.
    /// Why:
    ///     The speed test leaves no program or folder behind on the runner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose](): void { rmSync(this.folder, { recursive: true, force: true }); }
    /// ```
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// What:
///     `stderr_of` reads the text the program wrote to its error stream.
///     `&mut Child` lends the child so taking its stream changes it.
/// Why:
///     A service that fails before answering says why on its error stream,
///     and the test failure should show those words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stderrOf(child: ChildProcess): string
/// ```
fn stderr_of(child: &mut Child) -> String {
    // What:     `child.stderr.take()` moves the stream out of the child as `Option`,
    //           and `let Some(...) = ... else` returns the empty text when there is none.
    // Why:      A stream can be read only once, and a missing one has no text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = child.stderr; if (stream === null) return '';
    // ```
    let Some(mut stream) = child.stderr.take() else {
        return String::new();
    };
    // What:     `String::new()` starts an empty growable text that `read_to_string` fills.
    // Why:      The failure message needs an owned text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    // What:     `stream.read_to_string(&mut text)` reads the stream to its end into `text`.
    //           `&mut text` lends the text so the call may append to it;
    //           `let _ =` discards the byte count or read error.
    // Why:      The test goes on to report what it got even if reading the stream fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { text = stream.read().toString(); } catch {}
    // ```
    let _ = stream.read_to_string(&mut text);
    // `return text` hands the owned error text to the caller.
    return text;
}

/// What:
///     `stop_and_errors_of` ends the service process,
///     waits until it is gone and answers its error text.
///     `&mut Child` lends the child so the calls change it.
/// Why:
///     No service process may be left behind when a turn fails,
///     and its error text explains the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopAndErrorsOf(child: ChildProcess): string
/// ```
fn stop_and_errors_of(child: &mut Child) -> String {
    // What:     `child.kill()` asks Windows to end the process,
    //           and `let _ =` ignores an error when it already ended.
    // Why:      A failed test must not leave the service running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { child.kill(); } catch {}
    // ```
    let _ = child.kill();
    // What:     `child.wait()` waits until the ended process is reaped.
    // Why:      A killed process is gone only after it was waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await waitForExit(child); } catch {}
    // ```
    let _ = child.wait();
    return stderr_of(child);
}

/// What:
///     `processor_cycles_until_the_service_answers` starts the built `wfwc-svc` with `run`,
///     asks `ReadState` until the service answers,
///     reads the processor cycles Windows reports for the process,
///     and stops and reaps it.
///     No word list is needed because `run` is its only word.
/// Why:
///     The service is the program a person waits for,
///     and its processor cycles from its start until the answer are what the test holds to a bound.
///     The cycles are read from the child's still-open handle before it is stopped,
///     and one cycle is passed as one nanosecond to the shared comparison,
///     which reads only ratios and spreads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorCyclesUntilTheServiceAnswers(): number
/// ```
fn processor_cycles_until_the_service_answers(service_program: &Path) -> Duration {
    // What:     `Command::new(program)` begins the description of the program to start.
    // Why:      The test starts this build and not a `wfwc-svc` that is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(builtService);
    // ```
    let mut command: Command = Command::new(service_program);
    // What:     `.arg(RUN_WORD)` adds the word `run`;
    //           `.stdin` and `.stdout` connect those streams to nothing;
    //           `.stderr(Stdio::piped())` connects the error stream to a pipe the test reads on failure.
    // Why:      `run` is the console start of the service,
    //           nobody answers it and its normal output is not read,
    //           while its error text is kept for a failure message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.arg('run').stdin('ignore').stdout('ignore').stderr('pipe');
    // ```
    command
        .arg(RUN_WORD)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    // What:     `creation_flags` passes Windows a number whose bits are settings.
    //           `CREATE_NO_WINDOW` is the bit for a console nobody sees,
    //           and `.0` takes the number out of the type that wraps it.
    // Why:      The service then starts in the same way as a background console program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.options.windowsHide = true;
    // ```
    command.creation_flags(CREATE_NO_WINDOW.0);
    // What:     `.spawn()` starts the program and answers a handle to it.
    //           `.expect(...)` takes the handle out of its `Result` or ends the test with that message.
    // Why:      The test needs the running child's handle to read its cycles and to stop it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(...);
    // ```
    let mut child: Child = command.spawn().expect("start the built wfwc-svc program");
    // What:     `Instant::now()` records the moment the startup wait starts.
    // Why:      The retry loop needs a deadline of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = performance.now();
    // ```
    let started: Instant = Instant::now();
    // What:     `loop { ... }` repeats until a `break` leaves it,
    //           and `break` here leaves only after the service answered `ReadState`.
    // Why:      The read pipe appears only after the service has started its listeners,
    //           so the first attempts may find no pipe yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `match call_read(Request::ReadState)` connects to the read pipe,
        //           sends the state question and matches the result.
        // Why:      `ReadState` is the one question this test waits for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = callRead(Request.ReadState);
        // ```
        match call_read(Request::ReadState) {
            // What:     `Ok(Reply::ServiceState { .. })` is the answer that the service state was returned.
            // Why:      Only that answer counts as the service having answered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case Ok(Reply.ServiceState): break;
            // ```
            Ok(Reply::ServiceState {
                ..
            }) => break,
            // What:     `Ok(other)` is any other reply value;
            //           `stop_and_errors_of(&mut child)` stops and reaps the service and returns its error text,
            //           and `panic!(...)` fails the test with it.
            // Why:      Another reply means the service is not the one this test expects,
            //           and no process may be left behind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case Ok(other): throw new Error(`... ${other} ... ${stopAndErrorsOf(child)}`);
            // ```
            Ok(other) => {
                let errors: String = stop_and_errors_of(&mut child);
                panic!("the service answered {other:?} instead of its state: {errors}");
            }
            // What:     `Err(error)` is a failed connect or a failed question;
            //           the block checks whether the process ended,
            //           whether the deadline passed,
            //           and otherwise sleeps briefly before another try.
            // Why:      A missing pipe right after start is expected,
            //           while an ended service or a missed deadline is a failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case Err(error): ...
            // ```
            Err(error) => {
                // What:     `child.try_wait()` asks whether the service already ended without blocking,
                //           and `.expect(...)` unwraps that check.
                // Why:      A service that refused to start would otherwise be waited for until the deadline.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const status = tryWait(child);
                // ```
                if let Some(status) = child
                    .try_wait()
                    .expect("check whether the service ended before answering")
                {
                    let errors: String = stderr_of(&mut child);
                    panic!("the service ended with {status} before answering: {errors}");
                }
                // What:     `started.elapsed()` is the time since the startup wait began,
                //           and `>=` compares it with `ANSWER_TIMEOUT`.
                // Why:      A service that never answers must fail the test instead of waiting forever.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (performance.now() - started >= ANSWER_TIMEOUT) { ... }
                // ```
                if started.elapsed() >= ANSWER_TIMEOUT {
                    let errors: String = stop_and_errors_of(&mut child);
                    panic!(
                        "the service did not answer within {ANSWER_TIMEOUT:?}: {error}; stderr: {errors}"
                    );
                }
                // What:     `thread::sleep(RETRY_PAUSE)` pauses this test thread before the next try.
                // Why:      The service needs a moment to create its pipe.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await sleep(RETRY_PAUSE);
                // ```
                thread::sleep(RETRY_PAUSE);
            }
        }
    }
    // What:     `HANDLE(child.as_raw_handle() as *mut c_void)` wraps the child's raw handle number
    //           in the type `QueryProcessCycleTime` takes without taking ownership of the handle.
    // Why:      The standard library keeps the handle open until `child` is dropped after this turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = child.processHandle;
    // ```
    let process: HANDLE = HANDLE(child.as_raw_handle() as *mut c_void);
    // What:     `let mut cycles: u64 = 0;` starts a zero processor cycle count, `u64` being the unsigned 64-bit number
    //           (siblings: `u32`, `i32`) that holds a cycle count, and `mut` lets the call write into it.
    // Why:      `QueryProcessCycleTime` writes the cycle count through a pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cycles = 0;
    // ```
    let mut cycles: u64 = 0;
    // What:     `QueryProcessCycleTime(process, &mut cycles)` asks Windows for the cycles the service used so far.
    //           `unsafe` marks the call that writes through the pointer.
    // Why:      Windows counts both kernel and user work in these processor cycles at a finer grain than its 15.625 ms ticks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cyclesResult = queryProcessCycleTime(handle, cycles);
    // ```
    let cycles_result = unsafe { QueryProcessCycleTime(process, &mut cycles) };
    // What:     `child.kill()` stops the service after the cycles were read.
    // Why:      No service process may stay running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.kill();
    // ```
    let _ = child.kill();
    // What:     `child.wait()` waits until the stopped service is reaped.
    //           `.expect(...)` ends the test if waiting fails.
    // Why:      A killed process is gone only once it was waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitForExit(child);
    // ```
    child
        .wait()
        .expect("reap the service whose processor cycles are timed");
    // What:     `.expect(...)` takes the cycle count out of the earlier call's `Result`,
    //           or ends the test with its message.
    // Why:      Without the cycle count the turn says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cyclesResult.expect('read the processor cycles of the service');
    // ```
    cycles_result.expect("read the processor cycles of the service");
    // What:     `Duration::from_nanos(cycles)` stores the cycle count in the shared comparison's duration value,
    //           one cycle in one nanosecond, and the tail expression returns it.
    // Why:      The comparison reads only ratios and spreads, which are the same in cycles and in scaled durations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return cycles;
    // ```
    return Duration::from_nanos(cycles);
}

/// What:
///     `processor_cycles_of_an_empty_program` starts the built empty Rust program,
///     waits for it to end,
///     and answers the processor cycles Windows reports for it.
/// Why:
///     The control is that program starting and ending with nothing in between,
///     and its cycles are read from its child handle after it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorCyclesOfAnEmptyProgram(): number
/// ```
fn processor_cycles_of_an_empty_program(empty_program: &Path) -> Duration {
    // What:     `Command::new(program)` begins the description of the program to start.
    // Why:      The control is built beside the service with the same toolchain and profile.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(builtEmptyProgram);
    // ```
    let mut command: Command = Command::new(empty_program);
    // What:     `.stdin`, `.stdout` and `.stderr` connect its streams to nothing.
    // Why:      Nobody answers it and its output is not read while timing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdin('ignore').stdout('ignore').stderr('ignore');
    // ```
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // What:     `creation_flags` passes Windows the `CREATE_NO_WINDOW` bit.
    // Why:      It starts the same way as the service and pays only a Rust program's start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.options.windowsHide = true;
    // ```
    command.creation_flags(CREATE_NO_WINDOW.0);
    // What:     `.spawn()` starts the empty program and `.expect(...)` unwraps its handle.
    // Why:      The handle stays open after `wait` until the value is dropped,
    //           which is when the processor cycles are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(...);
    // ```
    let mut child: Child = command
        .spawn()
        .expect("start the empty program whose processor cycles are timed");
    // What:     `.wait()` waits for the empty program to end and reaps it.
    // Why:      No child is left behind, and its final processor cycles are available on its still-open handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await waitForExit(child);
    // ```
    let status: ExitStatus = child
        .wait()
        .expect("wait for the empty program whose processor cycles are timed");
    // What:     `assert!` ends the test when the condition is false and shows the text after it.
    // Why:      A program that failed at once would look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!status.success) throw new Error(`empty program ended with ${status}`);
    // ```
    assert!(status.success(), "empty program ended with {status}");
    // What:     `HANDLE(child.as_raw_handle() as *mut c_void)` wraps the child's raw handle number
    //           in the type `QueryProcessCycleTime` takes without taking ownership.
    // Why:      The standard library keeps the handle open until `child` is dropped after this turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = child.processHandle;
    // ```
    let process: HANDLE = HANDLE(child.as_raw_handle() as *mut c_void);
    // What:     `let mut cycles: u64 = 0;` starts the cycle count zero,
    //           and `mut` lets `QueryProcessCycleTime` write into it.
    // Why:      `u64` holds a full processor cycle count on 64-bit Windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cycles = 0;
    // ```
    let mut cycles: u64 = 0;
    // What:     `QueryProcessCycleTime(process, &mut cycles)` asks Windows for the cycles the ended program used.
    // Why:      Windows counts both kernel and user work in these processor cycles at a finer grain than its 15.625 ms ticks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // queryProcessCycleTime(handle, cycles);
    // ```
    unsafe { QueryProcessCycleTime(process, &mut cycles) }
        .expect("read the processor cycles of the ended program");
    // What:     `Duration::from_nanos(cycles)` stores the cycle count in the shared comparison's duration value,
    //           one cycle in one nanosecond, and the tail expression returns it.
    // Why:      Both sides are scaled alike, so the ratio is the ratio of processor cycles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return cycles;
    // ```
    return Duration::from_nanos(cycles);
}

/// What:
///     The two sides that take turns:
///     the built `wfwc-svc` service started with `run` and the built empty Rust program.
/// Why:
///     Both come from this package,
///     so Cargo builds them with one toolchain and one profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceAndAnEmptyProgram = { serviceProgram: string; emptyProgram: string };
/// ```
struct ServiceAndAnEmptyProgram {
    /// The copied service program the subject turns start.
    service_program: PathBuf,
    /// The copied empty program the control turns start.
    empty_program: PathBuf,
}

/// What:
///     `impl TimeASide for ServiceAndAnEmptyProgram` gives the comparison the method it asks for.
/// Why:
///     A subject turn starts the service until it answers,
///     and a control turn starts the empty program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ServiceAndAnEmptyProgram implements TimeASide { time(side: 'subject' | 'control'): number }
/// ```
impl TimeASide for ServiceAndAnEmptyProgram {
    /// What:
    ///     Times one turn of the side:
    ///     the service's start until its first answer for the subject,
    ///     the empty program for the control.
    /// Why:
    ///     The shared comparison calls this for each arm in its turn order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): number
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `side == Side::Subject` asks whether this turn is the program under test.
        // Why:      The subject starts the service and the control starts the empty program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (side === 'subject') { ... }
        // ```
        if side == Side::Subject {
            return processor_cycles_until_the_service_answers(self.service_program.as_path());
        }
        return processor_cycles_of_an_empty_program(self.empty_program.as_path());
    }
}

/// What:
///     `#[test]` registers the function as a test case.
/// Why:
///     The test fails when a service answer uses more than its bound of the empty program's processor cycles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a service answer costs little beside an empty Rust program', () => { ... });
/// ```
#[test]
fn a_service_answer_costs_little_beside_an_empty_rust_program() {
    // What:     `SafeProgramFolder::new()` creates the trusted folder and copies both built programs into it.
    //           Its value lives until the test ends and removes the folder on drop.
    // Why:      The service refuses the checkout folder on `D:\`,
    //           and no copied program or folder may be left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const safeFolder = SafeProgramFolder.new();
    // ```
    let safe_folder: SafeProgramFolder = SafeProgramFolder::new();
    // What:     `ServiceAndAnEmptyProgram` makes the value the comparison asks for turns.
    //           `mut` lets the comparison time through it.
    // Why:      The shared comparison needs a value it can ask for each arm's turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = new ServiceAndAnEmptyProgram(safeFolder.serviceProgram, safeFolder.emptyProgram);
    // ```
    let mut programs: ServiceAndAnEmptyProgram = ServiceAndAnEmptyProgram {
        service_program: safe_folder.service_program.clone(),
        empty_program: safe_folder.empty_program.clone(),
    };
    // What:     `compare_two_programs` runs the subject once and the control twice each round,
    //           takes more rounds while the verdict is not `Within`,
    //           and answers the judgement.
    // Why:      Its report carries every counted turn, the ratio and the control's spread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const judged = compareTwoPrograms(programs, rounds, bounds);
    // ```
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_OF_AN_EMPTY_PROGRAM,
            most_control_spread: MOST_SPREAD_OF_THE_EMPTY_PROGRAM,
        },
    );
    // What:     `.expect_within` prints the report line and stops the test unless the verdict is `Within`,
    //           and also stops it when the run says nothing because the control differed from itself.
    // Why:      A pass leaves every counted turn in the log, so the bound can be set again from those lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // judged.expectWithin('SPEED wfwc-svc | first ReadState answer after start against an empty Rust program | processor cycles');
    // ```
    judged.expect_within(
        "SPEED wfwc-svc | first ReadState answer after start against an empty Rust program | processor cycles",
    );
}
