//! What:
//! Explaining a problem while somebody asks again and again.
//! Why:
//! The service must start anew soon,
//! or it never notices that the problem is gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('explaining a problem', () => {});
//! ```

/// What:
/// Opening a folder and its number in this process.
/// Why:
/// The path to a socket may not be long,
/// and by that number it is short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

/// What:
/// A socket for packets.
/// Why:
/// One of the doors is for HTTP/3.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSocket } from 'node:dgram';
/// ```
use std::net::UdpSocket;

/// What:
/// The number of something open.
/// Why:
/// The short path has it in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the number that `openSync` returns.
/// ```
use std::os::fd::AsRawFd;

/// What:
/// A path in a file system.
/// Why:
/// The sockets are files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// Sockets.
/// Why:
/// The doors are real ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use tokio::net::{
    TcpListener,
    UnixListener,
    UnixStream,
};

/// What:
/// The code under test.
/// Why:
/// The test opens its own doors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_MOMENT, explainForAMoment } from './from_start_to_end.ts';
/// ```
use super::{
    A_MOMENT,
    Doors,
    explain_for_a_moment,
};

/// Asks four times in each moment and never stops.
async fn keep_asking(door: &Path) {
    loop {
        let asked: UnixStream = UnixStream::connect(door).await.expect("the door is open");
        drop(asked);
        tokio::time::sleep(A_MOMENT / 4).await;
    }
}

/// It ends although somebody keeps asking.
#[tokio::test(start_paused = true)]
async fn questions_do_not_make_it_stay() {
    let folder: File = File::open(fixture("explaining")).expect("is there");
    let around: PathBuf = PathBuf::from(format!("/proc/self/fd/{}", folder.as_raw_fd()));
    let door: PathBuf = around.join("command");
    let packets: UdpSocket = UdpSocket::bind("127.0.0.1:0").expect("can be made");
    packets.set_nonblocking(true).expect("can be set");
    let doors: Doors = Doors {
        for_the_command: UnixListener::bind(&door).expect("can be made"),
        for_programs: TcpListener::bind("127.0.0.1:0").await.expect("can be made"),
        for_http3: packets,
        for_ssh: UnixListener::bind(around.join("ssh")).expect("can be made"),
    };
    let ended: bool = tokio::select! {
        () = keep_asking(&door) => false,
        in_time = tokio::time::timeout(A_MOMENT * 3, explain_for_a_moment(&doors, "a test")) => in_time.is_ok(),
    };
    assert!(ended, "it goes on for as long as somebody asks");
}
