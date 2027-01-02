# Which servers of ours can stop taking connections

Written 2027-01-01T23:29:11-05:00 by Claude.
Mended 2027-01-02T01:40:00-05:00 by Claude.
Unapproved and non-final;
the owner has accepted none of it.
What is done:
this page names every program of this repository that runs on and listens,
and says for each of the owner's states what a client meets today,
beside the line of code that decides it.
What is checked:
every claim rests on the source line named beside it;
no server was started,
no test was run,
and nothing outside this page was changed.
What is open:
the D-Bus services need a form of the shared check,
and Windows and macOS were read from source and not run.

The owner said on 2027-01-01:
"Use tests or something to ensure it can't get into that state ever.
In fact,
apply this to every service."
The state is a server whose door is open and who takes nobody.
The states are:

- all the work the server does at once is stuck;
- more clients than it can serve have connected and say nothing,
  or stop in the middle of a message;
- it has no open file left;
- the system gives it no further thread;
- it has just started,
  and is not ready for work yet;
- it is ending,
  and still waits for work it began.

Found by searching `package/` for `UnixListener`,
`TcpListener`,
`ConnectNamedPipe`,
`.accept()`,
`.incoming()`,
`createServer`,
`.listen(`,
`LISTEN_FDS`,
`serve_at` and `request_name_with_flags`.
Each section names its package folder;
source lines in that section are the file names under that folder.
Left out because only tests or probes start them:
`package/imitated-storage/core/src/block-server.ts`,
`package/compose-from-slint/cli.conformance/src/slint_mcp.ts`,
`package/config/pnpr/src/pnpr-step-fixture.ts`,
`package/monorepo-task/core-exec/src/playwright-image-start-check-inside-the-image.ts`,
`package/gradle/switch-library-sites/src/stand-in-library-sites.ts`,
`package/ssg/aquati.cat/sweep/serve-a-built-tree-with-caddy.ts`,
`package/agent-wall/cli/hosts/{claude,codex,pi}/test.ts`,
`package/agent-wall/cli/hosts/agy/local-gemini-responses.ts`,
`package/browserslist/core-rust/src/fake_registry.rs`,
`package/git-policy/cli.bench/src/bin/measure_git_stand_in.rs`,
`package/git-policy/cli/src/reviewing_landed_commits_against_standards/standards_review_mock.rs`,
`package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/smart_http_support.rs`,
`package/git-policy/cli.e2e/src/bin/concurrent_service_test_helper.rs`,
`package/git-policy/cli.e2e/src/bin/concurrent_leftovers_connection_probe.rs`,
`package/mvm/cli/src/backend/*/fixture.*.ts`,
`package/nested-wayland-session/cli/src/bin/notification_recorder.rs`,
`package/desktop-notification/core-rust/src/linux/recording_server.rs`,
`package/desktop-notification/core-rust/src/linux/recording_job_server.rs`,
`package/desktop-notification/c-library/examples/recording_notification_service.rs`,
`package/pi-shared/subagent-driver/src/socket-binding-for-tests.ts`,
`package/pi-shared/subagent-driver/src/flex-floor-endpoint-standing-in-fixture.ts`,
`package/pi-shared/subagent-driver/src/socket-under-the-temporary-folder-of-a-run.ts`,
`package/ide/app/bin/inspect-language-confinement.environment.ts`,
`package/wg/cli-quicker/src/tunnel-traffic-block-guest.ts`,
`package/music-player/design/design-page-headless-sweep.ts`,
`package/music-player/readme-gallery/src/android/avd.ts`,
the stand-in servers under `asset/readme/` and `sweep/`,
and the listeners inside test files themselves.

The shared library the decision names,
`package/connection-between-a-client-and-its-server`,
now holds these states.
Its `serve` takes the number of handlers first,
greets every accepted client `served` or refuses it `full` or `ending`,
retries a failed accept with a reserved descriptor for `EMFILE` and `ENFILE`,
and runs each handler on a thread of its own
(`core-rust/src/connection_listener_on_unix.rs:521-683`).
Its `connect` reads that greeting within the caller's bound
(`core-rust/src/connection_on_unix.rs:531-615`).
Its README still says Windows has nothing yet (`core-rust/README.md:24-25`).
The shared check is `package/test-harness/a-server-always-takes-connections-rust`,
and the tests of `package/server-life/core-rust` run it against a small server built on
`serve_until_end` in `tests/a_server_built_on_serve_until_end_takes_connections.rs`.
Both halves of `package/server-life/core-rust` share one `Build` and its codecs in
`src/the_build_a_client_and_a_server_compare/`,
and a server built on `serve_until_end` runs the caller's handler on each connection's own thread,
so a long handler holds up no other client.
The controls with both halves together are in `tests/how_connect_or_start_and_serve_until_end_work_together.rs`.
For the Windows listeners a Windows side of the library is still needed.
The repository linter's `rust/only-the-library-takes-connections` rule
reports every listener outside tests that bypasses this library.
The root `monochromatic-lint.config.jsonc` does not name it yet,
because the installed linter refuses a rule it does not know.
Once it does,
its `allow` list holds the servers that still listen by themselves,
one reason each,
and an entry is a finding when the run read every Rust file below its path and matched no listener,
or when its path does not exist.

## Package states

None of the packages named here is quiet,
paused or deprecated.
No README of theirs carries such a note,
and none lies under `package-paused/` or `package-deprecated/`.
Each section therefore says **active**.

## `secret` service

Package:
`package/secret-store/cli`,
binary `secret`.
It takes its sockets from systemd (`src/being_the_service/from_start_to_end.rs:501-524`):
a Unix socket for the command,
a TCP socket for programs,
a UDP socket for HTTP/3,
and a Unix socket for SSH (`src/installing/texts/door.unit:7-10`).
Users:
the `secret` command and programs run through its shell,
`run` and containers
(`package/secret-store/cli/README.md:1-6`).
Package state:
active (`package/secret-store/cli/README.md:1-6`).

- All work stuck:
  the doors are served by one task of the multi-thread runtime
  (`src/being_the_service/from_start_to_end.rs:394-401`,
  `:439-455`);
  with its workers stuck nothing accepts,
  so clients wait in the systemd-held sockets and hear nothing,
  and no code of ours sends a greeting (`src/being_the_service/answering_the_command.rs:189-226`).
  A question whose disk work is held waits in `spawn_blocking` (`src/being_the_service/answering_the_command.rs:275`)
  with nothing written until the answer exists.
- Silent or partial clients:
  every door now waits for a request at most `WAITING_LIMIT` (10 s,
  `src/passing_requests_on/how_busy_it_is.rs:52-64`),
  the same bound that the container door already uses
  (`src/starting_programs/limits_of_the_door.rs` re-exports it).
  A question waits within `WAITING_LIMIT`
  (`src/being_the_service/answering_the_command.rs:171-198`),
  then the client reads one `Refused` line and the connection closes;
  a refusal during a failed start is bounded alike (`:227-246`),
  and the question task drops `Work` when it returns (`:142-150`).
  A program that stops in the middle of its first head
  gets an HTTP `408 Request Timeout` line and a closed connection after `WAITING_LIMIT`
  (`answer_connection` in `src/passing_requests_on/the_go_between.rs`,
  `answer_too_slow` in `src/passing_requests_on/first_request_within_a_bound.rs`).
  A program that says nothing before or between its requests keeps its connection:
  an answer nobody asked for would be read as the answer to its next request.
  An SSH message that has begun must be whole within `WAITING_LIMIT`,
  or its program gets the agent's `SSH_AGENT_FAILURE` message and a closed connection
  (`answer_all` in `src/signing_in_with_ssh/the_agent.rs`).
  Between two messages there is no bound:
  a program keeps its connection to the agent open and may sign much later.
  HTTP/3 still waits for a QUIC handshake with no timeout of ours
  (`src/passing_requests_on/http3_connections.rs:401`).
  A person who types a passphrase does not wait over any of these connections:
  SSH keys with a passphrase are refused,
  not prompted for
  (`src/signing_in_with_ssh/keys_for_ssh.rs:187-190`).
- No open file left:
  one accepting task takes all three doors
  (`src/being_the_service/taking_connections_at_each_door.rs:215-263`)
  and keeps one open file in reserve through `package/open-file-kept-in-reserve/core-rust`
  (`src/being_the_service/from_start_to_end.rs:412`).
  On `EMFILE` or `ENFILE` it gives the reserve up,
  accepts one client,
  reads a program's request for at most `REFUSED_REQUEST_LIMIT` before writing its refusal
  (`src/passing_requests_on/the_go_between.rs:342-394`),
  writes one refusal in that door's words
  (JSON `Refused`,
  HTTP `503 Service Unavailable`,
  SSH `SSH_AGENT_FAILURE`),
  and turns the accepted connection's own number into the next reserve with `dup2` of the file that always stands open,
  so the number never stands free for another thread's open
  (`src/being_the_service/taking_connections_at_each_door.rs:327-448`,
  `package/open-file-kept-in-reserve/core-rust/src/lib.rs:256-344`).
  When another open took the freed number before the accept,
  the service wins the reserve back by ending the connection that has not sent a byte longest
  and telling it why,
  waiting for its file to close and never waiting for a client to leave
  (`src/passing_requests_on/connections_waiting_for_their_first_byte.rs:411-468`,
  `src/being_the_service/taking_connections_at_each_door.rs:280-323`,
  `src/passing_requests_on/how_busy_it_is.rs:196-224`).
  Other accept errors log a line and sleep 100 ms before asking again
  (`src/being_the_service/taking_connections_at_each_door.rs:527-530`).
  The control that makes the race happen on purpose is `package/open-file-kept-in-reserve/core-rust/src/lib_tests.rs`
  (`a_new_client_is_answered_and_the_reserve_survives_when_another_open_takes_the_freed_number`),
  red with the close,
  accept,
  close,
  open-again sequence and green with the kept number.
- No further thread:
  the runtime build returns its refusal,
  so the service ends before taking a door
  (`src/being_the_service/from_start_to_end.rs:382-386`).
  A refused blocking thread in `spawn_blocking` is Tokio's panic,
  with no handler in our code (`src/being_the_service/answering_the_command.rs:202-203`,
  `src/signing_in_with_ssh/the_agent.rs:205-207`).
- Just started:
  systemd starts the service on the first connection,
  and `gather` reads the key,
  secrets and certificates before any door is selected on
  (`src/being_the_service/from_start_to_end.rs:400-415`).
  The first client therefore waits with no byte written;
  the file's own comment says "Whoever asks early waits a moment"
  (`src/being_the_service/from_start_to_end.rs:392-393`).
  The protocol cannot carry an interim "being made ready" line to an older command:
  the command reads one answer line (`src/speaking_with_the_service/one_message_at_a_time.rs:176-189`),
  and both `Question` and `Answer` deny unknown fields
  (`src/speaking_with_the_service/questions_and_answers.rs:107`,
  `:190`),
  so an unknown intermediate line becomes the "if secret was just updated" error
  (`src/speaking_with_the_service/one_message_at_a_time.rs:136-147`).
  What would be needed is a version or capability handshake accepted by both older sides,
  or a separate readiness question,
  before an interim line is sent;
  this is left unchanged.
- Ending while waiting:
  the service ends only when `Work::nothing_for` finds no open connection
  (`src/being_the_service/from_start_to_end.rs:429`,
  `src/passing_requests_on/how_busy_it_is.rs:127-161`),
  while the door task is still accepting.
  A command that connects and says nothing,
  and every client that stops in the middle of a message,
  hears one line within `WAITING_LIMIT`
  and drops its work (`src/being_the_service/answering_the_command.rs:147`,
  `src/passing_requests_on/the_go_between.rs:237`,
  `src/signing_in_with_ssh/the_agent.rs:135`).
  When `gather` fails,
  `explain_for_a_moment` answers the command door for 2 s and drops programs and SSH without a byte
  (`src/being_the_service/from_start_to_end.rs:458-489`).
- What remains:
  move the accepting task and its bounded connection reads onto the shared library's own check once it is on main;
  the just-started state above still needs the protocol handshake it describes,
  and HTTP/3 still has no wait bound of ours.

## `secret open-the-door`

Package:
`package/secret-store/cli`,
the hidden `open-the-door` hook of the same binary
(`src/doing_what_is_asked/what_can_be_typed_on_the_command_line.rs:255`).
Podman runs it before a container;
it starts a helper inside the container's network that binds the door on `127.0.0.1`
(`src/starting_programs/a_door_into_a_containers_network.rs:608-615`,
`src/starting_programs/a_process_in_the_containers_network.rs:194-224`,
`:311-324`),
and the helper on this side accepts on the handed-over socket
(`src/starting_programs/a_door_into_a_containers_network.rs:660-709`).
Users:
programs in a container that Podman starts through the hook.
Package state:
active (`package/secret-store/cli/README.md:1-6`).

- All work stuck:
  `answer_one` bounds its service ask by `WAITING_LIMIT` of 10 s
  (`src/starting_programs/answering_a_connection_at_the_door.rs:231-235`,
  `src/starting_programs/limits_of_the_door.rs:74`),
  so a client that sent a request gets `502 Bad Gateway` at that bound.
  The accept loop and each connection run on their own threads
  (`src/starting_programs/serving_connections_at_the_door.rs:550-558`),
  so a stuck service task does not stop another client being accepted.
- Silent or partial clients,
  and a full door:
  with every place of `most_connections` taken,
  the next client waits in the listener's queue for a free place,
  because a package manager opens many connections at once and a refused one fails its install.
  After `FREE_PLACE_LIMIT` of 15 s without one,
  it is taken and answered `503 Service Unavailable`,
  with the one plain line `REFUSAL_SENTENCE`,
  and then closed
  (`src/starting_programs/serving_connections_at_the_door.rs:452-456`,
  `src/starting_programs/a_request_at_the_door.rs:386-401`).
  A connected silent client is dropped with `400 Bad Request` only after the 10 s `read_headers` bound
  (`src/starting_programs/answering_a_connection_at_the_door.rs:162-175`),
  and holds one place meanwhile.
- No open file left:
  the bound follows the soft open file limit
  (`src/starting_programs/limits_of_the_door.rs:137-168`),
  and the door keeps one file descriptor in reserve
  (`src/starting_programs/serving_connections_at_the_door.rs:288-296`).
  On an `EMFILE` or `ENFILE` accept error it gives the reserved descriptor up,
  takes the client,
  tells it the refusal line and closes it,
  and opens the reserved descriptor again
  (`src/starting_programs/serving_connections_at_the_door.rs:375-416`).
- No further thread:
  the door starts a connection thread with `std::thread::Builder::spawn`
  (`src/starting_programs/serving_connections_at_the_door.rs:550-558`),
  and a refused thread answers that one client with the refusal line
  (`src/starting_programs/serving_connections_at_the_door.rs:560-581`).
  The helper inside starts each request thread the same handled way
  (`src/starting_programs/answering_requests_from_the_helper_inside.rs:129-165`),
  writes the refusal line back to the other helper when the thread is refused,
  and the other helper answers the program with the same `503` line
  (`src/starting_programs/answering_a_connection_at_the_door.rs:284-287`).
- Just started:
  the door is readable in the container before the outside helper starts serving:
  readiness is written at `src/starting_programs/a_door_into_a_containers_network.rs:692-698`
  and `serve_the_door` is called only at `:709`.
  A client that connects in that window waits in the backlog and hears nothing.
- Ending while waiting:
  the accept loop breaks when the container pidfd is readable
  (`src/starting_programs/serving_connections_at_the_door.rs:356-358`),
  closes its listener first (`:593`),
  tells every connection in flight to end and wakes its blocked read
  (`:603-621`),
  and waits for the connections it took at most `WAITING_LIMIT`
  (`:629-643`).
  A connection being served then answers the refusal line or its own answer
  (`src/starting_programs/answering_a_connection_at_the_door.rs:174-188`),
  after which the helper kills the helper inside and exits
  (`src/starting_programs/a_door_into_a_containers_network.rs:709-722`).
  A new client finds the listener closed.
- Smallest change:
  the door's accept loop,
  threads and ending now stand as this section says;
  the next step is moving them onto the shared check
  (`package/test-harness/a-server-always-takes-connections-rust`,
  which is not on `main` yet),
  with the state tests of this round in `src/starting_programs/serving_connections_at_the_door_tests.rs` and
  `src/starting_programs/answering_requests_from_the_helper_inside_tests.rs`.

## `secret run` network leader

Package:
`package/secret-store/cli`.
`secret run` starts the program in a new user and network namespace;
its pre-exec hook binds TCP 443,
UDP 443 and UDP 53 and hands them out
(`src/doing_what_is_asked/running_a_program.rs:425-437`;
`src/starting_programs/a_network_of_its_own.rs:347-351`,
`:366-382`).
The parent accepts and leads those connections
(`src/doing_what_is_asked/running_a_program.rs:449-464`;
`src/starting_programs/leading_connections.rs:259-340`).
Users:
a program started by `secret run` that needs the service or real values
(`src/doing_what_is_asked/running_a_program.rs:274-311`).
Package state:
active (`package/secret-store/cli/README.md:1-6`).
Mended 2027-01-02T00:28:52-05:00 by Claude;
its tests in `src/starting_programs/leading_connections_tests.rs` cover the failed accept,
both silent connections and the place bound.

- All work stuck:
  a connection's site name is read within the door's 10 s waiting limit (`lead_one`).
  The service reaches the site before it begins to answer,
  so the beginning of its answer is waited for longer than Linux itself tries to connect
  (`A_SITE_IS_REACHED_WITHIN`),
  and each byte after it for the 10 s (`answer_of_the_service`).
  With the runtime stuck these timers do not run,
  so accepted clients wait with no byte from the leader;
  the leader is a transparent proxy and writes no greeting.
- Silent or partial clients:
  `lead_connections` takes at most `most_connections_at_once` places
  (`src/starting_programs/leading_connections.rs:272-298`),
  and spawns one task for each accepted connection holding one place
  (`:334-338`).
  A connection that stops before its TLS name is known ends at the 10 s waiting limit,
  and one that stops in the middle of a site's answer ends at it.
  Nothing is sent to it,
  and its task and descriptors end at that limit.
  At the place bound the listener is not asked for more,
  so further clients wait in the socket's queue.
- No open file left:
  a listening socket that itself cannot take connections
  (`EBADF`,
  `ENOTSOCK`,
  `EINVAL`,
  `EOPNOTSUPP`) ends the leading
  (`src/starting_programs/leading_connections.rs:317-324`),
  and the serving task logs "the program has no way out any more" (`src/doing_what_is_asked/running_a_program.rs:456-459`).
  Any other accept error is logged unless it is an interruption,
  pauses for `ACCEPT_ERROR_PAUSE` and tries again
  (`src/starting_programs/leading_connections.rs:325-331`).
  Clients queued during that pause hear nothing.
- No further thread:
  the runtime is `new_current_thread` (`src/doing_what_is_asked/running_a_program.rs:399-402`),
  so accepting itself needs no new thread.
  Name lookup of a site uses Tokio's blocking pool
  (`src/starting_programs/leading_connections.rs:513`,
  `:534`),
  whose refused thread is a Tokio panic with no handler in our code.
- Just started:
  the sockets exist before the parent serves them:
  the child binds them in its pre-exec hook,
  the parent takes them after spawning the child,
  and only then builds its runtime
  (`src/doing_what_is_asked/running_a_program.rs:429-437`,
  `:399-406`).
  A program that connects as it starts waits in the backlog and hears nothing.
- Ending while waiting:
  when the program ends,
  `run_to_the_end` returns and the serving task is aborted
  (`src/doing_what_is_asked/running_a_program.rs:461-463`);
  the runtime drops its doors without waiting for connection tasks,
  and those clients are cut off without a line.
- Smallest change:
  move its listeners and connection tasks onto the shared library's check.

## `monochromatic-file-enforcer` server

Package:
`package/file-enforcer/core-rust`,
run by the `file-enforcer` CLI's hidden `serve` command
(`package/file-enforcer/cli/src/commands.rs:283-305`).
It listens on an owner-only Unix socket (`src/server.rs:240-283`) through the shared listener
(`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:447-488`,
`:515-676`),
which takes connections only from this user,
greets each accepted connection with a one-field `served` message,
and keeps one descriptor in reserve for a refusal.
Users:
every `file-enforcer` command,
the watch installed at login,
and the repository's drift checks.
Package state:
active (`package/file-enforcer/core-rust/README.md:1-6`).

- All work stuck:
  a monitor thread wakes every 20 ms and calls `should_stop` (`src/server.rs:287-297`),
  which reads the worktree identity only once a second (`src/server.rs:202-225`),
  so the accepting thread is free in the shared listener's blocking accept
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:536-547`).
  One run holds `run_lock` (`src/server_connection.rs:335`).
  Every accepted connection is greeted before its handler reads anything
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:627-647`),
  so a silent client and a client whose work is stuck are both told `served` at once;
  the silent client's handler then waits in `read_request_line` with no timeout
  (`src/reading_one_request_line_from_a_client.rs:135-176`).
  Open:
  a `run` request waits on `run_lock` (`src/server_connection.rs:335`) with no beat after its handshake reply,
  and a silent or partial client holds one handler thread with no timeout;
  the server passes no handler limit (`usize::MAX`,
  `src/server.rs:309`),
  so a refused handler thread is what turns a client away as full.
- Silent or partial clients:
  each accepted connection gets its own handler thread and the `served` greeting
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:627-647`),
  then reads its handshake line with no timeout (`src/reading_one_request_line_from_a_client.rs:135-176`).
  A silent client holds its handler thread until it speaks or leaves;
  when the system refuses a handler thread the listener writes `full` and keeps taking connections
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:649-653`).
  Open:
  there is no cap below the system's thread limit.
- No open file left:
  on `EMFILE` or `ENFILE` the shared listener closes its reserved descriptor,
  accepts one client,
  writes `full` (or `ending` when a stop was asked),
  and opens the reserve again
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:552-591`).
  When the reserve itself is gone it logs a line and asks again after 50 ms
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:555-566`).
  Open:
  while the reserve is gone,
  clients arriving in that pause wait in the socket queue.
- No further thread:
  the shared listener starts each handler with `std::thread::Builder::new().spawn`
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:627-639`),
  and a refused start lowers its count,
  writes `full` to that client,
  logs the failure,
  and keeps accepting (`:649-653`).
  The monitor thread is started before the listener serves (`src/server.rs:287-300`);
  a refusal there closes the listener and removes the socket before `serve` returns an error.
  Open:
  the server itself starts no further thread per connection,
  so a refused handler thread is answered with `full` and the server keeps guarding its worktree.
- Just started:
  the socket is bound before permissions are set (`src/server.rs:245-271`),
  the monitor thread starts (`src/server.rs:287-300`),
  and the shared listener serves and greets each connection it accepts
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:627-647`).
  A client that connects before the listener begins waits in the kernel queue
  and is greeted when accepting starts;
  the first handshake reply comes only after a client line (`src/server_connection.rs:265-315`).
  Open:
  the socket file is created before its 0600 mode is set
  (`src/server.rs:246-263`).
- Ending while waiting:
  when `shared.shutdown` is set or the idle time or a changed worktree root stops the server,
  the monitor thread calls `stop_and_wait` (`src/server.rs:288-297`).
  The shared listener removes the socket path,
  closes the listening socket,
  marks the door closed,
  and only then joins every handler already taken
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:656-674`),
  so a run already begun finishes under `run_lock` although its client has gone
  (`src/server_connection.rs:335-447`).
  A handler whose client is silent sees the shutdown flag at its 100 ms read check and leaves
  (`src/reading_one_request_line_from_a_client.rs:150-152`),
  so only a run already begun holds the join.
  A new client after the path is removed finds no socket;
  one accepted before the stop is told `ending`
  (`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:599-602`).
  Open:
  a connection accepted in the few milliseconds before the monitor sees the stop is greeted and served normally,
  and the server still waits for a run that never ends until its process is killed.
- Smallest change:
  done:
  the server now uses the shared listener's path address,
  greeting,
  reserve and handler threads,
  with a monitor thread for the idle,
  worktree and shutdown checks,
  and the client uses the shared connect and reads the listener's answer;
  the check is
  `package/file-enforcer/cli/tests/binary/server_takes_connections.rs::the_server_takes_a_new_client_in_every_state`.

## `monochromatic-browser-selector-server` picker server

Package:
`package/browser-selector/desktop-app`,
binary `monochromatic-browser-selector-server`
(`Cargo.toml:20-22`).
It listens through the shared connection library on an abstract Unix socket on Linux
(`src/picker_server.rs:479-480`;
`package/connection-between-a-client-and-its-server/core-rust/src/connection_listener_on_unix.rs:467-499`).
Users:
`monochromatic-browser-selector`,
the desktop's link handler
(`README.md:70-116`).
Package state:
active (`package/browser-selector/desktop-app/README.md:1-10`).
Mended 2027-01-02T02:15:00-05:00 by Claude;
its shared check in
`tests/picker_in_a_nested_wayland_session/the_server_answers_in_every_state.rs`
passed against the real server program in all six states.

- All work stuck:
  the accepting thread and every conversation run off the event loop,
  and the library answers a new client `served` or `full` before any request is read
  (`connection_listener_on_unix.rs:640-660`).
  The accepting thread starts as the event loop's first event
  (`src/picker_server.rs:589-609`),
  so an open window waiting for a choice and every handler place taken still answer `full`.
- Silent or partial clients:
  `converse` reads the first message with no bound (`src/picker_server_conversations.rs:365`),
  so a silent client holds one conversation place.
  The library holds at most `most_handled_at_once` places
  and answers every further client `full` at once
  (`src/picker_server_conversations.rs:230-249`).
- No open file left:
  the library keeps one descriptor in reserve
  and on `EMFILE` or `ENFILE` closes it,
  takes one client,
  answers `full` and opens the reserve again
  (`connection_listener_on_unix.rs:558-600`).
  The event loop's own descriptors are open before the accepting thread greets anyone.
- No further thread:
  the library answers that one client `full` when starting its handler thread fails
  (`connection_listener_on_unix.rs:651-658`).
- Just started:
  the socket is bound at `src/picker_server.rs:479-480`,
  then the client file keeper,
  pages keeper,
  color scheme and window system are set up (`:507-556`),
  and the accepting thread starts as the event loop's first event (`:589-609`).
  A client connecting in between waits in the kernel queue until that event,
  so the shared check sees a word within its bound;
  a slow portal answer still delays that first greeting.
- Ending while waiting:
  a request of another build calls `stop_and_wait`,
  which closes the socket before answering `other-version`
  (`src/picker_server_conversations.rs:389`);
  `leave` then waits for open windows (`src/picker_server_open_requests.rs:455-462`).
  The idle end calls `stop_and_wait` first too (`src/picker_server_open_requests.rs:852-858`).
  The shared check finds the door closed or hears `ending`.
- Smallest change:
  passed the shared check with the real server program;
  moving the accepting thread's start into the event loop's first event
  made the open-file limit state find the loop ready (`src/picker_server.rs:589-609`).

## `monochromatic-git-policy-cli` commit service

Package:
`package/git-policy/cli`.
Below,
`w/<file>` names `<file>` in
`package/git-policy/cli/src/what_happens_when_you_type_a_command/running_the_background_commit_service_and_the_work_after_each_commit/`.
It listens on a Unix socket passed by systemd on descriptor 3
(`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_inherited_socket.rs:5`,
`:31-45`),
or one it binds (`.../service_server_socket_binding.rs:128-148`).
Users:
every `git` command through the wrapper and the background commit helper
(`package/git-policy/cli/README.md:122-138`).
Package state:
active (`package/git-policy/cli/README.md:1-6`).

- All work stuck:
  the acceptor has a thread and a runtime of its own
  (`w/service_server_accept_connections_as_tasks.rs:260-273`,
  `:297-313`),
  so it still accepts and writes `Welcome` (`w/service_server_connection_handling.rs:117-127`).
  A queued commit is beaten every second by `HEARTBEAT_EVERY`
  (`w/service_server_connection_handling_the_wait_of_a_commit.rs:136-138`;
  `package/waits-logs-and-checksums/core-rust/src/the_checked_message_values_and_the_commands_a_failure_gives/service_protocol_messages_and_name_checks.rs:81`),
  beside the check that could be stuck (`w/service_server_connection_handling_the_wait_of_a_commit.rs:138`).
  A connection from another user is told nothing at all (`w/service_server_connection_handling.rs:113-115`).
- Silent or partial clients:
  each connection becomes a task of the acceptor's runtime
  (`w/service_server_accept_connections_as_tasks.rs:403-420`),
  which writes `Welcome` before reading (`w/service_server_connection_handling.rs:117-140`).
  A request line must end within the 10 s `REQUEST_READ_TIMEOUT`
  (`w/service_server_connection_handling.rs:61`,
  `:140-147`);
  the client has already had a byte.
- No open file left:
  the acceptor keeps one open file in reserve through `package/open-file-kept-in-reserve/core-rust`
  (`w/service_server_accept_connections_as_tasks.rs:387-398`,
  `:131-209`).
  When an accept fails with `EMFILE` or `ENFILE`,
  it gives the reserve up,
  takes the waiting client,
  writes `Welcome` and `Failed` `Unavailable`
  (`w/service_server_accept_connections_as_tasks.rs:421-444`,
  `:480-505`),
  and turns the refused connection's own number into the next reserve with `dup2` of the file that always stands open,
  so that number never stands free for another thread's open
  (`w/service_server_accept_connections_as_tasks.rs:506-519`,
  `package/open-file-kept-in-reserve/core-rust/src/lib.rs:259-354`).
  When another open took the freed number before the accept ran,
  it wins the reserve back by ending the longest silent connection
  (`w/service_server_accept_connections_as_tasks.rs:146-209`,
  `:445-451`,
  `package/open-file-kept-in-reserve/core-rust/src/lib.rs:370-468`),
  and a connection task marks itself once it has read a request byte
  (`w/service_server_connection_handling.rs:140-146`).
  The client hears the greeting and the refusal within a second,
  and the control is `a_client_hears_the_service_when_it_has_no_open_file_left`
  (`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_service_answers_when_full_or_ending_tests.rs:545`).
- No further thread:
  a refused acceptor thread or runtime ends the service with a plain line and status 4
  (`w/service_server_accept_connections_as_tasks.rs:228-274`,
  `:316-342`).
  With socket activation the manager keeps the socket,
  so a connection is taken into its queue and waits until the manager starts the service again or gives up.
- Just started:
  the acceptor starts before recovery of the batch left open
  (`w/service_server.rs:241`,
  `:293`);
  a connection accepted during recovery is greeted and beaten
  (`w/service_server.rs:216-226`;
  `w/service_server_beats_while_recovering_tests.rs:1-5`).
  The name and the version are in the greeting (`w/service_server_connection_handling.rs:117-127`).
- Ending while waiting:
  on a stop the shutdown task waits up to `SETTLE_CEILING` for work in flight
  and then ends the process by the signal
  (`src/the_background_commit_helper/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/service_server_shutdown_after_a_stop.rs:120-158`).
  The acceptor thread keeps accepting and greeting while that runs,
  and a `Work` request is answered `Unavailable` because `is_stopping` is true
  (`w/service_server_connection_handling_one_message.rs:139-140`).
  A `Commit` that arrives after the stop is answered `Unavailable` at once
  (`w/service_server_connection_handling_one_message.rs:111-133`),
  not queued and skipped,
  so the client hears the refusal and the command goes on as it does then;
  the control is `a_commit_arriving_while_the_service_is_ending_is_told_unavailable_at_once`
  (`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_service_answers_when_full_or_ending_tests.rs:939`).
- Smallest change:
  done:
  the reserve kept through `package/open-file-kept-in-reserve/core-rust`
  with `dup2` of the connection's number
  and a win back over the longest silent connection,
  and the `Unavailable` answer for a commit while ending;
  moving the accept and connection handling onto the shared library's check remains.
  The shared test check on main runs this server in all six states in
  `the_commit_service_takes_connections_in_every_state_the_shared_check_names`
  (`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_service_answers_when_full_or_ending_tests.rs:790`).

## `wfwc-svc` Windows service pipes

Package:
`package/windows-firewall/service-app`,
binary `wfwc-svc.exe` (`src/main.rs:1-10`).
It serves the read and change local named pipes,
`\\.\pipe\wfwc-read` and `\\.\pipe\wfwc-change`
(`package/windows-firewall/service-messages-rust/src/frame.rs:121`,
`:132`),
started at `src/win/runtime_start.rs:169-178`.
Each listener thread creates one waiting instance and hands connected clients to worker threads
(`src/win/pipe_listener.rs:177-327`,
`:377-419`).
Users:
`wfwc` and its pop-up window
(`package/windows-firewall/command-app/README.md:1-10`).
Package state:
active (`package/windows-firewall/service-app/README.md:1-12`).

- All work stuck:
  the listener thread accepts independently of the runtime thread
  (`src/win/pipe_listener.rs:177-327`),
  and a worker reads one request and sends it to the runtime with a take state
  (`src/win/pipe.rs:394-465`).
  The runtime marks a request taken with one compare-and-exchange
  (`src/win/runtime_requests.rs:162-168`;
  `src/pipe_instance_order.rs:110-119`).
  With the runtime stuck before it takes the request,
  the worker withdraws it after 5 s
  (`src/win/pipe.rs:462-518`;
  `src/pipe_instance_order.rs:87`,
  `:131-140`),
  so the runtime skips it later,
  and answers `Reply::Refused` with a plain sentence naming the bound and the withdrawal
  (`src/pipe_instance_order.rs:165-168`).
  With the runtime having taken the request and then staying quiet,
  the worker sends `Reply::StillWorking` every 2 s without closing
  (`src/win/pipe.rs:520-532`;
  `src/pipe_instance_order.rs:98`).
  `wfwc` shows that word once as one line
  (`package/windows-firewall/command-app/src/win/console.rs:309-323`;
  `package/windows-firewall/rule-core-rust/src/screen/command_states.rs:177-189`),
  goes on waiting for the real answer
  (`package/windows-firewall/service-messages-rust/src/client.rs:609-621`;
  `package/windows-firewall/command-app/src/win/pipe_client.rs:54-72`,
  `:163-190`),
  and ends only when the service says nothing at all for its 10 s bound or the person presses Ctrl+C.
  A client that leaves before its change is applied cancels the look and leaves the firewall unchanged
  (`src/win/pipe.rs:496-504`;
  `src/win/runtime_requests.rs:232-250`,
  `:290-297`;
  `src/win/pipe_io.rs:196-222`).
  From the moment the change is applied it runs to its end although its client has gone
  (`src/win/runtime_requests.rs:286-318`).
  At the global cap of 32 places,
  or the per-user cap of 8 (`src/win/pipe.rs:320`,
  `:330`),
  `answer_connection` gives the client the busy refusal
  (`package/windows-firewall/service-app/src/pipe_instance_order.rs:236-241`),
  which `refuse_connection` writes as the shared `Reply::Refused` message kind
  on a thread of its own before closing the connection
  (`src/win/pipe_listener.rs:431-472`).
- Silent or partial clients:
  a connected client has 10 s to send or read a reply
  (`src/win/pipe.rs:399`;
  `package/windows-firewall/service-messages-rust/src/frame.rs:109`).
  A malformed or timed-out frame is answered with a refusal (`src/win/pipe.rs:404-421`);
  a client that closed before sending one gets nothing,
  and a silent client holds one of the places until the timer fires.
  When all places are taken,
  the client gets the busy `Reply::Refused` frame and then the close,
  written off the listener thread so a client that does not read is not waited for
  (`refuse_connection`).
  Refusals have as many places as served clients;
  beyond them a connection is closed without a word,
  so connection after connection starts no thread for each.
- No open file left:
  after a connection,
  the next waiting pipe instance is created before the current is handed on
  (`src/win/pipe_listener.rs:281-294`;
  `package/windows-firewall/service-app/src/pipe_instance_order.rs:180-188`).
  When a later instance cannot be made,
  `create_replacement` retries every 20 ms,
  logging one event log line when the trouble begins and one when it ends
  (`src/win/pipe_listener.rs:337-349`,
  `:360-367`;
  `package/windows-firewall/service-app/src/pipe_instance_order.rs:253-295`).
  The pipe name keeps the current connected instance throughout that retry.
  A first instance that cannot be made,
  because another program holds the name,
  is tried again once a second while the firewall goes on protecting
  (`start_pipe_server`,
  `TAKEN_NAME_PAUSE_MILLISECONDS`):
  otherwise any program could stop the firewall by taking the name first.
- No further thread:
  listener and worker threads come from `thread::Builder::spawn`
  (`src/win/pipe_listener.rs:213`,
  `:397`),
  which returns a refusal instead of panicking.
  A refused worker drops its place and refuses only its own client,
  so the listener and the pipe name stay
  (`src/win/pipe_listener.rs:397-419`);
  a refused listener returns an error the service reports and ends with.
- Just started:
  the first instance is created before `start_pipe_server` sends its started result
  and before `ConnectNamedPipe`
  (`src/win/pipe_listener.rs:246-266`,
  `:271`).
  A client opened while the service starts is taken by the waiting instance,
  then `serve_client` reads its request;
  the pipe sends nothing until a request arrives
  (`src/win/pipe.rs:399-437`).
- Ending while waiting:
  `signal_stop` sets the stop event (`src/win/pipe.rs:194-201`),
  which cancels the pending connect and closes the instance
  (`src/win/pipe_listener.rs:272-278`).
  Workers are detached and answer a missing client or dropped reply sender in their own loop
  (`src/win/pipe.rs:466-535`),
  and the runtime returns after `signal_stop`
  (`src/win/runtime.rs:210-231`;
  `src/win/runtime_start.rs:169-183`),
  so the service does not wait with a connection accepted and unanswered.
- Smallest change:
  done:
  the worker refuses and withdraws a request the loop never took,
  repeats `Reply::StillWorking` every quiet interval until the real answer arrives,
  and a client that leaves before its change is applied leaves the firewall unchanged,
  while a change being applied runs to its end although its client has gone;
  the pure take and withdraw decisions stand in `package/windows-firewall/service-app/src/pipe_instance_order.rs:87-168`,
  and `src/win/pipe_tests.rs:564`,
  `:668`,
  `:730` and `:838` name the Windows controls for the repository's Windows job.

## `wfwc` command elevation pipe

Package:
`package/windows-firewall/command-app`,
binary `wfwc`.
For one elevation it creates one private local pipe with a random name and first-instance flag
(`src/win/elevation_pipe.rs:164`,
`:188-190`),
then starts the raised copy and accepts only that process
(`src/win/elevation.rs:410-435`;
`src/win/elevation_pipe.rs:202-237`).
Users:
the same command's raised copy during an allow,
remove or setup change
(`src/win/elevation.rs:499-512`;
`src/win/elevation_setup_session.rs:147-175`).
Package state:
active (`package/windows-firewall/command-app/README.md:1-10`).

- All work stuck:
  the raised copy runs each action's blocking work on a worker thread
  (`src/win/elevation_raised_work.rs:173-196`) while its main thread sends `Heartbeat` frames every 2 s
  (`:88`,
  `:202-230`;
  `src/win/elevation_raised.rs:192-251`,
  `:277-315`).
  The console reads each frame with the shared service message bound of 10 s
  (`src/raised_copy_answer_wait.rs:81`,
  `:243-253`;
  `src/win/elevation.rs:329-334`;
  `src/win/elevation_pipe_io.rs:111-179`),
  skips heartbeats for a change or removal
  (`src/win/elevation.rs:347-356`) and paints them for setup (`src/win/elevation_setup_session.rs:221-224`).
  A raised copy that stops answering therefore ends after the bound:
  its silence becomes `RaisedError::Silent` (`src/raised_copy_answer_wait.rs:243-253`),
  the command shows a plain line that says it may have changed something
  and names `wfwc rules` and `wfwc` to look (`:141-145`,
  `:158-170`;
  `src/win/elevation_setup_session.rs:201-204`;
  `src/win/host_setup.rs:346`),
  and the pipe has one instance so another client only finds it busy during an exchange.
- Silent or partial clients:
  the only expected client is the raised process,
  whose id is checked (`src/win/elevation_pipe.rs:225-235`).
  A silent or partial client that is not that process is refused and the pipe closes;
  the raised process sends heartbeats while long rule or removal work runs
  (`src/win/elevation_raised_work.rs:202-230`) and its silence ends the command at the bound above.
- No open file left:
  creating the pipe fails before a door exists,
  and a failed wait event closes it before accepting,
  and the command reports the failure
  (`src/win/elevation.rs:410-435`;
  `src/win/elevation_pipe.rs:188-190`,
  `:206-218`).
  No client is left waiting at a door.
- No further thread:
  the console starts no worker thread and waits on its own thread
  (`src/win/elevation_pipe.rs:202-237`).
  The raised copy starts one worker thread per setup,
  change or removal (`src/win/elevation_raised_work.rs:185-196`);
  a refused start writes the cannot-start result and ends that action
  (`:197-201`).
- Just started:
  the pipe exists before the raised process is launched
  (`src/win/elevation.rs:410-424`),
  and its name is random and given only to that process (`src/win/elevation_pipe.rs:164-176`).
  The raised copy connects and reads the action the command writes;
  after an action arrives it sends a heartbeat before its work starts
  (`src/win/elevation_raised_work.rs:202-204`).
- Ending while waiting:
  `finish_session` drops the connected stream and waits at most the same 10 s bound
  (`src/win/elevation.rs:387-397`;
  `src/win/elevation_pipe.rs:294-303`),
  and closes the process handle without killing the copy.
  A raised copy waiting in `read_frame` sees the closed pipe and returns 0
  (`src/win/elevation_raised.rs:174-176`),
  one writing a result or heartbeat fails that write and returns
  (`src/win/elevation_raised_work.rs:202-230`),
  and one stuck elsewhere is left running when the command stops waiting.
- Smallest change:
  done:
  the answer read has the service message bound,
  long rule or removal work sends heartbeats,
  and a silent copy ends the command with what may have changed and where to look.

## `monochromatic-opened-files` on Linux

Package:
`package/opened-files/core-rust`,
a library,
not a program.
It holds a session-bus name and serves `org.freedesktop.Application` at the application's object path
(`src/linux.rs:806-1025`;
`src/linux/application_service.rs:111-258`).
Its user is `package/music-player/desktop-app` (`package/music-player/desktop-app/Cargo.toml:95`),
calling it at start with `STEP_BOUND` of 3 s
(`package/music-player/desktop-app/src/songs_from_a_later_start.rs:570`;
`src/lib.rs:204`).
It is the one consumer found by `rg -l monochromatic-opened-files package --glob Cargo.toml`.
Package state:
active (`package/opened-files/core-rust/README.md:1-10`).
Mended 2027-01-02 by Claude;
the lines and behavior below are that change's.

- All work stuck:
  the connection is served by zbus's helper thread between calls
  (`src/linux.rs:452-466`;
  `src/linux/bus_bound.rs:1-11`).
  `Open` and `Activate` only put the paths or the activation into an unbounded queue
  (`src/linux/application_service.rs:152-180`,
  `:211-258`),
  so the bus call is answered at once even while the program's callback is stuck.
  The callback runs on a thread of its own that `deliver_to` starts
  (`src/linux.rs:484-600`),
  so a stuck callback holds only that thread and later opens wait in the queue;
  `a_later_start_is_answered_while_the_programs_callback_is_stuck`
  (`src/linux/linux_tests.rs:1022-1065`) holds it.
  A client that opens a bus connection of its own and says nothing is talking to the bus daemon,
  not to this server.
- Silent or partial clients:
  this server holds no listening socket and accepts no client;
  the session bus daemon does.
  A silent D-Bus client never reaches our object,
  and a method call is complete when it arrives through the daemon.
- No open file left:
  our code opens no descriptor per call.
  When a descriptor is needed it is the connect at start
  (`src/linux.rs:853`),
  and its failure makes this start run alone (`src/linux.rs:853-859`)
  or the name claim fail and run alone (`src/linux.rs:868-902`).
  A later start's call has its own 3 s bound and then starts alone
  (`src/linux.rs:911-955`,
  `:1004-1025`).
- No further thread:
  the serving helper thread belongs to zruntime;
  its start is an `.expect` in the runtime
  (`zruntime-0.3.1/src/driver.rs:549` in the installed registry source),
  so a refused thread panics inside `zbus::block_on`.
  `answered` catches that panic in `step` and `connect`
  (`src/linux/bus_bound.rs:231-255`,
  `:272-284`,
  `:301-314`),
  turning it into an error the start logs before going on alone,
  within the bound.
  A refused delivery thread is logged in `deliver_to`,
  which hands the opens already queued over on its caller's thread
  (`src/linux.rs:565-600`).
  `a_later_start_gets_its_answer_within_the_bound_when_the_system_gives_it_no_further_thread`
  (`src/linux/linux_tests.rs:984-1006`)
  and `a_first_start_with_no_further_thread_answers_alone_within_the_bound_and_claims_no_name`
  (`src/linux/linux_tests.rs:1009-1019`) hold these.
- Just started:
  the object is registered before the name is asked for
  (`src/linux.rs:839-843`,
  `:868`),
  so a call that finds the name reaches an object already served;
  before the claim there is no name to connect to.
- Ending while waiting:
  `release_name` gives the name back within the bound
  (`src/linux.rs:620-660`),
  and a quitting player calls it first (`package/music-player/desktop-app/src/engine_quit_from_any_thread.rs:251-252`).
  A later start then finds the name gone and becomes its own program;
  the bus connection drops with the holder.
- Smallest change:
  done in this package:
  the queue and the delivery thread keep the program's callback off the bus connection,
  a refused runtime helper thread answers alone within the bound,
  and a refused delivery thread hands the queued opens over.
  What remains:
  the shared check still needs a bus form that holds these states for every bus server;
  there is no accept loop of ours to move.

## `monochromatic-opened-files` on Windows

Package:
`package/opened-files/core-rust`,
the Windows side of the same library.
It creates one local named pipe per application,
session and person
(`src/windows.rs:743-756`;
`src/windows/pipe_instances.rs:327-372`,
`:464-474`),
and serves it on one listener thread of the player that hands each connected client to a worker thread of its own
(`src/windows.rs:664-678`;
`src/windows/server.rs:305-315`;
`src/windows/pipe_instances.rs:573-758`).
The listener waits for the next connection,
the quit and the gather wake together
(`src/windows/server.rs:460-465`),
and a worker signals that wake after it adds paths to the gather
(`src/gathering_the_paths_of_one_burst.rs:253`;
`src/windows/server.rs:262-289`),
so one later start's paths are delivered after their quiet time although no later start connects after them.
Mended 2027-01-02T02:28:27-05:00 by Claude;
the lines and behavior below are that change's.
Users:
the same `music-player` start path as on Linux
(`package/music-player/desktop-app/src/songs_from_a_later_start.rs:570`).
Package state:
active (`package/opened-files/core-rust/README.md:1-10`).

- All work stuck:
  the listener waits for a connection on one waiting instance
  (`src/windows/server.rs:433-465`,
  `:609-622`),
  and creates the next waiting instance before it hands the connected one to a worker
  (`src/windows/pipe_instances.rs:597-630`,
  `:665-712`;
  `src/windows/server.rs:497-524`,
  `:623-651`).
  Each worker answers with `ACCEPTED_BYTE` after the request is read
  (`src/windows/serve_client.rs:180-272`),
  and writes nothing before it.
  A worker serving a silent client no longer holds another later start up.
  If the listener itself is stuck in the delivery callback
  (`src/windows/server.rs:408-412`),
  a new client waits in its connection and starts alone at its own bound
  (`src/windows/client.rs:424-554`).
- Silent or partial clients:
  a worker is handed one client and reads its request under a deadline computed before reading
  (`src/windows/serve_client.rs:195-203`;
  `src/windows/pipe_instances.rs:672-712`);
  a malformed request gets the zero refusal byte
  (`src/windows/serve_client.rs:295-320`),
  and a timeout or closed client is logged and disconnected
  (`src/windows/serve_client.rs:321-348`).
  Another later start is served by its own worker from the waiting instance
  (`src/windows/pipe_instances.rs:597-630`),
  and when the system refuses a worker thread its client gets the zero busy byte at once
  (`src/windows/pipe_instances.rs:723-757`;
  `src/windows/wire.rs:130-139`).
- No open file left:
  creating the first listening pipe fails before any door exists,
  and the start runs alone
  (`src/windows.rs:810-863`,
  `:901-912`;
  `src/windows/pipe_instances.rs:327-372`).
  A refused next waiting instance is tried again after a 20 ms pause until the stop event signals
  (`src/windows/pipe_instances.rs:597-630`,
  `:283-291`),
  so a later start is taken again when creation succeeds.
- No further thread:
  the listener thread is started with `thread::Builder::spawn`,
  whose refusal makes `holder_from_pipe` return an error and the start run alone
  (`src/windows.rs:664-697`,
  `:827-848`).
  A refused worker thread returns its connected pipe to the listener and answers that client busy,
  while the next waiting instance stays
  (`src/windows/pipe_instances.rs:723-757`).
- Just started:
  the first pipe is created at `src/windows.rs:810`,
  and the listener thread is started at `src/windows.rs:664-678`,
  then waits in `ConnectNamedPipe` (`src/windows/server.rs:609-622`).
  A client that connects in the meantime sends its request first,
  and receives the accepted byte only after the request is read
  (`src/windows/serve_client.rs:203-272`).
- Ending while waiting:
  `release_name` sets the shared stop event and joins the listener thread
  (`src/windows.rs:348-473`,
  `:599-629`).
  The stop event cancels the pending connect and closes the waiting instance
  (`src/windows/server.rs:354-367`,
  `:540-554`),
  and a worker stops its read and client-close wait on the same event
  (`src/windows/serve_client.rs:203`,
  `:339-362`).
  A connected client is left with no answer and the name is gone when the join returns.
- Smallest change:
  the Windows side of the shared check is still absent
  (`package/connection-between-a-client-and-its-server/core-rust/README.md:15-16`);
  move this listener and its worker hand-off onto that check once it holds these states.

## `monochromatic-nested-wayland-session` Wayland display socket

Package:
`package/nested-wayland-session/cli`,
binary `monochromatic-nested-wayland-session`.
Its Wayland socket is `wayland-N` in `XDG_RUNTIME_DIR`
(`src/state/the_compositors_methods.rs:353-371`).
Users:
GUI tests of `browser-selector`,
`hidden-kwin-session`,
`ide/app`,
`music-player` and `system-monitor`,
through its test support crate
(`package/browser-selector/desktop-app/BUILD:87`,
`package/hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml:43`,
`package/ide/app/Cargo.toml:109`,
`package/music-player/desktop-app/Cargo.toml:301`,
`package/system-monitor/app/Cargo.toml:50`),
and a session a person starts
(`package/nested-wayland-session/cli/README.md:1-12`).
Package state:
active (`package/nested-wayland-session/cli/README.md:1-6`).
Mended 2027-01-02T05:07:56-05:00 by Claude;
its six-state test in `tests/wayland_socket_always_takes_connections.rs` passes.

- All work stuck:
  an accepting thread of its own owns the listener and the shared door of reserves
  (`start_accepting_wayland_clients` and `accepting_loop` in `src/state/accepting_wayland_clients.rs`;
  `init_wayland_listener` in `src/state/the_compositors_methods.rs`).
  It hands each new client to the event loop over a calloop channel
  (`accept_what_is_ready` and `hand_off_client`;
  `take_handed_off_client` and `init_wayland_listener` in `src/state/the_compositors_methods.rs`).
  When that loop is stuck,
  a new client waits at most ten seconds (`EVENT_LOOP_WAIT_BOUND`) and then hears a `wl_display.error` event with code 3
  (`drop_waiting_clients_that_were_taken_or_expired`,
  `poll_timeout_of`
  and `refuse_wayland_client` in `src/state/accepting_wayland_clients.rs`),
  after its first request is drained so the refusal is not lost.
- Silent or partial clients:
  the accepting thread never reads a client's bytes and hands the socket straight to the loop
  (`accept_what_is_ready` and `hand_off_client`);
  the display reads requests when the event loop dispatches it
  (`dispatch_display_clients` in `src/state/wayland_clients.rs`).
  A client that connects and says nothing holds a display client and receives nothing,
  and no per-client thread is made.
- No open file left:
  the listener and a list of reserved descriptors live in one `WaylandDoor` shared by the accepting thread and the event loop,
  and a lock serializes accept,
  refusal and registration.
  On an accept error of `EMFILE`,
  `refuse_when_no_file_is_left` drops one reserve,
  accepts one client,
  writes the `wl_display.error` refusal with code 3,
  and keeps that client's descriptor number as another reserve (`reserve_from_refused_client`).
  A registration that `DisplayHandle::insert_client` refuses is logged in `insert_or_refuse_wayland_client`,
  refused with the same `wl_display.error` event (`refuse_wayland_client`),
  and its descriptor number becomes another reserve instead of ending the session.
  Other accept errors log a line and pause ten milliseconds before retrying (`accept_what_is_ready`).
  A refused accept or a refused registration no longer ends the event loop.
- No further thread:
  the accepting thread is started once at session start
  (`start_accepting_wayland_clients`) and no thread per client is made,
  so a refused thread elsewhere does not stop a new client being answered.
- Just started:
  the socket is created inside `Compositor::new` before the control socket and the child,
  and its accepting thread starts right there
  (`init_wayland_listener` in `package/nested-wayland-session/cli/src/state/the_compositors_methods.rs`;
  `package/nested-wayland-session/cli/src/app.rs`).
  A client that connects before the event loop runs waits up to `EVENT_LOOP_WAIT_BOUND` for the loop to take it,
  and is served when the loop starts (`package/nested-wayland-session/cli/src/app.rs`).
- Ending while waiting:
  a parsed `quit` request sets the ending flag shared by both doors
  (`src/control/serving_clients.rs`;
  `src/state.rs`),
  and the accepting thread refuses a new client at once with `wl_display.error` (`hand_off_client`).
  When the event loop returns the socket closes with the process
  (`package/nested-wayland-session/cli/src/app.rs`),
  and a client during a loop stuck on begun work hears the ten-second refusal above.
- Checked by:
  `tests/wayland_socket_always_takes_connections.rs`
  runs the shared six-state check against the built program with a real `libwayland-client` probe,
  and `src/state/accepting_wayland_clients_tests.rs` checks the refusal event bytes when no event loop receiver remains.

## `monochromatic-nested-wayland-session` control socket

Package:
`package/nested-wayland-session/cli`.
When `--socket` is given,
it binds a Unix socket and starts an accepting thread for it
(`src/control.rs:261-293`;
`src/control_socket.rs:299-327`;
`package/nested-wayland-session/cli/src/app.rs:200-202`).
The accepting thread only accepts,
hands each connection to a conversation thread up to eight at once,
and otherwise tells the client the session is busy and closes it
(`src/control/serving_clients.rs`,
  `control_thread`;
`src/control.rs:92-108`).
A conversation bounds the rest of a begun line and its writes at five seconds,
and answers with an `err` line before closing a client that stopped mid-line.
A client that only says nothing keeps its connection until another one needs its place
(`src/control/answering_one_client.rs`,
  `handle_connection`;
`src/control.rs:110-125`).
The line-per-request protocol is unchanged and sends no greeting before a request,
so older and newer clients and sessions keep reading each other's lines.
Users:
the test harness and any client of the control API
(`package/nested-wayland-session/cli/README.md:1-12`).
Package state:
active (`package/nested-wayland-session/cli/README.md:1-6`).

- All work stuck:
  the event loop runs each request synchronously before signalling the waiting conversation
  (`src/control.rs:234-243`),
  and the conversation waits at most ten seconds for that signal
  (`src/control/answering_one_client.rs`,
  `dispatch_line`;
  `src/control.rs:127-144`).
  Past the bound it answers `err the compositor did not answer <verb> within 10s; waited for the event loop`.
  Timed sequences and speech reads hand their reply to a loop timer and answer later,
  so they are not cut off by that wait
  (`src/control/answering_one_client.rs`,
  `dispatch_line`).
  The longest synchronous work the loop does for one request is a bounded D-Bus or accessibility step of five seconds
  (`src/bus_step_bound.rs:45-60`;
  `src/a11y_tree.rs:41-52`);
  a screenshot encodes synchronously in the same call
  (`src/screenshot.rs:285-310`).
- Silent or partial clients:
  each accepted client runs in its own conversation thread,
  bounded to eight at once by `MAX_CONVERSATIONS`
  (`src/control.rs:92-108`;
  `src/control/serving_clients.rs`,
  `control_thread`).
  A client above the cap receives `err session busy` on the accepting thread and is closed
  (`src/control/serving_clients.rs`,
  `control_thread`).
  A client that stops mid-line is closed after `CLIENT_IO_BOUND` of five seconds with an `err` line.
  With every place taken,
  `a_place_is_free` ends the conversation that is silent longest,
  when that is at least as long,
  and tells it why
  (`src/control.rs:110-125`;
  `src/control/serving_clients.rs`,
  `a_place_is_free`).
- No open file left:
  the accept loop keeps one reserved descriptor
  (`src/control/serving_clients.rs`,
  `control_thread`).
  On `EMFILE` it closes the reserve,
  accepts one waiting client,
  writes `err session busy: no file descriptor available`,
  closes it,
  and reopens the reserve
  (`src/control/serving_clients.rs`,
  `refuse_when_no_file_is_left`).
  Other accept errors log and pause ten milliseconds before retrying
  (`src/control/serving_clients.rs`,
  `control_thread`).
- No further thread:
  the accepting thread is started with `Builder::spawn` and its error fails the session start
  (`src/control.rs:281-288`;
  `package/nested-wayland-session/cli/src/app.rs:200-202`).
  A refused conversation thread is logged,
  its slot is released,
  and the client is told `err session busy: the system gave no further thread` and closed
  (`src/control/serving_clients.rs`,
  `control_thread`).
- Just started:
  `bind_listener` binds and renames the socket before the thread starts
  (`src/control_socket.rs:299-327`;
  `src/control.rs:265-288`).
  A client accepted before the event loop runs waits on the started signal up to ten seconds,
  and is answered once the loop runs or with the timeout line past that bound
  (`src/control.rs:234-243`;
  `src/control/answering_one_client.rs`,
  `dispatch_line`;
  `package/nested-wayland-session/cli/src/app.rs:442`);
  it receives no unsolicited greeting.
- Ending while waiting:
  a `quit` request marks the session ending before it is forwarded
  (`src/control/answering_one_client.rs`,
  `dispatch_line`),
  so new clients hear `err session is ending` and are closed
  (`src/control/serving_clients.rs`,
  `control_thread`;
  `src/control/answering_one_client.rs`,
  `handle_connection`).
  A pending command whose reply channel drops answers "compositor dropped the request",
  and a send to a dropped channel answers "compositor is shutting down" (`src/control/answering_one_client.rs`,
  `dispatch_line`).
  The threads are not joined and the process exits with the loop.
- Checked by:
  `tests/control_socket_always_takes_connections.rs:192`
  runs the shared six-state check against the built program through
  `package/test-harness/a-server-always-takes-connections-rust`,
  and `src/control_tests.rs:148`,
  `:176` and `:207` cover a new client while silent and partial clients are held,
  a silent or partial client's close after the bound,
  and a client above the cap.

## `monochromatic-nested-wayland-session` AT Driver WebSocket

Package:
`package/nested-wayland-session/cli`,
binary `monochromatic-nested-wayland-session`.
When `--at-driver PORT` is given,
it binds `127.0.0.1:PORT`
(`AtDriver::start`,
`bind_loopback`).
It accepts on a thread of its own
(`spawn_listener`,
`accept_loop`).
Users:
an AT Driver client that connects to the printed URL
(`package/nested-wayland-session/cli/src/at_driver.rs`).
Package state:
active (`package/nested-wayland-session/cli/README.md:1-6`).

- All work stuck:
  the listener thread keeps accepting and each connection runs its own `serve_connection` thread.
  The handshake callback sends `AtDriverEvent::Connected` with a one-shot acknowledgement;
  it is `Opening::on_request` in `src/at_driver/websocket_connection.rs`.
  It waits at most `EVENT_LOOP_WAIT_BOUND` for `on_event` to record the connection,
  and refuses the opening with `503 Service Unavailable` through `http_refusal` when the loop does not take it.
- Silent or partial clients:
  each accepted connection gets a thread (`accept_loop`).
  `TcpConnectionStream` leaves the read before the first byte unbounded
  and starts `CONNECTION_IO_TIMEOUT` with the first byte of a message,
  so a silent client stays connected until it speaks.
  A partial opening request ends as `HandshakeError::Interrupted` and hears an HTTP `408 Request Timeout`
  through `write_http_refusal`.
  The WebSocket message loop starts `CONNECTION_IO_TIMEOUT` at the first byte of a frame,
  and closes an incomplete message with code `1002`;
  it is `connection_loop` in `src/at_driver/connection_message_loop.rs`.
- No open file left:
  `accept_loop` keeps one descriptor from `open_reserve`.
  On `EMFILE` or `ENFILE`,
  `refuse_when_no_file_is_left` closes the reserve,
  accepts one waiting client,
  has `refuse_connection` (`src/at_driver/websocket_connection.rs`) read its request through the shared
  `opening_handshake` and answer `503 Service Unavailable`,
  and keeps that client's descriptor as the next reserve,
  so another thread cannot take the freed slot before the reserve is kept again.
  A `WouldBlock` accept pauses ten milliseconds,
  `Interrupted` retries at once,
  and any other accept error logs and pauses ten milliseconds before retrying.
- No further thread:
  `spawn_listener` starts the accepting thread,
  and its refusal fails the session start.
  When a connection thread cannot be started,
  `accept_loop` calls `refuse_connection` itself,
  which reads the request and answers `503 Service Unavailable`.
  Both refusal paths share `opening_handshake`;
  its `Opening::on_request` calls `guard_request` first,
  so the secret path and origin policy hold while the door is under pressure.
- Just started:
  the listener binds in `AtDriver::start` before the event loop runs
  (`package/nested-wayland-session/cli/src/app.rs`).
  A client that connects before the loop runs waits in the handshake callback up to `EVENT_LOOP_WAIT_BOUND` for
  the compositor's acknowledgement,
  and is served when the loop runs or hears `503 Service Unavailable` past that bound.
  Nothing is sent before the client's HTTP request.
- Ending while waiting:
  `AtDriver::start` receives the session's shared ending flag from `app.rs`,
  and the handshake callback refuses a new client with `503 Service Unavailable` and
  "the AT Driver session is ending" after reading its request.
  `AtDriver::drop` sets the stop flag that ends `accept_loop`;
  connection threads are not joined and die with the process.
- Checked by:
  `tests/at_driver_socket_always_takes_connections.rs`
  runs the shared six-state check against the built program through
  `package/test-harness/a-server-always-takes-connections-rust`,
  and checks that a silent client stays connected and a partial request hears an HTTP refusal;
  `src/at_driver/websocket_connection_tests.rs` checks the refusal when no compositor event loop takes the connection.

## `monochromatic-nested-wayland-session` private-bus services

Package:
`package/nested-wayland-session/cli`.
It starts its own `dbus-daemon` for options that need one
(`src/private_bus.rs`,
`PrivateBus::start`;
`src/app.rs`,
`run`),
and serves names on it:
`org.freedesktop.portal.Desktop` with interface `org.freedesktop.portal.Settings`
(`src/appearance_portal.rs`,
`AppearancePortal::serve`),
`org.freedesktop.Notifications`,
and in `kde` mode `org.kde.JobViewServer` and `org.kde.kuiserver`
(`src/plasma_services.rs`,
`PlasmaServices::start`),
`org.a11y.Bus` and `org.a11y.Status`
(`src/a11y_service.rs`,
`A11yService::start`),
and `org.freedesktop.a11y.Manager` with interface `org.freedesktop.a11y.KeyboardMonitor`
(`src/orca_keyboard_monitor.rs`,
`OrcaKeyboardMonitor::start`).
Its launcher listener owns no name and only matches signals
(`src/launcher_listen.rs`,
`LauncherLog::start`).
Users:
the hosted app and other programs in that private session,
including the recording test that uses the notification name.
Package state:
active (`package/nested-wayland-session/cli/README.md:1-6`).
Mended 2027-01-02 by Claude;
the functions and behavior below are that change's.

- All work stuck:
  each connection is built with `build_bounded`,
  and between calls it is served by zruntime's helper thread
  (`src/bus_step_bound.rs`,
  `block_on_answered` and `build_bounded`).
  With the compositor loop stuck the helper thread still answers the bus methods.
  Our methods take their store lock only to record or read,
  and release it before emitting a bus signal
  (`Notifications::notify`,
  `Notifications::close_notification`,
  `control_notification::invoke_action`,
  `OrcaKeyboardMonitor::handle_key`),
  so a stuck loop holds no lock a bus method waits for.
  A bus connection has no unsolicited greeting;
  the client's own `Hello` is the first message on it.
- Silent or partial clients:
  the `dbus-daemon` accepts and frames bus clients before a name is reached;
  our program has one connection and holds no client slots.
  A client that connects to the daemon and says nothing never reaches our object.
- No open file left:
  the daemon opens the client connections.
  Our program opens a descriptor when it starts the bus or connects
  (`src/private_bus.rs`,
  `PrivateBus::start`;
  `src/app.rs`,
  `run`);
  a failure there fails the session start with its error.
  No line of ours opens a descriptor per method call.
- No further thread:
  zruntime starts its helper thread with an `.expect` inside `zbus::block_on`,
  so a refused thread panics there.
  `block_on_answered` catches that panic in `block_on_within` and `build_bounded`
  (`src/bus_step_bound.rs`),
  and `run_listener` uses it too
  (`src/launcher_listen.rs`,
  `LauncherLog::start`);
  a refused helper thread becomes an error naming the step
  and the system's refusal within the bound.
  A service start therefore fails the session start with that error,
  and a caller of each served name gets an error within its method bound.
  The tests
  `the_session_says_why_it_cannot_start_when_the_system_gives_no_further_thread`
  and
  `each_service_start_says_why_not_and_each_name_errors_within_the_bound_when_the_system_gives_no_further_thread`
  hold these with the built session and real private buses
  (`tests/private_bus_services_answer_every_caller.rs`).
  A refused launcher-listener thread itself still fails the start with its error
  (`src/launcher_listen.rs`,
  `LauncherLog::start`).
- Just started:
  the bus and its names come up after the control socket and before the child
  (`src/app.rs`,
  `run`).
  A client that asks the daemon for a name before it is registered gets the daemon's refusal;
  after registration the object is already served.
- Ending while waiting:
  the event loop ends when the child exits
  (`src/app.rs`,
  `run`),
  and the process exits without waiting for a bus call;
  the daemon and the connection close with it.
- Smallest change:
  done in this package:
  `block_on_answered` turns a refused runtime helper thread into an error naming the step,
  for every connection start and bounded step and the launcher listener.
  What remains:
  the shared check still needs a bus form that holds these states for every bus server.

## `claude-code-plugin-hooks-answered-by-one-service` hooks service

Package:
`package/claude-code-plugin/hooks-answered-by-one-service`,
the committed program `bundle/node/index.mjs`.
It listens on loopback TCP port 27411 through the user socket
(`systemd/claude-code-hooks.socket:10`,
`src/service-units.ts:91`),
or on the socket systemd passes as file descriptor 3.
Users:
Claude Code's `PreToolUse` guardrail HTTP hook
and Bash output filter HTTP hook
(`README.md:1-20`,
`README.md:131-155`).
Package state:
active (`README.md:1-6`).

- Checked by:
  `package/test-harness/a-server-always-takes-connections-rust/tests/the_hooks_service_always_takes_connections.rs`
  runs the shared six-state check against the real bundle.
  The test is ignored by default because the shared check has no expected-red declaration
  and the no-open-file state is a known fault.
  Start the six-state run with:

  ```sh
  # package/test-harness/a-server-always-takes-connections-rust/tests/the_hooks_service_always_takes_connections.rs
  cargo test --manifest-path package/test-harness/a-server-always-takes-connections-rust/Cargo.toml \
    --test the_hooks_service_always_takes_connections -- --ignored --nocapture --exact \
    the_hooks_service_takes_a_new_hook_in_every_state
  ```

  Start only the no-open-file state with:

  ```sh
  # package/test-harness/a-server-always-takes-connections-rust/tests/the_hooks_service_always_takes_connections.rs
  HOOKS_SERVICE_ONLY_STATE=no-open-file cargo test \
    --manifest-path package/test-harness/a-server-always-takes-connections-rust/Cargo.toml \
    --test the_hooks_service_always_takes_connections -- --ignored --nocapture --exact \
    the_hooks_service_takes_a_new_hook_in_every_state
  ```

  Its run on 2027-01-02T06:37:18-05:00 on a rented machine recorded:
  - all work stuck:
    heard `HTTP/1.1 200 OK`,
    body `{}`,
    after 44.05 s;
  - silent and partial clients:
    heard `HTTP/1.1 200 OK`,
    body `{}`,
    after 7.57 ms;
  - no open file left:
    connection closed without a word,
    failed after the check retried to 50 s;
  - no further thread:
    heard `HTTP/1.1 200 OK`,
    body `{}`,
    after 1.02 ms;
  - just started:
    heard `HTTP/1.1 200 OK`,
    body `{}`,
    after 67.16 ms;
  - ending and waiting:
    connection refused;
    the door closed 10.16 ms after the runner file was replaced.
- All work stuck:
  `worker-pool.ts:365-369` puts a task in the queue without a timer,
  and `worker-pool.ts:173-179` starts its timer only when a ready worker takes it.
  Both stuck workers meet their 45 s bound,
  end and are replaced (`worker-pool.ts:125-153`,
  `:78-85`,
  `:284-292`),
  and the queued new hook is answered after 44 s.
  With four FIFOs across two workers,
  four blocking opens occupy all four file threads of the Node process,
  so the replacement worker cannot become ready and a local probe heard nothing within 60 s.
  The same four file threads are held by `readWithinTheBound`'s `open(path, "r")`
  (`package/agent-harness-shared/shell-command-analyzer/src/guard-file-read.ts:141`).
- Silent or partial clients:
  each HTTP connection is read on the Node event loop and only a complete request enters a worker
  (`src/service.ts:306-314`),
  so two silent clients,
  two partial bodies and three more clients do not fill the worker pool;
  the measured new hook was answered in 7.57 ms.
- No open file left:
  the service keeps no descriptor in reserve
  and removes its only `server` error listener after listening
  (`src/service.ts:306-314`,
  `:320-323`,
  `:328-331`,
  `:348-351`),
  so a connection arriving with every descriptor below the limit held is closed without a word
  (measured 1 ms in a probe of the same state).
  The shared check makes this state by lowering the running server's soft open-file limit
  to leave four free descriptor numbers
  (`package/test-harness/a-server-always-takes-connections-rust/src/limits_of_the_running_server.rs:46`,
  `:157-164`) and opening clients until every number below it is held
  (`the_six_states.rs:488-541`);
  its single-state entry is `package/test-harness/a-server-always-takes-connections-rust/src/lib.rs:532`.
- No further thread:
  the two workers started before listening
  (`worker-pool.ts:332-349`,
  `src/service.ts:361`) answer the new hook in 1.02 ms;
  a refused replacement `Worker` start is not handled by `spawnSlot` (`worker-pool.ts:284-292`).
- Just started:
  the server waits for both workers to report ready before it listens
  (`worker-pool.ts:332-349`,
  `src/service.ts:361`),
  so a hook arriving during process start waits 67.16 ms for the answer.
- Ending while waiting:
  replacing the runner file starts retirement (`src/service.ts:234-244`),
  which closes the listener while the stuck request stays open (`src/service.ts:180-194`,
  `:225-229`);
  the door was closed 10.16 ms after the replacement,
  and the shared check accepts the refused connection for this state.
- What a tool call of a session sees in the two bad states:
  measured with installed Claude Code 2.1.358 and both hooks configured as HTTP hooks with `timeout: 10`:
  - no open file left:
    the session reports a warning `hook_no_verdict`,
    `A hook gave no usable answer, so it didn't check this action.`,
    about 9 ms after the tool call,
    and runs the Bash call unchecked;
  - all work stuck:
    the session reports a warning `hook_no_verdict`,
    `A hook didn't answer in time, so it didn't check this action.`
    after the 10 s hook timeout,
    and runs the Bash call unchecked.
  Claude Code does not fall back to a command hook in either state;
  the guardrail command entry's own 45 s refusal
  (`package/claude-code-plugin/source/src/runtime/handler-runtime.ts:29`,
  `package/claude-code-plugin/source/src/hook-entry/hook-entry-metadata.ts:75-86`)
  is not run when the HTTP hook fails.
  The other unbounded file opens found in this guard are
  `package/claude-code-plugin/source/src/handler/guardrail-poll-transcript-delta.ts:276`
  for a FIFO at `transcript_path`,
  and `package/claude-code-plugin/source/src/handler/guardrail-poll-record.ts:300`
  for a FIFO record file.
- Smallest change:
  keep one descriptor in reserve,
  answer the next client with the service's busy refusal when `EMFILE` or `ENFILE` occurs,
  attach a persistent `error` handler to `server` (`src/service.ts:320-323`),
  start a queued task's deadline timer when it enters the queue (`worker-pool.ts:365-369`),
  and open script files without waiting on a FIFO
  (`package/agent-harness-shared/shell-command-analyzer/src/guard-file-read.ts:141`).

## Pi ask-user-question answer channel

Package:
`package/pi-plugin/ask-user-question`,
the Pi extension's `createAnswerChannel`.
It opens a loopback TCP listener,
`createServer` at `src/answer-channel.ts:94` and `server.listen` at `:137-147`.
Users:
the `ask_user_question` tool and the helper program it launches in a terminal
(`src/request-external-answer.ts:223-271`).
Package state:
active (`package/pi-plugin/ask-user-question/README.md:1-12`).

- All work stuck:
  Node runs the accept loop and authentication on one event loop
  (`src/answer-channel-auth.ts:124-263`);
  with that loop stuck,
  connections wait in the kernel queue and hear nothing.
  A silent candidate no longer holds up the helper:
  each candidate authenticates in its own task
  (`src/answer-channel-auth.ts:177-219`),
  and the first valid token wins and closes the other candidates
  (`src/answer-channel.ts:176-182`;
  `src/answer-channel-auth.ts:207-209`).
- Silent or partial clients:
  each candidate gets 5 s to send its token
  (`src/answer-channel-auth.ts:18-21`,
  `:287-297`),
  is then destroyed with no byte sent
  (`src/answer-channel-auth.ts:314-321`;
  `src/answer-channel.ts:176-182`).
  At most 16 candidates wait at once
  (`src/answer-channel-auth.ts:23-28`,
  `:178-188`);
  when a new one arrives at that bound,
  the oldest waiting candidate is destroyed (`:182-186`).
- No open file left:
  `server` has an `error` listener
  (`src/answer-channel.ts:121-133`).
  An accept error while listening logs a warning and leaves the channel open
  (`:124-126`);
  a listen error rejects the wait with a plain message and its cause
  (`:128-131`),
  which reaches the tool as an ordinary failure
  (`src/request-external-answer.ts:223`,
  `src/tool.ts:163-166`).
- No further thread:
  this server starts no thread;
  it is the event loop's listener (`src/answer-channel.ts:94-147`).
  A thread refused to Node itself is not handled by any line of ours.
- Just started:
  the channel waits for the listen callback before it returns its endpoint
  (`src/answer-channel.ts:120-147`),
  and the helper is launched after that (`src/request-external-answer.ts:243-271`).
  A client connecting early is authenticated on the loop;
  before `ready` the server sends nothing,
  and it sends `ready\n` only after a valid token
  (`src/answer-channel.ts:174-177`;
  `src/helper-connection.ts:17`).
- Ending while waiting:
  once the helper authenticates,
  the listener is closed before the answer is awaited
  (`src/answer-channel.ts:178-186`,
  `:212-257`).
  Disposal destroys its sockets and closes the listener,
  awaiting only the close
  (`src/answer-channel.ts:188-193`,
  `:264-278`).
  A client cannot reach the server during that wait.
- Smallest change:
  this server's repair is its own package,
  because the shared library and check cover Unix sockets and plain threads;
  its tests are `src/answer-channel-lifecycle.unit.test.ts`
  and `src/answer-channel-listener-errors.unit.test.ts`.

## `mvm` Hyper-V relay

Package:
`package/mvm/cli` and `package/mvm/cli-rust`.
Both Hyper-V backends run the same small PowerShell-hosted C# program,
from `package/mvm/cli/src/backend/hyper-v/relay-script.ts:76-269`
and `package/mvm/cli-rust/src/hyper_v/relay_program.cs:1-193`
(included by `package/mvm/cli-rust/src/hyper_v/linux_relay.rs:229`).
It listens on a loopback port picked by the system (`package/mvm/cli-rust/src/hyper_v/relay_program.cs:14-18`),
and forwards to the guest's SSH port.
Users:
`mvm --backend hyper-v run-command`,
whose guest ssh reaches the guest through `ProxyCommand` to this port
(`package/mvm/cli-rust/src/hyper_v/linux_machine_exec.rs:169-209`,
`:297`;
`package/mvm/cli/src/backend/hyper-v/relay-session.ts:156`).
Package state:
active (`package/mvm/cli/README.md:1-10`).

- All work stuck:
  the accept loop checks `Pending`,
  accepts and starts a `Task.Run` for each client
  (`relay_program.cs:31`,
  `:53`,
  `:77`).
  With the thread pool stuck,
  clients are accepted into queued tasks and receive nothing;
  if the loop thread itself is stuck they wait in the listen queue.
  The relay writes no greeting;
  it only copies bytes to and from the guest
  (`:145-148`,
  `:178-192`).
- Silent or partial clients:
  one relay serves at most eight connections at once
  (`:5`,
  `:70-75`),
  and one above that bound is closed at once (`:70-75`).
  The guest connect is bounded by 1.5 s (`:115-136`).
  If the guest does not accept,
  the client is closed with no byte at that bound (`:117-140`).
  If the guest accepts,
  the guest's SSH banner is copied to the client even when the client is silent
  (`:145-148`,
  `:178-192`).
  A connection that carries no bytes either way for 30 s is closed
  (`:10`,
  `:143-148`,
  `:165-176`),
  while the guest ssh client passes `ServerAliveInterval=5` and `ServerAliveCountMax=3`
  (`package/mvm/cli/src/backend/hyper-v/guest-ssh.ts:125-127`;
  `package/mvm/cli-rust/src/hyper_v/linux_machine_exec.rs:204-208`),
  so a quiet live ssh command keeps bytes flowing through the relay.
- No open file left:
  `listener.Pending` and `AcceptTcpClient` catch a transient `SocketException`
  and sleep 100 ms before asking again
  (`relay_program.cs:28-69`);
  a `SocketException` whose `SocketError` says the listener is dead
  (`OperationAborted`,
  `NotSocket`,
  `InvalidArgument` or `Shutdown`),
  or an `InvalidOperationException`,
  writes a line on standard error and returns 1
  (`:35-47`,
  `:55-69`,
  `:93-105`).
  mvm forwards the relay's standard error once it has read the listening line
  (`package/mvm/cli/src/backend/hyper-v/relay-session.ts:212-258`;
  `package/mvm/cli-rust/src/hyper_v/linux_relay.rs:282-304`),
  so that line reaches mvm's standard error.
  A failure in one connection is swallowed by `HandleAsync`'s catch and its client is closed
  (`:150-157`).
- No further thread:
  `Task.Run` queues work on .NET's thread pool
  (`:77`).
  No line of ours handles a refused thread;
  queued clients wait with no byte until a thread runs,
  while the loop keeps accepting.
- Just started:
  `listener.Start` is called at `:15`
  and the port is printed at `:18`;
  mvm reads that line and starts its ssh proxy after it
  (`package/mvm/cli/src/backend/hyper-v/relay-session.ts:230-270`).
  A client connecting before the while loop starts waits in the queue;
  the relay sends nothing itself.
- Ending while waiting:
  the relay exits on idle only when no connection is active
  (`:81-85`),
  so it waits for its begun connections with the door still open and accepts new ones meanwhile;
  a new connection is forwarded as usual and gets no relay line.
  A silent connection ends at its 30 s bound,
  so it no longer keeps the relay alive for ever.
  mvm's own stop kills the process without draining
  (`package/mvm/cli-rust/src/hyper_v/linux_relay.rs:361-373`;
  `package/mvm/cli/src/backend/hyper-v/relay-session.ts:250-263`).
- Smallest change:
  handle a refused `Task.Run` and its queued clients with a refusal line,
  and move the relay's accept loop and per-connection task under the shared check.
  Tests in `package/mvm/cli/src/backend/hyper-v/relay.unit.test.ts` show the failed accept,
  the silent connection closing and the bound.

## The web hook of `package/ssg/aquati.cat`

The receiver is not a program of this repository.
The unit runs Ubuntu's `webhook` 2.8.0 on `127.0.0.1:9741`
(`package/ssg/aquati.cat/server-files-for-sysupdate/aquati.cat-sysupdate-webhook.service:20`;
`package/ssg/aquati.cat/server-files-for-sysupdate/README.md:54-67`),
with its hooks file at `.../aquati.cat-sysupdate-webhook.json`
and Caddy forwarding only GitHub's ranges to it
(`package/ssg/aquati.cat/caddy-site-block/Caddyfile:13-19`).
Users:
GitHub's release webhook of `Aquaticats/aquati.cat-builds`.
Package state:
active (`package/ssg/aquati.cat/README.md:1-6`).

The lines we own decide none of the states.
For each state the client sees what `webhook` and Caddy do,
and their source is not in this repository,
so this page makes no claim about it.
The only lines of ours are the unit,
the hooks file and the Caddy block above.
Smallest change:
either count the receiver as outside this decision,
or replace it with a program of ours that uses the shared check.

## `package/agent-wall`

`package/agent-wall` is named and that is all:
the owner keeps work on it on hold and leaves it unchanged.

## Tasks

Each task is sized to at most an hour and ends at a check that shows the server answers or refuses a client
in each state.
They are in order of how often a client meets the state.
The order rests on where the server runs and who starts it:
the systemd-activated secrets and per-command file enforcer start whenever a first client arrives,
while the firewalls,
Pi helper and relay are reached only on their own platforms or rare events.

1.  `secret` service:
    put the accept loops and their connection reads under the shared check,
    and hold a first client's question while `gather` runs by answering it or refusing it.
2.  `monochromatic-file-enforcer` server:
    done:
    the server uses the shared listening door's path address,
    greeting and handler threads,
    with a monitor thread for the idle,
    worktree and shutdown checks;
    open:
    a run waiting on the run lock has no beat,
    a silent client holds a handler thread with no timeout,
    the server passes no handler cap below the thread limit,
    and the socket file is created before its 0600 mode is set.
3.  `monochromatic-browser-selector-server`:
    done on the shared library's side:
    the library now greets,
    retries an accept error,
    reserves a descriptor for a full file table,
    and handles a silent client in its own bounded handler;
    the picker still needs its own test that starts the real server into the six states.
4.  `wfwc-svc` service pipes:
    give both pipe listeners the shared check's refusal line at the client cap and on a stuck runtime,
    and replace `thread::spawn` with a handled start.
5.  `monochromatic-git-policy-cli` commit service:
    reserve a descriptor for the accept error and answer there,
    and close the stop race where a queued commit is greeted and never answered.
6.  `monochromatic-nested-wayland-session` control socket:
    serve connections off the accepting thread in bounded conversations,
    answer busy,
    silent,
    partial,
    descriptor-exhausted,
    thread-refused and ending clients within a bound,
    and bound the wait for the loop's work while keeping the line-per-request protocol compatible.
7.  `secret open-the-door` helper:
    make its active bound and accept errors answer with a line,
    handle a refused thread and serve before the readiness byte lets the container start.
8.  `monochromatic-opened-files` Windows pipe:
    move its listener and worker hand-off onto the Windows side of the shared check once that check holds these states;
    its waiting instance,
    worker per start and busy answer are already in place.
9.  `monochromatic-opened-files` Linux bus name:
    done:
    the program's callback runs on its own delivery thread,
    a refused runtime helper thread answers alone within the bound,
    and a refused delivery thread hands the queued opens over;
    the shared check still needs its bus form.
10. `monochromatic-nested-wayland-session` private-bus services:
    done:
    `block_on_answered` catches a refused zruntime helper thread as an error naming the step,
    for connection starts and bounded steps and the launcher listener;
    the shared check still needs its bus form.
11. `monochromatic-nested-wayland-session` Wayland socket:
    bring the display socket into the shared check,
    with a Wayland-shaped greeting or a recorded exception.
12. `monochromatic-nested-wayland-session` AT Driver:
    bound the wait for the compositor's answer and handle a refused connection thread with a close line.
13. `wfwc` command elevation pipe:
    done:
    the answer read has the service message bound,
    long rule or removal work sends heartbeats,
    and a silent copy ends the command with what may have changed and where to look.
14. Pi ask-user-question answer channel:
    move its loop to authenticated candidates with a greeting or immediate refusal and add the server `error` handler.
15. `secret run` network leader:
    move its listeners and connection tasks under the shared check,
    retrying accept errors and bounding waits for the service and the name.
16. `mvm` Hyper-V relay:
    put its accept loop and per-connection task under the shared check,
    with a bound for a refused task and a refusal line.
