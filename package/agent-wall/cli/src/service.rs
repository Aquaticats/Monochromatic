//! Account-local transport.
//! The socket and database have private parent directories.
//! The server holds the lock for its lifetime so a losing starter cannot unlink a live socket.
use crate::{
    command::{
        Action,
        Caller,
        Request,
        Response,
    },
    delivery,
    history,
    hooks,
    journal,
    sessions,
    store,
};
use anyhow::{
    Context,
    Result,
    bail,
    ensure,
};
use rusqlite::{
    Connection,
    params,
};
use std::{
    env,
    fs::{
        self,
        DirBuilder,
        OpenOptions,
    },
    io::{
        BufRead,
        BufReader,
        Write,
    },
    os::unix::{
        fs::{
            DirBuilderExt,
            MetadataExt,
        },
        net::{
            UnixListener,
            UnixStream,
        },
        process::CommandExt,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
    sync::mpsc::{
        self,
        RecvTimeoutError,
    },
    thread,
    time::{
        Duration,
        Instant,
    },
};

// Owner decision in doc/decision/agent-wall.md. Only client activity resets this clock.
const IDLE: Duration = Duration::from_secs(3 * 60 * 60);
// Claude UserPromptSubmit's documented default hook timeout bounds a connection attempt.
const HOOK_WINDOW: Duration = Duration::from_secs(30);
// Reap expired sessions and notice helpers even when no client is connected.
const TICK: Duration = Duration::from_secs(1);

pub struct Paths {
    state: PathBuf,
    runtime: PathBuf,
    socket: PathBuf,
}

fn private_dir(path: &Path) -> Result<()> {
    ensure!(
        path.is_absolute(),
        "Use an absolute path for {}",
        path.display()
    );
    DirBuilder::new().recursive(true).mode(0o700).create(path)?;
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_dir()
            && meta.uid() == fs::metadata("/proc/self")?.uid()
            && meta.mode() & 0o077 == 0,
        "{} must be your own private directory (mode 0700)",
        path.display()
    );
    return Ok(());
}

impl Paths {
    pub fn private() -> Result<Self> {
        let home = PathBuf::from(env::var_os("HOME").context("Set HOME before running aw")?);
        let state = env::var_os("AW_STATE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                return env::var_os("XDG_STATE_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| return home.join(".local/state"))
                    .join("agent-wall");
            });
        let runtime = env::var_os("AW_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                return env::var_os("XDG_RUNTIME_DIR")
                    .map(PathBuf::from)
                    .map_or_else(
                        || return state.join("run"),
                        |dir| return dir.join("agent-wall"),
                    );
            });
        private_dir(&state)?;
        private_dir(&runtime)?;
        return Ok(Self {
            socket: runtime.join("aw.sock"),
            runtime,
            state,
        });
    }

    fn database(&self) -> PathBuf {
        return self.state.join("wall.sqlite");
    }
}

fn start(paths: &Paths) -> Result<()> {
    let exe = env::current_exe()?;
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths.state.join("service.log"))?;
    let mut process = Command::new(&exe);
    // Keep the calling host's provider environment and inherited pipes out of the service.
    process
        .arg("serve")
        .current_dir(&paths.state)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .env_clear()
        .env("AW_STATE_DIR", &paths.state)
        .env("AW_RUNTIME_DIR", &paths.runtime);
    for key in [
        "HOME",
        "PATH",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "AW_CODEX_WAKE",
        "LANG",
    ] {
        if let Some(value) = env::var_os(key) {
            process.env(key, value);
        }
    }
    process.spawn().context("Starting the local aw service")?;
    return Ok(());
}

fn connect(paths: &Paths) -> Result<UnixStream> {
    if let Ok(stream) = UnixStream::connect(&paths.socket) {
        return Ok(stream);
    }
    let began = Instant::now();
    start(paths)?;
    let mut pause = Duration::from_millis(1);
    loop {
        match UnixStream::connect(&paths.socket) {
            Ok(stream) => return Ok(stream),
            Err(error) if began.elapsed() >= HOOK_WINDOW => {
                return Err(error).with_context(|| {
                    return format!(
                        "Cannot reach {}. See {}",
                        paths.socket.display(),
                        paths.state.join("service.log").display()
                    );
                });
            }
            Err(_) => {
                thread::sleep(pause);
                pause = (pause * 2).min(TICK);
            }
        }
    }
}

pub fn request(
    paths: &Paths,
    action: Action,
) -> Result<Response> {
    let request = Request {
        version: env!("CARGO_PKG_VERSION").into(),
        caller: Caller::current(),
        action,
    };
    let response = exchange(paths, &request)?;
    if !response.restart {
        return Ok(response);
    }
    // Only a rejection before dispatch permits replaying a send. Lost replies never do.
    let replacement = exchange(paths, &request)?;
    ensure!(
        !replacement.restart,
        "Another version of aw is competing for this account. Use one version on PATH."
    );
    return Ok(replacement);
}

fn exchange(
    paths: &Paths,
    request: &Request,
) -> Result<Response> {
    let mut socket = if matches!(request.action, Action::Shutdown) {
        match UnixStream::connect(&paths.socket) {
            Ok(s) => s,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
                ) =>
            {
                return Ok(Response::text("Service already stopped".to_owned()));
            }
            Err(error) => return Err(error.into()),
        }
    } else {
        connect(paths)?
    };
    socket.set_read_timeout(Some(HOOK_WINDOW))?;
    socket.set_write_timeout(Some(HOOK_WINDOW))?;
    let mut bytes = serde_json::to_vec(request)?;
    bytes.push(b'\n');
    socket.write_all(&bytes)?;
    let mut line = String::new();
    BufReader::new(socket)
        .read_line(&mut line)
        .context("No reply from aw. Check aw read before retrying a send")?;
    let reply: Response = serde_json::from_str(&line)
        .context("No complete response. Check aw read before retrying")?;
    return Ok(reply);
}

fn dispatch(
    paths: &Paths,
    db: &mut Connection,
    request: Request,
) -> Result<Response> {
    let Request {
        caller,
        action,
        ..
    } = request;
    let identify = |conn: &Connection| -> Result<sessions::Sender> {
        return Ok(sessions::identify(&caller, &sessions::roster(conn)?));
    };
    let out = match action {
        Action::Send {
            targets,
            words,
        } => {
            let sender = identify(db)?;
            return store::send(db, sender, &targets, Some(&words.join(" ")), None);
        }
        Action::Notify {
            id,
            targets,
        } => {
            let sender = identify(db)?;
            return store::send(db, sender, &targets, None, Some(id));
        }
        Action::Name {
            agent,
            id,
            name,
        } => {
            let session = delivery::lookup(db, &agent, &id)?;
            ensure!(
                !name.is_empty()
                    && !name.starts_with('@')
                    && name != "everyone"
                    && !sessions::FAMILIES.contains(&name.as_str())
                    && !name.chars().any(char::is_control),
                "Choose a nonempty session name without a leading @ or a group name"
            );
            db.execute(
                "INSERT INTO names(run, alias) VALUES(?,?)
                ON CONFLICT(run) DO UPDATE SET alias=excluded.alias",
                params![session.run, name],
            )?;
            format!("Address {agent}/{id} as @{name}")
        }
        Action::Read {
            id,
            before,
            limit,
            json,
        } => history::read(db, id, before, limit, json)?,
        Action::Status {
            id,
        } => history::status(db, id)?,
        Action::Clear {
            before,
            preview,
            confirm,
        } => history::clear(db, before, preview, confirm)?,
        Action::Who {
            json,
        } => {
            let sessions = sessions::roster(db)?;
            if json {
                serde_json::to_string(&sessions)?
            } else {
                sessions
                    .iter()
                    .map(|s| format!("{}\t{}\t{}\t{}", s.agent, s.name, s.id, s.wake))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        Action::Register {
            agent,
            id,
            name,
            pid,
            wake,
        } => {
            let run = sessions::register(
                db,
                sessions::Registration {
                    agent: &agent,
                    id: &id,
                    name: name.as_deref(),
                    pid: pid.unwrap_or(sessions::parent(caller.pid)?),
                    wake: &wake,
                    endpoint: "",
                },
            )?;
            delivery::prepare_file(&paths.runtime, run)?
                .display()
                .to_string()
        }
        Action::Unregister {
            agent,
            id,
        } => {
            for s in sessions::roster(db)? {
                if s.agent == agent && s.id == id {
                    sessions::retire(db, &paths.runtime, s.run)?;
                }
            }
            String::new()
        }
        Action::Pending {
            agent,
            id,
            json,
        } => {
            let run = delivery::lookup(db, &agent, &id)?.run;
            let notices = delivery::claim(db, run, sessions::parent(caller.pid)?, false)?;
            if json {
                serde_json::to_string(&notices)?
            } else {
                notices
                    .iter()
                    .map(|n| return delivery::reference(n.id))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        Action::Ack {
            agent,
            id,
            posts,
        } => {
            delivery::ack(db, delivery::lookup(db, &agent, &id)?.run, &posts)?;
            String::new()
        }
        Action::Hook {
            agent,
            event,
            payload,
        } => return hooks::handle(db, &paths.runtime, &caller, &agent, &event, &payload),
        Action::Journal {
            args,
        } => journal::command(db, &args)?,
        Action::Shutdown => String::from("Stopped. Inbox retained."),
        Action::Serve => bail!("The server is already running"),
    };
    return Ok(Response::text(out));
}

fn reply(
    mut stream: UnixStream,
    result: Result<Response>,
) {
    let value = result.unwrap_or_else(|error| {
        return Response {
            warning: format!("aw: {error:#}"),
            failed: true,
            ..Response::default()
        };
    });
    if let Err(error) = serde_json::to_writer(&mut stream, &value) {
        eprintln!("aw: sending response: {error}");
    }
}

// Hook clients use short-lived sockets. Their registration keeps them connected
// between requests, even if a model has been quiet for the entire idle period.
fn idle_exit(
    db: &Connection,
    runtime: &Path,
    idle_since: &mut Option<Instant>,
    now: Instant,
) -> Result<bool> {
    if sessions::prune(db, runtime)? {
        *idle_since = None;
        return Ok(false);
    }
    return Ok(now.duration_since(*idle_since.get_or_insert(now)) >= IDLE);
}

pub fn serve(paths: &Paths) -> Result<()> {
    let lock = OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths.state.join("service.lock"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    let mut db = Connection::open(paths.database())?;
    store::init(&db)?;
    journal::init(&db)?;
    if paths.socket.exists() {
        fs::remove_file(&paths.socket)?;
    }
    let listener = UnixListener::bind(&paths.socket)?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for incoming in listener.incoming() {
            let stream = match incoming {
                Ok(s) => s,
                Err(error) => {
                    eprintln!("aw: accepting client: {error}");
                    break;
                }
            };
            let sender = tx.clone();
            thread::spawn(move || {
                let parsed = (|| -> Result<Request> {
                    stream.set_read_timeout(Some(HOOK_WINDOW))?;
                    stream.set_write_timeout(Some(HOOK_WINDOW))?;
                    let mut line = String::new();
                    BufReader::new(&stream).read_line(&mut line)?;
                    return Ok(serde_json::from_str(&line)?);
                })();
                match parsed {
                    Ok(message) => {
                        if sender.send((stream, message)).is_err() {
                            eprintln!("aw: service is exiting");
                        }
                    }
                    Err(error) => reply(stream, Err(error)),
                }
            });
        }
    });
    let mut signals = delivery::Signals::default();
    let mut follower = journal::Journal::default();
    let mut idle_since = Some(Instant::now());
    let mut next = Instant::now();
    loop {
        if Instant::now() >= next {
            if idle_exit(&db, &paths.runtime, &mut idle_since, Instant::now())? {
                break;
            }
            if let Err(error) = follower.tick(&mut db) {
                eprintln!("aw journal: {error:#}");
            }
            if let Err(error) = signals.tick(&db, &paths.runtime) {
                eprintln!("aw signal: {error:#}");
            }
            next = Instant::now() + TICK;
        }
        match rx.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
            Ok((stream, message)) => {
                idle_since = Some(Instant::now());
                let shutdown = matches!(message.action, Action::Shutdown);
                if shutdown || message.version != env!("CARGO_PKG_VERSION") {
                    fs::remove_file(&paths.socket)?;
                    drop(follower);
                    drop(signals);
                    drop(db);
                    drop(lock);
                    reply(
                        stream,
                        Ok(Response {
                            restart: !shutdown,
                            ..Response::text("Stopped. Inbox retained.".to_owned())
                        }),
                    );
                    return Ok(());
                }
                if let Action::Journal {
                    args: query,
                } = &message.action
                    && matches!(query.first().map(String::as_str), Some("preview" | "show"))
                {
                    let file = paths.database();
                    thread::spawn(move || {
                        let Action::Journal {
                            args,
                        } = message.action
                        else {
                            unreachable!()
                        };
                        let result = Connection::open(file)
                            .map_err(anyhow::Error::from)
                            .and_then(|mut conn| return journal::command(&mut conn, &args))
                            .map(Response::text);
                        reply(stream, result);
                    });
                    continue;
                }
                let result = sessions::prune(&db, &paths.runtime)
                    .and_then(|_| return dispatch(paths, &mut db, message));
                if let Err(error) = signals.tick(&db, &paths.runtime) {
                    eprintln!("aw signal: {error:#}");
                }
                reply(stream, result);
            }
        }
    }
    fs::remove_file(&paths.socket)?;
    return Ok(());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_agent_leaving_starts_the_full_idle_period() -> Result<()> {
        let db = Connection::open_in_memory()?;
        store::init(&db)?;
        let runtime = tempfile::tempdir()?;
        let start = Instant::now();
        let mut idle_since = Some(start);
        sessions::register(
            &db,
            sessions::Registration {
                agent: "pi",
                id: "sleigh",
                name: None,
                pid: std::process::id(),
                wake: "file",
                endpoint: "",
            },
        )?;
        let quiet = start + IDLE;
        assert!(!idle_exit(&db, runtime.path(), &mut idle_since, quiet)?);
        // Simulate a process that disappeared without a shutdown hook.
        db.execute("UPDATE sessions SET birth='gone'", [])?;
        let gone = quiet + TICK;
        assert!(!idle_exit(&db, runtime.path(), &mut idle_since, gone)?);
        assert!(sessions::roster(&db)?.is_empty());
        assert!(!idle_exit(
            &db,
            runtime.path(),
            &mut idle_since,
            gone + IDLE - TICK
        )?);
        assert!(idle_exit(
            &db,
            runtime.path(),
            &mut idle_since,
            gone + IDLE
        )?);
        return Ok(());
    }
}
