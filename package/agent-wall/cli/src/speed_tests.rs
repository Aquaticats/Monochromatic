//! What:
//!     Times the two reads on the wall's hot path at two input sizes,
//!     the live-session roster and an inbox page,
//!     and counts the SQLite statements one inbox page runs.
//! Why:
//!     Every request reads the session roster and every `aw read` renders a page of posts;
//!     work that grows faster than those inputs passes every correctness test
//!     and only slows down on a large wall or a large page.
//!     A limit in seconds cannot tell that apart from a busy computer,
//!     so the growth tests compare two sizes in turns on the thread's processor clock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // speed.unit.test.ts
//! ```

/// What:
///     `mod time_growth;` with that path compiles the shared measurement source as a module of this test program.
/// Why:
///     The other crates of this repository include it by the same path.
///     The crate's test image holds the file at that place too:
///     its build gets the folder as a context of its own (Containerfile).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/lib.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import the live-session roster under test.
/// What:
///     `sessions::roster` reads every registered session row joined with its wall alias.
/// Why:
///     Routing,
/// hooks and `aw who` call it for every request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sessions from './sessions.ts';
/// ```
use crate::sessions;
/// Import the inbox read under test and the store schema initializer.
/// What:
///     `history::read` renders one page of posts and `store::init` creates the in-memory wall tables.
/// Why:
///     The tests build an empty wall,
/// insert posts and read pages through the real query and formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as history from './history.ts';
/// import * as store from './store.ts';
/// ```
use crate::{
    history,
    store,
};
/// Import the statement trace types.
/// What:
///     `TraceEventCodes` chooses which SQLite trace events are delivered and `TraceEvent` is one delivered event.
/// Why:
///     The counted test asks SQLite how many statements a page read executes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: SQLite's trace API reports executed statements.
/// ```
use rusqlite::trace::{
    TraceEvent,
    TraceEventCodes,
};
/// Import the SQLite connection and parameter helper.
/// What:
///     `Connection` is one open wall database and `params!` binds values to its statements.
/// Why:
///     Inputs are built in memory and the counted read traces statements on the same connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// ```
use rusqlite::{
    Connection,
    params,
};
/// Import the hint that keeps the timed result from being optimised away.
/// What:
///     `black_box` makes the compiler treat its argument as used without doing anything at run time.
/// Why:
///     A read whose answer nobody touches could be skipped in an optimised build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import the shared counter the trace callback increments.
/// What:
///     `Arc` shares one counter with the callback and `AtomicUsize` increments it without a lock.
/// Why:
///     The callback is called during the read while the test thread waits for it to return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let statements = 0;
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};

/// What:
///     How many posts the smaller timed inbox page holds before the helper doubles it.
/// Why:
///     Rendering a page of this many posts takes long enough to time at the processor clock's resolution,
///     and building it inside an in-memory database stays cheap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_INBOX_POSTS = 200;
/// ```
const FIRST_INBOX_POSTS: usize = 200;

/// What:
///     How many sessions the smaller timed roster holds before the helper doubles it.
/// Why:
///     A roster row is cheap to read,
///     so the first input holds enough sessions for one run to reach the
///     measurement's shortest trusted time while staying quick to build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_LIVE_SESSIONS = 1000;
/// ```
const FIRST_LIVE_SESSIONS: usize = 1_000;

/// What:
///     The page size of the small counted read.
/// Why:
///     It is also the post count of the small inbox,
///     so that read returns its whole inbox.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALL_PAGE = 5;
/// ```
const SMALL_PAGE: u32 = 5;

/// What:
///     How many posts the large counted inbox holds and how many one full page returns.
/// Why:
///     A per-post query in the read would make the counts of the small and large pages differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGE_INBOX_POSTS = 500;
/// ```
const LARGE_INBOX_POSTS: u32 = 500;

/// What:
///     One in-memory wall database holding a number of posts and the page size that reads them all.
/// Why:
///     The timed read borrows the same database on every run and needs the matching page size beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Inbox = { db: Connection; page: number };
/// ```
struct Inbox {
    /// The wall database with its posts.
    db: Connection,
    /// How many posts one page returns.
    page: u32,
}

/// What:
///     Builds an empty in-memory wall and inserts `post_count` plain shell posts.
/// Why:
///     Building the input stays outside the timed call,
///     so only rendering the page is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inboxWithPosts(postCount: number): Inbox { ... }
/// ```
fn inbox_with_posts(post_count: u32) -> Inbox {
    let mut db = Connection::open_in_memory().expect("open an in-memory wall");
    store::init(&db).expect("create the wall schema");
    let transaction = db.transaction().expect("start one insert transaction");
    {
        let mut insert = transaction
            .prepare("INSERT INTO posts(sender,body,targets) VALUES('shell',?,'[]')")
            .expect("prepare the post insert");
        for index in 0..post_count {
            insert
                .execute([format!("post {index}")])
                .expect("insert a post");
        }
    }
    transaction.commit().expect("commit the posts");
    return Inbox {
        db,
        page: post_count,
    };
}

/// What:
///     Builds an empty in-memory wall and inserts `session_count` live session rows with wall aliases.
/// Why:
///     The roster test reads these rows through the real join without needing real host processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wallWithSessions(sessionCount: number): Connection { ... }
/// ```
fn wall_with_sessions(session_count: u32) -> Connection {
    let mut db = Connection::open_in_memory().expect("open an in-memory wall");
    store::init(&db).expect("create the wall schema");
    let transaction = db.transaction().expect("start one insert transaction");
    {
        let mut insert_session = transaction
            .prepare(
                "INSERT INTO sessions(agent,id,name,pid,birth,wake,endpoint)
                 VALUES('claude',?1,?2,?3,'boot:1','event','')",
            )
            .expect("prepare the session insert");
        let mut insert_alias = transaction
            .prepare("INSERT INTO names(run,alias) VALUES(?1,?2)")
            .expect("prepare the alias insert");
        for index in 1..=session_count {
            let id = format!("session-{index}");
            let name = format!("name-{index}");
            insert_session
                .execute(params![id, name, index])
                .expect("insert a session");
            let run = transaction.last_insert_rowid();
            insert_alias
                .execute(params![run, format!("alias-{index}")])
                .expect("insert a wall alias");
        }
    }
    transaction.commit().expect("commit the sessions");
    return db;
}

/// What:
///     Counts the SQLite statements `history::read` runs for one page and returns the page.
/// Why:
///     The statement count is what a per-post or per-inbox query regression changes,
///     and counting is exact where a clock is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countedPageRead(db: Database, page: number): [number, string] { ... }
/// ```
fn counted_page_read(
    db: &mut Connection,
    page: u32,
) -> (usize, String) {
    let statements = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&statements);
    db.trace_v2(
        TraceEventCodes::SQLITE_TRACE_STMT,
        Some(move |_event: TraceEvent<'_>| {
            counter.fetch_add(1, Ordering::Relaxed);
        }),
    )
    .expect("register the statement trace");
    let output = history::read(db, None, None, Some(page), true).expect("read a wall page");
    db.trace_v2(
        TraceEventCodes::SQLITE_TRACE_STMT,
        None::<fn(TraceEvent<'_>)>,
    )
    .expect("clear the statement trace");
    return (statements.load(Ordering::Relaxed), output);
}

/// What:
///     Times reading an inbox page as terminal text and as JSON at two page sizes.
/// Why:
///     `aw read` formats every post on a page,
///     so work per page must stay proportional to the page's length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reading a page grows with the page size', () => { ... });
/// ```
#[test]
fn reading_an_inbox_page_grows_with_the_page_size() {
    for (shape, json) in [
        ("a terminal inbox page", false),
        ("a JSON inbox page", true),
    ] {
        time_growth::assert_time_grows_linearly(
            shape,
            FIRST_INBOX_POSTS,
            |count: usize| {
                return inbox_with_posts(u32::try_from(count).expect("a page size fits in u32"));
            },
            |inbox: &mut Inbox| {
                let page = history::read(&inbox.db, None, None, Some(inbox.page), json)
                    .expect("read a wall page");
                black_box(page);
            },
        );
    }
}

/// What:
///     Times reading the session roster at two numbers of live sessions.
/// Why:
///     Every request identifies its caller through the roster,
///     so its read must stay proportional to the count of live sessions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reading the live roster grows with the number of sessions', () => { ... });
/// ```
#[test]
fn reading_the_live_roster_grows_with_the_number_of_sessions() {
    time_growth::assert_time_grows_linearly(
        "a live session roster",
        FIRST_LIVE_SESSIONS,
        |count: usize| {
            return wall_with_sessions(u32::try_from(count).expect("a session count fits in u32"));
        },
        |db: &mut Connection| {
            let roster = sessions::roster(db).expect("read the live session roster");
            black_box(roster);
        },
    );
}

/// What:
///     Checks that one inbox page read runs the same number of SQLite statements for a small and a large page
///     and for a small and a large inbox.
/// Why:
///     A query added per returned post or to walk the whole inbox would make the read's cost depend on data
///     it should not scan,
///     and this count shows that without timing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reading a page runs one statement whatever the page and inbox hold', () => { ... });
/// ```
#[test]
fn reading_a_page_runs_one_statement_whatever_the_page_and_inbox_hold() -> anyhow::Result<()> {
    let mut small_inbox = inbox_with_posts(SMALL_PAGE).db;
    let mut large_inbox = inbox_with_posts(LARGE_INBOX_POSTS).db;
    let (small_page_small_inbox, small_output) = counted_page_read(&mut small_inbox, SMALL_PAGE);
    let (small_page_large_inbox, small_page_output) =
        counted_page_read(&mut large_inbox, SMALL_PAGE);
    let (large_page_large_inbox, large_output) =
        counted_page_read(&mut large_inbox, LARGE_INBOX_POSTS);
    let small_posts: Vec<serde_json::Value> = serde_json::from_str(&small_output)?;
    let small_page_posts: Vec<serde_json::Value> = serde_json::from_str(&small_page_output)?;
    let large_posts: Vec<serde_json::Value> = serde_json::from_str(&large_output)?;
    assert_eq!(
        small_posts.len(),
        usize::try_from(SMALL_PAGE).expect("a page size fits in usize")
    );
    assert_eq!(
        small_page_posts.len(),
        usize::try_from(SMALL_PAGE).expect("a page size fits in usize")
    );
    assert_eq!(
        large_posts.len(),
        usize::try_from(LARGE_INBOX_POSTS).expect("an inbox size fits in usize")
    );
    assert_eq!(small_page_small_inbox, small_page_large_inbox);
    assert_eq!(small_page_large_inbox, large_page_large_inbox);
    return Ok(());
}
