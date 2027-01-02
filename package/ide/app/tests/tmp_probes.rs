//! Temporary probes for edge cases from the repository.
use monochromatic_empty_home as _;
use ide_app::{
    document::{
        Document,
        ReadingAffinity,
        ReadingPosition,
    },
    file_open::FileOpener,
    file_reload::{
        read_reload,
        read_source_regular,
    },
    git_ignore::{
        GlobalSource,
        IgnoreMatcher,
    },
    refresh_policy::DirectoryRefresh,
    workspace::Workspace,
};
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
    time::{
        Duration,
        Instant,
    },
};

fn fixture() -> tempfile::TempDir {
    return tempfile::Builder::new()
        .prefix("ide-probe-")
        .tempdir_in("/work/target")
        .expect("fixture");
}

#[test]
fn probe_document_edges() {
    let mut doc = Document::new("I am\r\na big cat\r\n");
    doc.select(ReadingPosition {
        anchor: 9,
        head: 9,
        viewport: 0,
        affinity: ReadingAffinity::Downstream,
    });
    let reload = doc.prepare_reload("I was\r\na big cat\r\n");
    assert!(doc.apply_reload(reload));
    println!("CRLF caret -> {:?}", doc.position());
    let mut doc = Document::new("I am a big cat\r\n");
    doc.select(ReadingPosition {
        anchor: 2,
        head: 6,
        viewport: 0,
        affinity: ReadingAffinity::Downstream,
    });
    let reload = doc.prepare_reload("I was a big cat, but now I am a human!\r\n");
    assert!(doc.apply_reload(reload));
    println!("CRLF selection -> {:?} {:?}", doc.position(), doc.selected_text());
    let mut doc = Document::new("ab\n猫c");
    doc.select(ReadingPosition {
        anchor: 4,
        head: 4,
        viewport: 0,
        affinity: ReadingAffinity::Downstream,
    });
    let reload = doc.prepare_reload("ab\n猫cd");
    assert!(doc.apply_reload(reload));
    println!("no-final-newline caret -> {:?}", doc.position());
    let base = format!("x{}\n", "a".repeat(100_000));
    let next = format!("x{}b{}\n", "a".repeat(50_000), "a".repeat(49_999));
    let mut doc = Document::new(&base);
    doc.select(ReadingPosition {
        anchor: 50_001,
        head: 50_001,
        viewport: 0,
        affinity: ReadingAffinity::Downstream,
    });
    let start = Instant::now();
    let reload = doc.prepare_reload(&next);
    assert!(doc.apply_reload(reload));
    println!("long line reload {:?} pos {:?}", start.elapsed(), doc.position());
    panic!("probe done");
}


#[test]
fn probe_build_open() {
    let build = Path::new("/work/BUILD");
    if !build.exists() {
        println!("no /work/BUILD");
        return;
    }
    let bytes = fs::metadata(build).expect("metadata").len();
    let start = Instant::now();
    let (source, _file) = read_source_regular(build).expect("read BUILD");
    println!("read BUILD {} bytes in {:?}, chars {}", bytes, start.elapsed(), source.chars().count());
    let mut document = Document::new("");
    let start = Instant::now();
    let reload = read_reload(&document, build).expect("reload").expect("changed");
    println!("prepare reload from empty in {:?}", start.elapsed());
    assert!(document.apply_reload(reload));
    let mut changed = source.clone();
    changed.push_str("# changed\n");
    let fixture = fixture();
    let path = fixture.path().join("BUILD");
    fs::write(&path, &changed).expect("write changed");
    let start = Instant::now();
    let reload = read_reload(&document, &path).expect("reload changed").expect("changed");
    println!("prepare reload with change in {:?}", start.elapsed());
    assert!(document.apply_reload(reload));
    let workspace = Workspace::new(Path::new("/work")).expect("workspace");
    let mut opener = FileOpener::new(workspace).expect("opener");
    let start = Instant::now();
    opener.request(build.to_path_buf()).expect("request");
    loop {
        match opener.poll().expect("poll") {
            Some(opened) => {
                println!("opener BUILD in {:?}, chars {}", start.elapsed(), opened.document.text().len_chars());
                break;
            }
            None => {
                std::thread::sleep(Duration::from_millis(5));
                assert!(start.elapsed() < Duration::from_secs(30), "opener timeout");
            }
        }
    }
    panic!("probe done");
}


#[test]
fn probe_large_folder() {
    let fixture = fixture();
    let root = fixture.path();
    fs::create_dir(root.join(".git")).expect("git");
    let patterns = fs::read_to_string("/work/.gitignore").expect("gitignore");
    fs::write(root.join(".gitignore"), &patterns).expect("write gitignore");
    let folder = root.join("many");
    fs::create_dir(&folder).expect("many");
    for i in 0..5000 {
        let name = if i % 3 == 0 { format!("file{i}.rs") } else if i % 3 == 1 { format!("file{i}.log") } else { format!("file{i}.tmp") };
        fs::write(folder.join(name), "x").expect("file");
    }
    let workspace = Workspace::new(root).expect("workspace");
    let start = Instant::now();
    let entries = workspace.list(Path::new("many")).expect("list many");
    println!("list 5000 entries in {:?}, first {} last {}", start.elapsed(), entries.first().map(|e| e.name.to_string_lossy()).unwrap_or_default(), entries.last().map(|e| e.name.to_string_lossy()).unwrap_or_default());
    let mut matcher = IgnoreMatcher::new(GlobalSource::File(None));
    let start = Instant::now();
    let answer = matcher.evaluate(&folder, &entries);
    println!("ignore evaluate 5000 entries ({} pattern lines) cold in {:?}, ignored {}", patterns.lines().count(), start.elapsed(), answer.names.len());
    let start = Instant::now();
    let answer2 = matcher.evaluate(&folder, &entries);
    println!("ignore warm in {:?}, ignored {}", start.elapsed(), answer2.names.len());
    let mut shown: Vec<PathBuf> = Vec::new();
    for i in 0..120 { shown.push(root.join(format!("f{i}"))); }
    let watched: std::collections::BTreeSet<PathBuf> = shown.iter().cloned().collect();
    let mut refresh = DirectoryRefresh::default();
    let now = Instant::now();
    let mut picked = 0usize;
    for tick in 0..1000u64 {
        let t = now + Duration::from_millis(20 * tick);
        refresh.start_sweep_if_due(&shown, t);
        while refresh.next(&shown, &watched, t).is_some() { picked += 1; }
    }
    println!("schedule picked {} over 1000 ticks", picked);
    panic!("probe done");
}


#[test]
fn probe_linked_worktree_git() {
    let fixture = fixture();
    let main = fixture.path().join("main");
    fs::create_dir(&main).expect("main");
    let init = std::process::Command::new("git").args(["init", "--quiet"]).current_dir(&main).status().expect("git init");
    assert!(init.success());
    let main_canon = main.canonicalize().expect("canon");
    fs::write(main_canon.join(".gitignore"), "*.log\nignored.txt\n").expect("gitignore");
    fs::create_dir_all(main_canon.join(".git/info")).expect("info");
    fs::write(main_canon.join(".git/info/exclude"), "shared.txt\n").expect("exclude");
    fs::write(main_canon.join("base.rs"), "x").expect("base");
    let add = std::process::Command::new("git").args(["worktree", "add", "--quiet", "-b", "wt", "linked"]).current_dir(&main_canon).status().expect("worktree add");
    assert!(add.success(), "worktree add");
    let linked = main_canon.join("linked");
    for name in ["app.log", "ignored.txt", "shared.txt", "base.rs", "sub/x.rs", "sub/y.log"] {
        let p = linked.join(name);
        fs::create_dir_all(p.parent().expect("parent")).expect("dir");
        fs::write(&p, "x").expect("file");
    }
    let workspace = Workspace::new(&linked).expect("workspace linked");
    let mut matcher = IgnoreMatcher::new(GlobalSource::File(None));
    let entries = workspace.list(Path::new("")).expect("list");
    let answer = matcher.evaluate(workspace.root(), &entries);
    let matcher_names: Vec<String> = answer.names.iter().map(|n| n.to_string_lossy().into_owned()).collect();
    println!("linked root matcher ignored: {:?}", matcher_names);
    let mut child = std::process::Command::new("git").args(["check-ignore", "--no-index", "-z", "--stdin"]).current_dir(&linked).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("git");
    use std::io::Write;
    let mut input = Vec::new();
    for entry in &entries {
        input.extend_from_slice(entry.name.to_string_lossy().as_bytes());
        if entry.is_directory { input.push(b'/'); }
        input.push(0);
    }
    child.stdin.take().expect("stdin").write_all(&input).expect("write");
    let out = child.wait_with_output().expect("wait");
    let git_names: Vec<String> = out.stdout.split(|b| *b == 0).filter(|c| !c.is_empty()).map(|c| String::from_utf8_lossy(c).trim_end_matches('/').to_string()).collect();
    println!("linked root git ignored: {:?} status {:?} stderr {}", git_names, out.status, String::from_utf8_lossy(&out.stderr));
    panic!("probe done");
}
