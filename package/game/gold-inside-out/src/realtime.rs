//! Real time for the two threads that make each picture:
//! the game's own and the one that writes the orders for the graphics card.
//! On a busy computer they would otherwise wait for their turn like any other program,
//! and a picture that is a few milliseconds late is shown a whole beat late.
//!
//! Linux desktops have a service for this,
//! RealtimeKit,
//! which sound and the desktop itself use.
//! It gives real time to threads that ask for it,
//! without any rights or settings.
//! The game asks for the lowest rank,
//! so that those two stay ahead of it.
//! Both threads sleep for most of each frame.
//! If one of them ever works for a tenth of a second without a pause,
//! it gives real time back at once,
//! long before the system would end the program for it,
//! and asks again later.
//!
//! What:
//!     Asking Linux's RealtimeKit service for real-time scheduling of the game's two picture threads,
//!     and giving it back when a thread works too long.
//!     On every other system the same names exist but do nothing.
//! Why:
//!     A picture that is a few milliseconds late waits for the next beat of the screen,
//!     and on a busy computer ordinary threads would be held up by other programs.
//!     The game keeps its real-time use safe by returning it whenever a thread runs too long.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function plug(app: App): void;
//! // export { askNow, hold, iAm, say };
//! ```
/// Import the names that Bevy's prelude offers to every program.
/// What:
///     Here the prelude brings `App`,
///     `Plugin`-free systems support through `Res`,
///     `Local`,
///     `Time`,
///     `Last`,
///     and `default`.
/// Why:
///     `ask` is a Bevy system that reads the `Realtime` resource and the real time resource,
///     and `plug` adds it to the `Last` schedule of the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Res, Local, Time, Last } from '@bevy';
/// ```
use bevy::prelude::*;

/// What:
///     `pub struct Realtime` is a Bevy resource with one boolean that says whether the game may ask for real time at all.
/// Why:
///     `--no-realtime` and recording a film turn it off,
///     and `ask` does nothing while it is false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Realtime = { value: boolean };
/// ```
/// Ask for real time at all?
#[derive(Resource, Clone, Copy)]
pub struct Realtime(/** Whether real time may be asked for. */ pub bool);

/// What:
///     `pub enum Who` names the two threads that make each picture:
///     `Game` is the game's own thread and `Draw` is the thread that writes the orders for the graphics card.
/// Why:
///     Each thread stores its Linux thread number in its own slot of `THREADS`,
///     and RealtimeKit is asked to give both threads real time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Who = 'Game' | 'Draw';
/// ```
/// Which thread is speaking.
#[derive(Clone, Copy, PartialEq)]
pub enum Who {
    /// The game's own thread.
    Game,
    /// The thread that writes the orders for the graphics card.
    Draw,
}

/// What:
///     `mod how` on systems other than Linux has the same four functions as the Linux module,
///     but they do nothing and `say` returns an empty line.
/// Why:
///     The rest of the game calls these names on every system,
///     and only Linux has the RealtimeKit service to ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Stub implementations for every platform but Linux.
/// ```
#[cfg(not(target_os = "linux"))]
mod how {
    /// What:
    ///     `fn i_am` on non-Linux systems does nothing,
    ///     since no thread number has to be remembered for a service.
    /// Why:
    ///     The drawing code calls `i_am` on every system.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function iAm(who: Who): void {}
    /// ```
    pub fn i_am(_: super::Who) {}
    /// What:
    ///     `fn ask` on non-Linux systems does nothing,
    ///     since there is no service to ask.
    /// Why:
    ///     `plug` and the tests call `ask` on every system.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function ask(): void {}
    /// ```
    pub fn ask() {}
    /// What:
    ///     `fn say` on non-Linux systems returns an empty text,
    ///     so the closing report adds no real-time note.
    /// Why:
    ///     The closing report joins the notes it gets with commas and expects an empty one to mean "say nothing".
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function say(): string { return ''; }
    /// ```
    pub fn say() -> String {
        String::new()
    }
    /// What:
    ///     `fn hold` on non-Linux systems does nothing,
    ///     since there is no real time to give back or take again.
    /// Why:
    ///     The compare mode calls it on every system when it switches ways of drawing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hold(on: boolean): void {}
    /// ```
    pub fn hold(_: bool) {}
}

/// What:
///     `mod how` on Linux is the real implementation that talks to RealtimeKit over the system D-Bus.
///     It remembers the two thread numbers,
///     asks the service for real time,
///     gives it back when a thread runs too long,
///     and reports what happened.
/// Why:
///     Only Linux has RealtimeKit and the D-Bus system bus,
///     so this whole module is compiled for Linux alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Linux-only D-Bus client for org.freedesktop.RealtimeKit1
/// ```
#[cfg(target_os = "linux")]
mod how {
    /// Import the thread names that the outer module defines.
    /// What:
    ///     `Who` is the enum that names the game thread and the drawing thread.
    /// Why:
    ///     `i_am` and `get` store each thread's number in its own slot by that name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import type { Who } from '../realtime';
    /// ```
    use super::Who;
    /// Import the reading and writing traits of the standard input and output.
    /// What:
    ///     `Read` and `Write` are Rust's standard traits for reading bytes from and writing bytes to a stream,
    ///     which bring methods like `read_exact` and `write_all` on the socket.
    /// Why:
    ///     `Bus` reads the D-Bus replies byte by byte and writes its requests through these traits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: a socket has read() and write() methods.
    /// ```
    use std::io::{Read, Write};
    /// Import the Unix domain socket stream.
    /// What:
    ///     `UnixStream` is a stream over a Unix domain socket,
    ///     a way for two programs on the same computer to send each other bytes,
    ///     the sibling of a TCP socket.
    /// Why:
    ///     The system D-Bus listens on a Unix socket at `/run/dbus/system_bus_socket`,
    ///     and `Bus` speaks its protocol directly over one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { connect } from 'node:net';
    /// ```
    use std::os::unix::net::UnixStream;
    /// Import the standard lock around one value.
    /// What:
    ///     `Mutex` is Rust's standard lock that lets threads take turns reading or writing one value.
    /// Why:
    ///     `STATE` records the outcome of the last request,
    ///     which the asking thread writes and the reporting code reads,
    ///     so one mutex guards it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // In a single-threaded JS program there is no need for a lock.
    /// ```
    use std::sync::Mutex;
    /// Import the atomic numbers and the strict memory ordering.
    /// What:
    ///     `AtomicI32` and `AtomicU32` are integers that several threads may read and write safely without a lock.
    ///     `Ordering::SeqCst` is the strictest memory ordering:
    ///     all threads see every store in one single order.
    /// Why:
    ///     `THREADS` holds the two thread numbers where the signal handler and the asking thread both read them,
    ///     and `BACK` counts how often real time was given back.
    ///     `SeqCst` is the simple default when the numbers are read across threads and a signal handler.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // SharedArrayBuffer with Atomics
    /// ```
    use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::SeqCst};
    /// Import the duration type.
    /// What:
    ///     `Duration` is a length of time in whole seconds and nanoseconds,
    ///     the sibling of `std::time::Instant`,
    ///     which is a point in time.
    /// Why:
    ///     `ask` sleeps for `Duration` lengths between retries and `Bus::open` sets socket timeouts with a `Duration`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // setTimeout(ms) and socket.setTimeout(ms)
    /// ```
    use std::time::Duration;

    /// What:
    ///     `static THREADS: [AtomicI32; 2]` holds the Linux thread numbers of the two picture threads,
    ///     one per `Who`,
    ///     with 0 meaning the thread has not reported itself yet.
    /// Why:
    ///     `i_am` stores each thread's own number and `get` reads both to ask RealtimeKit for them,
    ///     and the signal handler reads them too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const THREADS = new Int32Array(2);
    /// ```
    static THREADS: [AtomicI32; 2] = [const { AtomicI32::new(0) }; 2];
    /// How often it was given back.
    /// What:
    ///     `static BACK: AtomicU32` counts how often a thread had to give real time back.
    /// Why:
    ///     `ask` waits for it to change before asking again,
    ///     and `say` reports the count in the closing line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let BACK = 0;
    /// ```
    static BACK: AtomicU32 = AtomicU32::new(0);
    /// What:
    ///     `static STATE: Mutex<Option<Result<(), String>>>` holds the outcome of the request:
    ///     `None` before any request,
    ///     `Some(Ok(()))` when real time was granted,
    ///     and `Some(Err(message))` when the service refused it.
    /// Why:
    ///     The asking thread stores the result and `say` and `hold` read it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let STATE: { ok: true } | { ok: false; error: string } | null = null;
    /// ```
    static STATE: Mutex<Option<Result<(), String>>> = Mutex::new(None);
    /// The lowest rank.
    /// What:
    ///     `const RANK: u32 = 1` is the priority rank the game asks RealtimeKit for,
    ///     which is the lowest that the service gives.
    /// Why:
    ///     The lowest rank keeps the two picture threads ahead of other programs without taking priority over sound and the desktop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const RANK = 1;
    /// ```
    const RANK: u32 = 1;
    /// Microseconds of work without a pause after which a thread gives real time back.
    /// What:
    ///     `const ENOUGH: u64 = 100_000` is the soft limit in microseconds that a real-time thread may run without a pause before the system sends it the signal that makes `enough` give real time back.
    ///     `u64` is the unsigned 64-bit integer,
    ///     the sibling of `u32` and `usize`.
    /// Why:
    ///     The README says a thread that works for a tenth of a second without a pause gives real time back at once,
    ///     long before the system would end the program for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ENOUGH = 100_000;
    /// ```
    const ENOUGH: u64 = 100_000;

    /// What:
    ///     `pub fn i_am(who: Who)` stores the calling thread's Linux thread number in `THREADS` for `who`,
    ///     if that slot is still 0.
    /// Why:
    ///     The signal handler and the request need the number that the system uses for the thread,
    ///     which is not the same as a Rust thread id.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function iAm(who: Who): void {
    ///   if (THREADS[who] === 0) THREADS[who] = gettid();
    /// }
    /// ```
    pub fn i_am(who: Who) {
        let t = &THREADS[who as usize];
        if t.load(SeqCst) == 0 {
            // SAFETY: takes nothing and cannot fail.
            t.store(unsafe { libc::gettid() }, SeqCst);
        }
    }

    /// What:
    ///     `extern "C" fn enough` is the signal handler that the system calls when one of the threads has worked too long:
    ///     it sets both threads back to ordinary scheduling and counts the event in `BACK`.
    ///     `extern "C"` says it is called by the system with the C calling convention.
    /// Why:
    ///     The real-time limit is enforced with the `SIGXCPU` signal,
    ///     and the handler gives real time back before the system would kill the program.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function enough(): void {
    ///   for (const t of THREADS) sched_setscheduler(t, SCHED_OTHER, 0);
    ///   BACK++;
    /// }
    /// ```
    /// The system calls this when one of the threads has worked for too long.
    /// Only system calls are allowed here.
    extern "C" fn enough(_: libc::c_int) {
        for t in &THREADS {
            // SAFETY: plain numbers. An ordinary rank can always be taken.
            unsafe { libc::sched_setscheduler(t.load(SeqCst), libc::SCHED_OTHER, &libc::sched_param { sched_priority: 0 }) };
        }
        BACK.fetch_add(1, SeqCst);
    }
    /// What:
    ///     `pub fn hold(on: bool)` is the compare mode's switch:
    ///     when `on` is true it gives real time back through `enough` and subtracts the event from `BACK`,
    ///     and when `on` is false it asks for real time again if the last request succeeded.
    /// Why:
    ///     Compare mode tries the full picture with and without real time in turn,
    ///     so it has to be able to turn it off and on without restarting the game.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hold(on: boolean): void {
    ///   if (on) { enough(0); BACK--; }
    ///   else if (STATE?.ok) get();
    /// }
    /// ```
    /// For comparing:
    /// do without for a while,
    /// and take it again.
    pub fn hold(on: bool) {
        if on {
            enough(0);
            BACK.fetch_sub(1, SeqCst);
        } else if matches!(&*STATE.lock().unwrap_or_else(|e| return e.into_inner()), Some(Ok(()))) {
            let _ = std::thread::Builder::new().name("priority".into()).spawn(get);
        }
    }

    /// What:
    ///     `pub fn ask()` starts one background thread named `priority` that asks RealtimeKit for real time,
    ///     stores the outcome in `STATE`,
    ///     and asks again after five seconds each time real time was given back,
    ///     up to twelve requests.
    /// Why:
    ///     Asking over D-Bus may take a while and must not hold up the game,
    ///     and the service counts how often a program asks,
    ///     so retries are spaced and limited.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function ask(): void {
    ///   spawn(() => {
    ///     for (let times = 0; times < 12; times++) {
    ///       const got = get();
    ///       STATE = got;
    ///       if (!got.ok) return;
    ///       await waitForBackToChange();
    ///       await sleep(5000);
    ///     }
    ///   });
    /// }
    /// ```
    pub fn ask() {
        let _ = std::thread::Builder::new().name("priority".into()).spawn(|| {
            let mut times = 0;
            loop {
                let back = BACK.load(SeqCst);
                let got = get();
                let on = got.is_ok();
                *STATE.lock().unwrap_or_else(|e| return e.into_inner()) = Some(got);
                times += 1;
                // The service counts how often it is asked.
                if !on || times >= 12 {
                    return;
                }
                while BACK.load(SeqCst) == back {
                    std::thread::sleep(Duration::from_millis(500));
                }
                std::thread::sleep(Duration::from_secs(5));
            }
        });
    }

    /// What:
    ///     `fn get() -> Result<(), String>` asks RealtimeKit for real time for both known threads:
    ///     it opens the system bus,
    ///     reads the service's maximum allowed time,
    ///     installs `enough` as the `SIGXCPU` handler,
    ///     sets the thread's real-time run limit to `ENOUGH` with the system's hard limit capped by the service's,
    ///     and calls `MakeThreadRealtime` with `RANK` for each slot of `THREADS` that has a thread number.
    ///     It returns the error text when any step fails.
    /// Why:
    ///     All the pieces the system needs for safe real time are set before the service is asked,
    ///     so a real-time thread can always be stopped by the system.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function get(): Result<void, string> { ... }
    /// ```
    fn get() -> Result<(), String> {
        let mut bus = Bus::open()?;
        let most = bus.number("RTTimeUSecMax").unwrap_or(200_000).max(1000) as u64;
        // SAFETY: the numbers live until the calls are over, and the handler only makes system calls.
        unsafe {
            let mut how: libc::sigaction = std::mem::zeroed();
            how.sa_sigaction = enough as extern "C" fn(libc::c_int) as usize;
            how.sa_flags = libc::SA_RESTART;
            if libc::sigaction(libc::SIGXCPU, &how, std::ptr::null_mut()) != 0 {
                return Err("the system does not say when it is too much".into());
            }
            let mut l: libc::rlimit = std::mem::zeroed();
            libc::getrlimit(libc::RLIMIT_RTTIME, &mut l);
            l.rlim_max = l.rlim_max.min(most);
            l.rlim_cur = ENOUGH.min(l.rlim_max / 2);
            if libc::setrlimit(libc::RLIMIT_RTTIME, &l) != 0 {
                return Err("the system sets no limit for it".into());
            }
        }
        for t in &THREADS {
            let id = t.load(SeqCst);
            if id != 0 {
                bus.real_time(id as u64, RANK)?;
            }
        }
        return Ok(())
    }

    /// What:
    ///     `struct Bus` is just enough of a D-Bus client to ask one system service two things:
    ///     `way` is the socket to the system bus and `serial` is the number of the next message to send.
    /// Why:
    ///     The game needs no D-Bus library for two calls,
    ///     so it speaks the small part of the protocol by hand.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Bus = { way: Socket; serial: number };
    /// ```
    /// Just enough of D-Bus to ask one service two things.
    struct Bus {
        /// The socket to the system D-Bus.
        way: UnixStream,
        /// The number that the next message carries,
        /// which D-Bus uses to match replies to requests.
        serial: u32,
    }
    /// What:
    ///     `impl Bus` opens the system bus,
    ///     reads one property of the RealtimeKit service,
    ///     asks it for real time for one thread,
    ///     and sends one D-Bus call and reads its answer.
    /// Why:
    ///     These are the four pieces `get` needs to talk to RealtimeKit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class Bus {
    ///   static open(): Bus;
    ///   number(name: string): bigint | null;
    ///   realTime(thread: bigint, rank: number): void;
    ///   call(to, path, face, what, kinds, body): Uint8Array;
    /// }
    /// ```
    impl Bus {
        /// What:
        ///     `fn open() -> Result<Self, String>` connects to the system D-Bus socket,
        ///     authenticates as the current user with the EXTERNAL method,
        ///     starts the protocol with `BEGIN`,
        ///     and sends the `Hello` call,
        ///     and returns the ready `Bus`.
        ///     It finds the socket at `DBUS_SYSTEM_BUS_ADDRESS` or else `/run/dbus/system_bus_socket`,
        ///     and sets three-second read and write timeouts.
        /// Why:
        ///     Every D-Bus conversation starts with this handshake,
        ///     and the game must not hang if the service is slow.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// static open(): Bus | string { /* connect, AUTH EXTERNAL uid, BEGIN, Hello */ }
        /// ```
        fn open() -> Result<Self, String> {
            let at = std::env::var("DBUS_SYSTEM_BUS_ADDRESS").ok().and_then(|a| return Some(a.split(';').next()?.strip_prefix("unix:path=")?.split(',').next()?.to_string())).unwrap_or("/run/dbus/system_bus_socket".into());
            let no = |e: std::io::Error| format!("no way to the system's services ({e})");
            let mut way = UnixStream::connect(at).map_err(no)?;
            let _ = (way.set_read_timeout(Some(Duration::from_secs(3))), way.set_write_timeout(Some(Duration::from_secs(3))));
            // SAFETY: takes nothing and cannot fail.
            let me: String = unsafe { libc::geteuid() }.to_string().bytes().map(|b| format!("{b:02x}")).collect();
            way.write_all(format!("\0AUTH EXTERNAL {me}\r\n").as_bytes()).map_err(no)?;
            let mut line = Vec::new();
            while !line.ends_with(b"\r\n") && line.len() < 200 {
                let mut b = [0];
                way.read_exact(&mut b).map_err(no)?;
                line.push(b[0]);
            }
            if !line.starts_with(b"OK") {
                return Err("the system's services do not let it in".into());
            }
            way.write_all(b"BEGIN\r\n").map_err(no)?;
            let mut bus = Bus { way, serial: 0 };
            bus.call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello", "", &[])?;
            return Ok(bus)
        }
        /// What:
        ///     `fn number(&mut self, name: &str) -> Option<i64>` reads one number property of the RealtimeKit service,
        ///     such as `RTTimeUSecMax`,
        ///     and returns it,
        ///     or nothing when the service does not give one in the two forms the game reads.
        /// Why:
        ///     `get` needs the service's own maximum allowed real-time run time,
        ///     which is not the game's to decide.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// number(name: string): bigint | null {
        ///   // call Properties.Get("org.freedesktop.RealtimeKit1", name), read the i64 or i32 variant
        /// }
        /// ```
        fn number(&mut self, name: &str) -> Option<i64> {
            let mut b = Vec::new();
            text(&mut b, "org.freedesktop.RealtimeKit1");
            text(&mut b, name);
            let r = self.call("org.freedesktop.RealtimeKit1", "/org/freedesktop/RealtimeKit1", "org.freedesktop.DBus.Properties", "Get", "ss", &b).ok()?;
            // A value that says what it is: x takes eight bytes, i four.
            match r.get(1)? {
                b'x' => return Some(i64::from_le_bytes(r.get(8..16)?.try_into().ok()?)),
                b'i' => return Some(i32::from_le_bytes(r.get(4..8)?.try_into().ok()?) as i64),
                _ => return None,
            }
        }
        /// What:
        ///     `fn real_time(&mut self, thread: u64, rank: u32) -> Result<(), String>` asks the RealtimeKit service to give real-time scheduling to one thread at one rank,
        ///     through its `MakeThreadRealtime` call.
        /// Why:
        ///     `get` calls it once for each of the game's two picture threads.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// realTime(thread: bigint, rank: number): void {
        ///   this.call('org.freedesktop.RealtimeKit1', '/org/freedesktop/RealtimeKit1', 'org.freedesktop.RealtimeKit1', 'MakeThreadRealtime', 'tu', body);
        /// }
        /// ```
        fn real_time(&mut self, thread: u64, rank: u32) -> Result<(), String> {
            let mut b = thread.to_le_bytes().to_vec();
            b.extend(rank.to_le_bytes());
            return self.call("org.freedesktop.RealtimeKit1", "/org/freedesktop/RealtimeKit1", "org.freedesktop.RealtimeKit1", "MakeThreadRealtime", "tu", &b).map(drop)
        }
        /// What:
        ///     `fn call(&mut self, to, path, face, what, kinds, body) -> Result<Vec<u8>, String>` sends one D-Bus method call and waits for its reply,
        ///     skipping any other messages that arrive,
        ///     and returns the reply's body.
        ///     `to` is the service name,
        ///     `path` the object path,
        ///     `face` the interface,
        ///     `what` the method,
        ///     `kinds` the D-Bus signature of the arguments,
        ///     and `body` their encoded bytes.
        ///     An error reply becomes an error text holding the first word of its message.
        /// Why:
        ///     `open`,
        ///     `number` and `real_time` all send one request through it.
        ///     Replies longer than a megabyte or in the other byte order are refused.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// call(to, path, face, what, kinds, body): Uint8Array { ... }
        /// ```
        /// Gives what the answer holds,
        /// or what it complains about.
        fn call(&mut self, to: &str, path: &str, face: &str, what: &str, kinds: &str, body: &[u8]) -> Result<Vec<u8>, String> {
            self.serial += 1;
            let m = message(self.serial, to, path, face, what, kinds, body);
            let no = |e: std::io::Error| format!("no answer from {to} ({e})");
            self.way.write_all(&m).map_err(no)?;
            loop {
                let mut head = [0; 16];
                self.way.read_exact(&mut head).map_err(no)?;
                let little = head[0] == b'l';
                let n = |b: &[u8]| return if little { u32::from_le_bytes(b.try_into().expect("a D-Bus number is four bytes")) } else { u32::from_be_bytes(b.try_into().expect("a D-Bus number is four bytes")) } as usize;
                let (len, fields) = (n(&head[4..8]), n(&head[12..16]));
                if !little || len + fields > 1 << 20 {
                    return Err(format!("{to} answers in a way that the game does not read"));
                }
                let mut rest = vec![0; fields.next_multiple_of(8) + len];
                self.way.read_exact(&mut rest).map_err(no)?;
                let answer = rest.split_off(fields.next_multiple_of(8));
                match head[1] {
                    2 => return Ok(answer),
                    // The complaint is the first text in it.
                    3 => return Err(answer.get(4..).map_or(String::new(), |b| return String::from_utf8_lossy(b.split(|c| return *c == 0).next().unwrap_or(b)).into_owned())),
                    // News that nobody asked for.
                    _ => {}
                }
            }
        }
    }
    /// What:
    ///     `fn pad(b: &mut Vec<u8>, to: usize)` grows the byte buffer `b` with zero bytes until its length is a multiple of `to`.
    ///     `Vec<u8>` is a growable list of bytes,
    ///     the sibling of a fixed array `[u8; N]`,
    ///     and `&mut` lends it to the function so it can change it.
    /// Why:
    ///     D-Bus aligns each field to 4 or 8 bytes,
    ///     and the padding bytes are zeros.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function pad(b: number[], to: number): void {
    ///   while (b.length % to !== 0) b.push(0);
    /// }
    /// ```
    fn pad(b: &mut Vec<u8>, to: usize) {
        b.resize(b.len().next_multiple_of(to), 0);
    }
    /// What:
    ///     `fn text(b: &mut Vec<u8>, s: &str)` writes one D-Bus string into the buffer `b`:
    ///     pad to four bytes,
    ///     the length in four little-endian bytes,
    ///     the text,
    ///     and a zero byte.
    ///     `&str` is a borrowed text slice,
    ///     the sibling of the owned `String`.
    /// Why:
    ///     D-Bus strings always carry their length and end with a zero,
    ///     and the header fields and the property names are all strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function text(b: number[], s: string): void {
    ///   pad(b, 4);
    ///   // write u32le byte length, utf8 bytes, 0
    /// }
    /// ```
    fn text(b: &mut Vec<u8>, s: &str) {
        pad(b, 4);
        b.extend((s.len() as u32).to_le_bytes());
        b.extend(s.as_bytes());
        b.push(0);
    }
    /// What:
    ///     `fn message(serial, to, path, face, what, kinds, body) -> Vec<u8>` builds the complete bytes of one D-Bus method call message:
    ///     the header with the path,
    ///     interface,
    ///     method,
    ///     destination and optional argument signature fields,
    ///     then padding to eight bytes and the body.
    /// Why:
    ///     `Bus::call` sends what this returns,
    ///     and the unit tests check its padding and length fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function message(serial, to, path, face, what, kinds, body): Uint8Array { ... }
    /// ```
    fn message(serial: u32, to: &str, path: &str, face: &str, what: &str, kinds: &str, body: &[u8]) -> Vec<u8> {
        let mut f = Vec::new();
        for (code, kind, s) in [(1, b'o', path), (2, b's', face), (3, b's', what), (6, b's', to)] {
            pad(&mut f, 8);
            f.extend([code, 1, kind, 0]);
            text(&mut f, s);
        }
        if !kinds.is_empty() {
            pad(&mut f, 8);
            f.extend([8, 1, b'g', 0, kinds.len() as u8]);
            f.extend(kinds.as_bytes());
            f.push(0);
        }
        let mut m = vec![b'l', 1, 0, 1];
        m.extend((body.len() as u32).to_le_bytes());
        m.extend(serial.to_le_bytes());
        m.extend((f.len() as u32).to_le_bytes());
        m.extend(f);
        pad(&mut m, 8);
        m.extend(body);
        return m
    }

    /// What:
    ///     `pub fn say() -> String` gives the one line that the closing report puts after its frame counts:
    ///     "without real time" before any request or after a refusal with its reason,
    ///     "with real time" when it holds,
    ///     or a line saying that real time held and was given back N times for a long piece of work.
    /// Why:
    ///     The README says the game prints how its frames came when it closes,
    ///     and whether real time was in use belongs to that.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function say(): string {
    ///   if (!STATE) return 'without real time';
    ///   if (!STATE.ok) return `without real time, because it was refused: ${STATE.error}`;
    ///   return BACK === 0 ? 'with real time' : `with real time, given back ${BACK} times for a long piece of work`;
    /// }
    /// ```
    /// For the lines at the end.
    pub fn say() -> String {
        match (&*STATE.lock().unwrap_or_else(|e| return e.into_inner()), BACK.load(SeqCst)) {
            (None, _) => return "without real time".into(),
            (Some(Err(e)), _) => return format!("without real time, because it was refused: {e}"),
            (Some(Ok(())), 0) => return "with real time".into(),
            (Some(Ok(())), n) => return format!("with real time, given back {n} times for a long piece of work"),
        }
    }

    /// Import the tests of this module.
    /// What:
    ///     `mod tests` is the module that holds the unit test of the Linux D-Bus message layout,
    ///     and the `#[path]` attribute takes it from the separate file `realtime/how/realtime_tests.rs`.
    ///     It is compiled only in test builds,
    ///     as `#[cfg(test)]` says.
    /// Why:
    ///     The test lives in its own file beside the module,
    ///     so the code file stays short and the test is built only by the test task.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // realtime/how/realtime_tests.ts beside the module
    /// ```
    #[cfg(test)]
    #[path = "realtime_tests.rs"]
    mod tests;
}
/// What:
///     `pub use how::{ask as ask_now, hold, i_am, say};` re-exports the Linux or stub implementations under the names the rest of the game and the tests use.
///     `ask` is exported as `ask_now` so it does not clash with the Bevy system `ask` below,
///     which is the one the game calls.
/// Why:
///     The drawing thread and the closing report call these names without a platform check,
///     and the hitches tool calls `ask_now` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ask as askNow, hold, iAm, say } from './how';
/// ```
pub use how::{ask as ask_now, hold, i_am, say};

/// What:
///     `fn ask` is the Bevy system that asks for real time once the game runs smoothly:
///     after sixty frames in a row each shorter than 0.05 seconds it calls `how::ask` once,
///     and it records the game thread's number first.
/// Why:
///     Loading takes longer than real time allows,
///     so the request waits until the first sixty frames came quickly,
///     and it is made only once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(on: Res<Realtime>, time: Res<Time<Real>>, good: Local<number>, asked: Local<boolean>) {
///   iAm(Who.Game);
///   if (asked.value || !on.value) return;
///   good.value = time.deltaSecs() < 0.05 ? good.value + 1 : 0;
///   if (good.value >= 60) { asked.value = true; how.ask(); }
/// }
/// ```
/// Ask once the game runs smoothly:
/// loading takes longer than real time allows.
fn ask(on: Res<Realtime>, time: Res<Time<bevy::time::Real>>, mut good: Local<u32>, mut asked: Local<bool>) {
    i_am(Who::Game);
    if *asked || !on.0 {
        return;
    }
    *good = if time.delta_secs() < 0.05 { *good + 1 } else { 0 };
    if *good >= 60 {
        *asked = true;
        how::ask();
    }
}

/// What:
///     `pub fn plug(app: &mut App)` inserts the `Realtime` resource switched on and adds the `ask` system to the `Last` schedule of the app.
/// Why:
///     `start::app` calls it so every game gets the real-time request without another call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void {
///   app.insertResource(new Realtime(true));
///   app.addSystems(Last, ask);
/// }
/// ```
pub fn plug(app: &mut App) {
    app.insert_resource(Realtime(true)).add_systems(Last, ask);
}
