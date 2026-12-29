//! Real time for the two threads that make each picture:
//! the game's own and the one that writes the orders
//! for the graphics card.
//! On a busy computer they would otherwise wait for their turn like any other program,
//! and a picture that is a few milliseconds late is shown a whole beat late.
//!
//! Linux desktops have a service for this,
//! RealtimeKit,
//! which sound and the desktop itself use.
//! It gives real
//! time to threads that ask for it,
//! without any rights or settings.
//! The game asks for the lowest rank,
//! so that
//! those two stay ahead of it.
//! Both threads sleep for most of each frame.
//! If one of them ever works for a
//! tenth of a second without a pause,
//! it gives real time back at once,
//! long before the system would end the
//! program for it,
//! and asks again later.
use bevy::prelude::*;

/// Ask for real time at all?
#[derive(Resource, Clone, Copy)]
pub struct Realtime(pub bool);

/// Which thread is speaking.
#[derive(Clone, Copy, PartialEq)]
pub enum Who {
    Game,
    Draw,
}

#[cfg(not(target_os = "linux"))]
mod how {
    pub fn i_am(_: super::Who) {}
    pub fn ask() {}
    pub fn say() -> String {
        String::new()
    }
    pub fn hold(_: bool) {}
}

#[cfg(target_os = "linux")]
mod how {
    use super::Who;
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::SeqCst};
    use std::time::Duration;

    static THREADS: [AtomicI32; 2] = [const { AtomicI32::new(0) }; 2];
    /// How often it was given back.
    static BACK: AtomicU32 = AtomicU32::new(0);
    static STATE: Mutex<Option<Result<(), String>>> = Mutex::new(None);
    /// The lowest rank.
    const RANK: u32 = 1;
    /// Microseconds of work without a pause after which a thread gives real time back.
    const ENOUGH: u64 = 100_000;

    pub fn i_am(who: Who) {
        let t = &THREADS[who as usize];
        if t.load(SeqCst) == 0 {
            // SAFETY: takes nothing and cannot fail.
            t.store(unsafe { libc::gettid() }, SeqCst);
        }
    }

    /// The system calls this when one of the threads has worked for too long.
    /// Only system calls are allowed here.
    extern "C" fn enough(_: libc::c_int) {
        for t in &THREADS {
            // SAFETY: plain numbers. An ordinary rank can always be taken.
            unsafe { libc::sched_setscheduler(t.load(SeqCst), libc::SCHED_OTHER, &libc::sched_param { sched_priority: 0 }) };
        }
        BACK.fetch_add(1, SeqCst);
    }
    /// For comparing:
    /// do without for a while,
    /// and take it again.
    pub fn hold(on: bool) {
        if on {
            enough(0);
            BACK.fetch_sub(1, SeqCst);
        } else if matches!(&*STATE.lock().unwrap_or_else(|e| e.into_inner()), Some(Ok(()))) {
            let _ = std::thread::Builder::new().name("priority".into()).spawn(get);
        }
    }

    pub fn ask() {
        let _ = std::thread::Builder::new().name("priority".into()).spawn(|| {
            let mut times = 0;
            loop {
                let back = BACK.load(SeqCst);
                let got = get();
                let on = got.is_ok();
                *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(got);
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
        Ok(())
    }

    /// Just enough of D-Bus to ask one service two things.
    struct Bus {
        way: UnixStream,
        serial: u32,
    }
    impl Bus {
        fn open() -> Result<Self, String> {
            let at = std::env::var("DBUS_SYSTEM_BUS_ADDRESS").ok().and_then(|a| Some(a.split(';').next()?.strip_prefix("unix:path=")?.split(',').next()?.to_string())).unwrap_or("/run/dbus/system_bus_socket".into());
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
            Ok(bus)
        }
        fn number(&mut self, name: &str) -> Option<i64> {
            let mut b = Vec::new();
            text(&mut b, "org.freedesktop.RealtimeKit1");
            text(&mut b, name);
            let r = self.call("org.freedesktop.RealtimeKit1", "/org/freedesktop/RealtimeKit1", "org.freedesktop.DBus.Properties", "Get", "ss", &b).ok()?;
            // A value that says what it is: x takes eight bytes, i four.
            match r.get(1)? {
                b'x' => Some(i64::from_le_bytes(r.get(8..16)?.try_into().ok()?)),
                b'i' => Some(i32::from_le_bytes(r.get(4..8)?.try_into().ok()?) as i64),
                _ => None,
            }
        }
        fn real_time(&mut self, thread: u64, rank: u32) -> Result<(), String> {
            let mut b = thread.to_le_bytes().to_vec();
            b.extend(rank.to_le_bytes());
            self.call("org.freedesktop.RealtimeKit1", "/org/freedesktop/RealtimeKit1", "org.freedesktop.RealtimeKit1", "MakeThreadRealtime", "tu", &b).map(drop)
        }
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
                let n = |b: &[u8]| if little { u32::from_le_bytes(b.try_into().unwrap()) } else { u32::from_be_bytes(b.try_into().unwrap()) } as usize;
                let (len, fields) = (n(&head[4..8]), n(&head[12..16]));
                if !little || len + fields > 1 << 20 {
                    return Err(format!("{to} answers in a way that the game does not read"));
                }
                let mut rest = vec![0; fields.next_multiple_of(8) + len];
                self.way.read_exact(&mut rest).map_err(no)?;
                let body = rest.split_off(fields.next_multiple_of(8));
                match head[1] {
                    2 => return Ok(body),
                    // The complaint is the first text in it.
                    3 => return Err(body.get(4..).map_or(String::new(), |b| String::from_utf8_lossy(b.split(|c| *c == 0).next().unwrap_or(b)).into_owned())),
                    // News that nobody asked for.
                    _ => {}
                }
            }
        }
    }
    fn pad(b: &mut Vec<u8>, to: usize) {
        b.resize(b.len().next_multiple_of(to), 0);
    }
    fn text(b: &mut Vec<u8>, s: &str) {
        pad(b, 4);
        b.extend((s.len() as u32).to_le_bytes());
        b.extend(s.as_bytes());
        b.push(0);
    }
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
        m
    }

    /// For the lines at the end.
    pub fn say() -> String {
        match (&*STATE.lock().unwrap_or_else(|e| e.into_inner()), BACK.load(SeqCst)) {
            (None, _) => "without real time".into(),
            (Some(Err(e)), _) => format!("without real time, because it was refused: {e}"),
            (Some(Ok(())), 0) => "with real time".into(),
            (Some(Ok(())), n) => format!("with real time, given back {n} times for a long piece of work"),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_message_is_laid_out_as_the_rules_say() {
            let m = message(2, "org.freedesktop.RealtimeKit1", "/org/freedesktop/RealtimeKit1", "org.freedesktop.RealtimeKit1", "MakeThreadRealtime", "tu", &[1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
            let fields = u32::from_le_bytes(m[12..16].try_into().unwrap()) as usize;
            assert_eq!((m[0], m[1], m[3]), (b'l', 1, 1));
            assert_eq!(u32::from_le_bytes(m[4..8].try_into().unwrap()), 12);
            // The numbers begin at a multiple of eight, right after the names.
            assert_eq!(m.len(), (16 + fields).next_multiple_of(8) + 12);
            assert_eq!(m[m.len() - 12], 1);
        }
    }
}
pub use how::{ask as ask_now, hold, i_am, say};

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

pub fn plug(app: &mut App) {
    app.insert_resource(Realtime(true)).add_systems(Last, ask);
}
