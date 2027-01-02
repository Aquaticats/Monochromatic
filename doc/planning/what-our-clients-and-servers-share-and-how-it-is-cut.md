# What our clients and servers share and how it is cut

Unapproved and non-final;
written by Claude on 2027-01-01T21:24:04-05:00;
the connection library and both halves of `server-life` (`connect_or_start` and `serve_until_end`) are written and their controls stand;
the idle end wait is not built here yet.

`doc/decision/mvm-has-one-server-for-each-account-like-bazel.md:30-44` puts shared code in libraries;
`:48-77` settles one program per side,
a manager-free client start,
a three-hour idle end,
giving way to another build and both peer checks.
`doc/planning/mvm-client-and-server.md:10-26,58-80` fixes one command's path and the order below.
Paths:
`R` = `package/git-policy/cli/src/`;
`W` = `R/what_the_wrapper_and_the_commit_helper_say_to_each_other/`;
`F` = `W/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/`;
`S` = `W/reaching_the_service_of_a_worktree/`;
`A` = `R/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/`;
`T` = `R/the_background_commit_helper/`;
`B` = `T/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/`;
`E` = `package/file-enforcer/core-rust/src/`;
`Q` = `package/file-enforcer/cli/src/`;
`C` = `package/secret-store/cli/src/`;
`D` = `package/browser-selector/desktop-app/src/`;
`K` = `package/browser-selector/shared-by-client-and-server/src/`;
`H` = `package/starting-and-watching-programs/core-rust/src/`;
`G` = `H/starting_a_background_server_apart_from_the_command_that_needs_it/`;
`V` = `package/mvm/cli/src/`.

## Connection

`package/connection-between-a-client-and-its-server/core-rust`:
account address,
bounded connect,
one-binder listener,
peer checks,
length-prefixed fields and Unix passed files.

```rust monochromatic-lint-skip-rustdoc
// package/connection-between-a-client-and-its-server/core-rust/src/connection.rs, lib.rs and messages.rs
pub struct Address(/* private */);
pub fn address_for(program_name: &str, folder: &Path) -> io::Result<Address>;
pub fn address_of_this_login(program_name: &str) -> io::Result<Address>;
pub fn runtime_folder() -> io::Result<PathBuf>;
pub struct Connection(/* private */);
pub fn connect(address: &Address, within: Duration) -> io::Result<Connection>;
pub struct Listener(/* private */);
pub fn listen(address: &Address) -> io::Result<Option<Listener>>;
pub struct Stop(/* private */);
impl Listener { pub fn stop_handle(&self) -> Stop; pub fn serve(self, most_handlers: usize, handle: impl Fn(Connection) + Send + Sync + 'static) -> io::Result<()>; }
impl Stop { pub fn stop_and_wait(&self); }
impl Connection {
    pub fn try_clone(&self) -> io::Result<Connection>;
    pub fn finish(&self);
    pub fn process_of_the_other_end(&self) -> io::Result<i32>;
    pub fn has_left(&self) -> io::Result<bool>;
    pub fn set_read_limit(&self, limit: Duration) -> io::Result<()>;
    #[cfg(unix)]
    pub fn send_open_files(&self, files: &[BorrowedFd<'_>]) -> io::Result<()>;
    #[cfg(unix)]
    pub fn receive_open_files(&self) -> io::Result<Vec<OwnedFd>>;
}
pub fn write_message(writer: &mut impl Write, fields: &[&[u8]]) -> io::Result<()>;
pub fn read_message(reader: &mut impl Read) -> io::Result<Option<Vec<Vec<u8>>>>;
```

The address is built from the program's name and the account's folder:
an abstract name on Linux,
and a socket file in the private folder on macOS,
replaced under a kernel lock when its owner died.
There is no `Peer` record and no `peer` call:
`connect` and `serve` check the other side's user themselves,
and the server answers every accepted connection with one field,
`served`,
`full` or `ending`.
`connect` waits within its caller's bound for that answer and returns a connection only for `served`;
a full server gives `WouldBlock`,
an ending or refused one gives `ConnectionRefused`,
and a silent one gives `TimedOut`.
`read_message` has no byte argument:
it bounds bytes and fields itself.
The listener takes a maximum handler count,
reserves one descriptor for an accept that finds none left,
retries accept errors,
and closes its socket before waiting for its running handlers.
`send_open_files` and `receive_open_files` pass descriptors on Unix;
Windows has nothing built yet and every call answers that it is not built (`core-rust/README.md:24-25`).
The library knows no program/repository/browser/machine/profile/secret/unit word.

## Life of a server

`package/server-life/core-rust`:
found/started,
one starter,
ready on answer,
idle end,
giving way while work finishes,
server lost mid-request.

```rust monochromatic-lint-skip-rustdoc
// package/server-life/core-rust/src/lib.rs and connecting_to_or_starting_the_server/
pub struct BackgroundServer { pub program: PathBuf, pub arguments: Vec<OsString>, pub log: PathBuf, pub manager: Option<PathBuf> }
pub trait ServerTheCallerKnows { fn answers(&self) -> bool; fn end_the_server_that_never_answered(&self); }
pub enum HowTheWaitEnded { Answered, ServerEnded, TimeRanOut }
pub struct Build { pub protocol: u32, pub identity: Vec<u8> }
pub struct ServerSettings { pub idle: Duration, pub build: Build }
pub trait WorkInFlight { fn is_running(&self) -> bool; }
pub enum ServerEnd { Idle, GaveWay, AskedToStop }
pub fn manager_of_this_session(named: Option<&Path>, runtime: &Path, bus: Option<&str>) -> Option<PathBuf>;
pub fn start_as_a_process_of_its_own(server: &BackgroundServer) -> io::Result<Option<i32>>;
pub fn start_and_wait_until_it_answers(server: &BackgroundServer, wait: Duration, caller: &dyn ServerTheCallerKnows) -> io::Result<HowTheWaitEnded>;
pub fn connect_or_start(address: &Address, server: &BackgroundServer, build: &Build, wait: Duration) -> io::Result<Connection>;
pub struct RunningServer(/* private */);
impl RunningServer { pub fn give_way(&self); pub fn stop(&self); }
pub fn serve_until_end(listener: Listener, settings: ServerSettings, work: &dyn WorkInFlight, handle: impl Fn(Connection, &RunningServer) + Send + Sync + 'static) -> io::Result<ServerEnd>;
```

`connect_or_start` stands in `connecting_to_or_starting_the_server/` today,
`Build` and its codecs stand in `the_build_a_client_and_a_server_compare/`,
and `serve_until_end` stands in `serving_the_listener_until_the_server_ends/`.
The call connects bounded through the connection library,
which checks the peer user,
sends `Build` as the first message and reads the server's one-message answer within the caller's bound.
It waits out a full server and another build's giving-way answer,
takes one starter claim on a kernel lock on a file beside the server's log,
lets the other callers wait for the server the holder starts,
and tries the manager then a plain start and waits on answer,
with its message naming the log when a start ended or never answered within the bound.
A server of another build closes its listener,
answers that it has another build and finishes its running work while the client waits for and starts the new one;
a server that is just ending has its door closed and is not taken for a running one.
On Windows the call answers as the connection library does today.
`serve_until_end` runs the caller's handler on each connection's own thread,
counts a client as taken while the handler runs,
and shares the one `Build` and its codecs with `connect_or_start`;
a lost server gives `ServerLost` and only the caller decides by request id whether to resend.
Today:
`G/` has start/manager/wait (:236,246,447,693,298) with `PROBE_WAIT` (:201)/`SCOPE_START_EXTRA` (:227)/`PLAIN_STARTS_PER_CALL` (:186);
Browser (`D/picker_client_server_program_on_linux.rs:415,473`) has idle (`D/picker_server.rs:311,548`) and other-build stop (`D/picker_server_conversations.rs:323`);
Git (`A/service_server_start_by_the_wrapper.rs:134,195`) has idle (`B/service_server_batch_and_idle_limits.rs:78,99`) and shutdown (`B/service_server_shutdown_after_a_stop.rs:120`);
File Enforcer locks (`E/launch.rs:187`);
Secret uses systemd (`C/being_the_service/from_start_to_end.rs:506`).
Better:
Browser binds first;
Git bounds probe/start/greeting and names cut work;
File Enforcer elects one starter;
Secret counts connections/terminals as use.
Failures:
binding gives one binder (`K/connection_between_client_and_server_on_linux.rs:728`) while unclaimed takeover gave two services (`F/service_server_socket_binding.rs:167`);
listening proves only bind (`doc/troubleshooting/git-policy-cli-a-process-limit-fault-control-met-a-service-that-had-only-listened.md:70`);
`PROBE_WAIT` follows a 139,770 ms reload (`G/server_start_through_the_service_manager.rs:180-201`) and `MIDDLE_PROCESS_WAIT`/`START_WAIT`/`SERVER_WAIT` bound starts (`G/server_start_as_a_process_of_its_own.rs:168`/`S/service_client_listen_and_ask_to_retire.rs:47`/`D/picker_client_server_program_on_linux.rs:231`);
plain server stays in command cgroup and oomd reaps scopes (`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md:1`/`doc/troubleshooting/systemd-oomd-kills-a-whole-unit-that-swaps-past-its-memory-cap.md:1`) while manager gives own (`G/server_start_through_the_service_manager.rs:354`);
Git retires an older build (`S/service_client_listen_and_ask_to_retire.rs:566`) and unchanged protocol number once mixed messages (`doc/troubleshooting/git-policy-cli-a-new-build-and-a-running-service-share-one-protocol-number.md:1`) and first commit after upgrade failed (`doc/troubleshooting/git-wrapper-commit-after-replacing-the-service.md:1`) and shutdown names cut work (`B/service_server_shutdown_after_a_stop.rs:120`) and Browser answers another build (`D/picker_server_conversations.rs:323`);
Git replays by request id (`doc/planning/cli-git-resident-service.md:232-296`) and gone client's commit unmade while batch lands (`T/landing_commits/service_land_client_gone_tests.rs:167,270`) and File Enforcer reports unknown (`E/client.rs:300`) and Browser retries/checks `has_left` (`D/picker_server_conversations.rs:354`) and Mvm puts a run on the server (`doc/decision/mvm-has-one-server-for-each-account-like-bazel.md:50-58`).

## One command on a server

`package/command-on-a-server/core-rust`:
words/environment/working folder/streams/terminal size/Ctrl-C/exit status with the same call local.

```rust monochromatic-lint-skip-rustdoc
// package/command-on-a-server/core-rust/src/lib.rs
pub struct TerminalSize { pub columns: u16, pub rows: u16 }
pub struct Command { pub words: Vec<OsString>, pub environment: Vec<(OsString, OsString)>, pub working_folder: PathBuf, pub terminal_size: Option<TerminalSize> }
pub struct PassedStreams { pub input: OwnedFd, pub output: OwnedFd, pub error: OwnedFd }
pub enum Streams { Inherit, #[cfg(unix)] Passed(PassedStreams), Pumped }
pub enum CommandEnd { Exited(i32), Signalled(i32), ServerLost }
pub fn run_locally(command: &Command, streams: Streams, stop: &dyn Fn() -> bool) -> io::Result<CommandEnd>;
pub fn send_command(connection: &mut Connection, command: &Command, streams: Streams) -> io::Result<CommandHandle>;
pub struct CommandHandle(/* private */);
impl CommandHandle { pub fn end(&mut self, signal: i32) -> io::Result<()>; pub fn wait(self) -> io::Result<CommandEnd>; }
```

The library reads no environment;
Unix uses `Passed`,
Windows `Pumped`,
local `Inherit`;
`end` asks the server to signal the child;
`terminal_size` applies to a terminal output.
Today:
Mvm (`package/mvm/cli-rust/src/starting_programs_and_ssh/running_a_program_with_a_deadline.rs:342`) starts children and `package/mvm/cli-rust/Cargo.toml:36` has `terminal_size`;
Starting and watching passes signals (`H/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child.rs:338`) and keeps output (`H/a_start_that_is_tried_again_and_output_that_outlives_the_command/output_capture.rs:60`);
Browser names a program for the client (`D/picker_client_conversation.rs:294`);
Git's service runs Git children (`T/landing_commits/service_land_git_steps_and_import_stream.rs:51`);
Better:
Mvm passes environment/streams and Starting and watching relays signals/keeps output;
Browser leaves the browser with the client and Git sets per-child env;
nobody sends this shape over a connection yet (`doc/planning/mvm-client-and-server.md:13-23`) and Node cannot pass descriptors (`doc/troubleshooting/node-cannot-pass-on-a-calls-bytes-or-descriptors.md:1`);
the library knows no command/shell/Git/mvm/machine/provider.

## Work while nobody looks

`package/work-while-nobody-looks/core-rust`:
run on server,
output in a file under a caller's bound,
later client reads from the start.

```rust monochromatic-lint-skip-rustdoc
// package/work-while-nobody-looks/core-rust/src/lib.rs
pub struct RunId(/* private */);
pub struct RunReading { pub bytes: Vec<u8>, pub next: u64, pub skipped: u64, pub end: Option<CommandEnd> }
pub fn start_kept_run(folder: &Path, command: &Command, output_bound: usize) -> io::Result<RunId>;
pub fn follow_kept_run(folder: &Path, run: &RunId, from: u64) -> io::Result<RunReading>;
pub fn end_kept_run(folder: &Path, run: &RunId, signal: i32) -> io::Result<()>;
pub fn list_kept_runs(folder: &Path) -> io::Result<Vec<RunId>>;
```

A record holds id/state/end;
output keeps beginning and latest within `output_bound`;
`skipped` states the omitted middle;
a client leaving closes only its connection and the next server reads the record.
Today:
Starting and watching captures output in anonymous files with `STEP_OUTPUT_LIMIT` (`H/a_start_that_is_tried_again_and_output_that_outlives_the_command/output_capture.rs:57,191`);
Git rotates its log at `ROTATE_AT_BYTES`/`LOG_HISTORY_BYTES` (`R/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/log_lines_appended_without_a_lock.rs:57`) and bounds sync by open files (`W/making_a_commits_records_reach_the_disk_in_the_background/service_durable_the_background_sync_thread.rs:97`);
Mvm quotes `QUOTED_END_CHARACTERS` (`V/backend/command-output-excerpt.ts:13,31`) and loses output/status when client is gone (`V/backend/run-commit/machine-gone.ts:116`/`V/backend/beam/machine-after-client-gone.ts:170`) while its decision wants server keeping (`doc/decision/mvm-has-one-server-for-each-account-like-bazel.md:50-55`);
Browser logs unbounded (`D/picker_client_server_program_on_linux.rs:287-309`);
File Enforcer's watch has no replay log (`package/file-enforcer/core-rust/README.md:354`);
Better:
Git bounds its log/queue and Starting and watching bounds output snapshots;
Browser logs unbounded and Mvm keeps no output after its client;
the library knows no run name/machine/Git/mvm.

## Crates and threads

No new dependency:
`rustix` (`rust-catalog.toml:136`) has `sendmsg`/`recvmsg` with `ScmRights` (`rustix-1.1.7/src/net/send_recv/msg.rs:146,726,803`) and `socket_peercred`;
macOS uses `libc::getpeereid` (`rust-catalog.toml:103`);
Windows uses `windows` DACL (`package/opened-files/core-rust/src/windows/server.rs:339`);
`terminal_size` is in `rust-catalog.toml:173`.
Connection/server life use blocking `std::io` and threads while Git/Secret/Mvm keep Tokio for blocking jobs;
Browser's client loads only the C library (`package/browser-selector/desktop-app/README.md:286`).

## What each program keeps

- Mvm keeps machines/providers/prices/names/sign-ins/listings/run records/tunnels/sweeps/bakes (`doc/planning/mvm-client-and-server.md:33-52`).
- Browser keeps browser/profile discovery/Slint window/focus permission/held pages/build identity (`package/browser-selector/desktop-app/README.md`).
- Git keeps worktree identity/commit replies/landing/journal/refs/after-commit work/unit names/program link/worktree note (`T/mod.rs`).
- Secret keeps keys/secrets/rules/certificates/stand-ins/group policy (`C/being_the_service/answers.rs:311`) and unit/key handover (`C/installing/texts/service.unit:18-25`).
- File Enforcer keeps rules/config/watch/login unit (`Q/watch_service.rs:297`/`Q/watch_service_unit.rs:57`);
  `watch_service*.rs` is a login unit not a client/server.
- Starting and watching keeps process watching/signals/facts;
  its background-server folder moves into server life with Browser/Git imports.

## Order the programs move

1. Land connection and cut Browser's shared crate onto it;
   the other author cuts connection now with the differences above;
   Browser's start/idle end/other-build stop then move onto server life.
2. Move File Enforcer's core server/client onto connection and server life while `watch_service*.rs` stays.
3. Move Git's start onto server life and its socket/peer check/frame/retire onto connection/server life while protocol/landing stay in Git.
4. Move Secret's peer check/framing/idle end onto the libraries while systemd activation/key handover stay until it chooses client-start (`doc/decision/secret-store-first-version.md:38-43`).
5. Mvm follows `doc/planning/mvm-client-and-server.md:76-93`:
   caller arguments then server/`shutdown`/`list` then kept connections/listings then `exec`/`create`/`destroy` then `run-commit`/`attach` with command/kept-work packages then tunnels/cleanups/bakes then MCP server as client.

macOS/Windows peer identity/pipes/passed files are named from existing crates and Browser's README;
none was built or run here,
and this page is unapproved and non-final.
