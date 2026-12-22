//! What:
//! an inert stand-in for the guest programs the start-probe driver runs.
//! Why:
//! tests exercise real command construction and logs without a guest.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::exit;

fn basename(value: &str) -> String {
    return Path::new(value)
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_else(|| return value.to_owned());
}

fn json_escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    return out;
}

fn trace(program: &str, args: &[String]) {
    let Some(path) = std::env::var_os("CHECK_GUEST_START_PROBE_TRACE") else {
        return;
    };
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let mut words: Vec<String> = vec![program.to_owned()];
    words.extend(args.iter().cloned());
    let encoded: Vec<String> = words
        .iter()
        .map(|word| return format!("\"{}\"", json_escape(word.as_str())))
        .collect();
    let _ = writeln!(file, "[{}]", encoded.join(","));
}

fn controls_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("CHECK_GUEST_START_PROBE_CONTROLS") {
        return PathBuf::from(dir);
    }
    return PathBuf::from(".");
}

fn control_path(name: &str) -> PathBuf {
    return controls_dir().join(name);
}

fn control_text(name: &str) -> Option<String> {
    return fs::read_to_string(control_path(name)).ok();
}

fn control_status(name: &str, fallback: i32) -> i32 {
    let Some(text) = control_text(name) else {
        return fallback;
    };
    return text.trim().parse::<i32>().unwrap_or(fallback);
}

fn last_line(text: &str) -> String {
    let trimmed: &str = text.strip_suffix('\n').unwrap_or(text);
    return trimmed.rsplit('\n').next().unwrap_or("").to_owned();
}

fn arm_name(script: &str) -> &'static str {
    if script.contains("GREEN done") {
        return "green";
    }
    if script.contains("NO-CONFIGURATION done") {
        return "no-configuration";
    }
    if script.contains("M1 key control done") {
        return "m1-key";
    }
    if script.contains("M1 read-write control done") {
        return "m1-read-write";
    }
    if script.contains("M2 controls done") {
        return "m2-controls";
    }
    if script.contains("M3 kill matrix done") {
        return "m3-kill";
    }
    if script.contains("M7 scan arms done") {
        return "m7-scan";
    }
    if script.contains("M9 fixture done") {
        return "m9-busy";
    }
    if script.contains("SKIP done") {
        return "gate-skip";
    }
    if script.contains("TIMING done") {
        return "timings";
    }
    if script.contains("BOOT-FIRST done") {
        return "timings-boot-first";
    }
    if script.contains("RED the arm did not meet") {
        return "red";
    }
    if script.contains("zpool create -f -o cachefile=none") {
        return "probe-dataset";
    }
    return "guest-other";
}

fn next_poll_status() -> i32 {
    let Some(text) = control_text("poll-statuses") else {
        return control_status("true.status", 0);
    };
    if text.trim() == "all-nonzero" {
        return 1;
    }
    let statuses: Vec<i32> = text
        .lines()
        .filter(|line| return !line.trim().is_empty())
        .map(|line| return line.trim().parse::<i32>().unwrap_or(1))
        .collect();
    if statuses.is_empty() {
        return 0;
    }
    let count_path: PathBuf = control_path("poll-count");
    let index: usize = fs::read_to_string(count_path.as_path())
        .ok()
        .and_then(|value| return value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let _ = fs::write(count_path.as_path(), format!("{}\n", index + 1));
    let at: usize = if index < statuses.len() {
        index
    } else {
        statuses.len() - 1
    };
    return statuses[at];
}

fn handle_mvm(args: &[String]) {
    let Some(at) = args
        .iter()
        .position(|word| return word == "push" || word == "pull" || word == "exec" || word == "list")
    else {
        exit(0);
    };
    let subcommand: &str = args[at].as_str();
    if subcommand == "push" {
        if let Some(output) = control_text("push.stdout") {
            print!("{output}");
        }
        exit(control_status("push.status", 0));
    }
    if subcommand == "list" {
        if let Some(output) = control_text("list.stdout") {
            print!("{output}");
        }
        exit(control_status("list.status", 0));
    }
    if subcommand == "pull" {
        let source: String = args.get(at + 2).cloned().unwrap_or_default();
        let destination: String = args.get(at + 3).cloned().unwrap_or_default();
        let base: String = basename(source.as_str());
        let status: i32 = control_status(
            format!("pull-{base}.status").as_str(),
            control_status("pull.status", 0),
        );
        if status != 0 {
            exit(status);
        }
        let source_control: PathBuf = control_path(base.as_str());
        if !source_control.exists() {
            exit(1);
        }
        if fs::copy(source_control.as_path(), destination.as_str()).is_err() {
            exit(1);
        }
        let _ = fs::set_permissions(destination.as_str(), fs::Permissions::from_mode(0o644));
        exit(0);
    }
    let after: &[String] = match args[at..].iter().position(|word| return word == "--") {
        Some(position) => &args[at + position + 1..],
        None => exit(0),
    };
    if after.first().map(|word| return word.as_str()) == Some("systemctl") {
        if let Some(output) = control_text("reboot.stdout") {
            print!("{output}");
        }
        exit(control_status("reboot.status", 0));
    }
    if after.first().map(|word| return word.as_str()) == Some("true") {
        exit(next_poll_status());
    }
    let last: String = after.last().cloned().unwrap_or_default();
    if last.ends_with(".launch.sh") {
        let base: String = basename(last.as_str());
        let log: &str = base.strip_suffix(".launch.sh").unwrap_or(&base);
        exit(control_status(
            format!("{log}.launcher-status").as_str(),
            0,
        ));
    }
    if after.iter().any(|word| return word == "tail")
        && after.iter().any(|word| return word == "--lines=1")
    {
        let base: String = basename(last.as_str());
        if let Some(text) = control_text(base.as_str()) {
            println!("{}", last_line(text.as_str()));
            exit(0);
        }
        exit(1);
    }
    if after.iter().any(|word| return word == "test")
        && after.iter().any(|word| return word == "-e")
    {
        let base: String = basename(last.as_str());
        exit(control_status(format!("{base}.test").as_str(), 1));
    }
    if after.iter().any(|word| return word == "install")
        && after.iter().any(|word| return word == "--directory")
    {
        if let Some(output) = control_text("shared-folder.stdout") {
            print!("{output}");
        }
        exit(control_status("shared-folder.status", 0));
    }
    let script: String = after.join(" ");
    let category: &str = arm_name(script.as_str());
    if let Some(output) = control_text(format!("exec-{category}.stdout").as_str())
        .or_else(|| return control_text("exec.stdout"))
    {
        print!("{output}");
    }
    let status: i32 = control_status(
        format!("exec-{category}.status").as_str(),
        control_status("exec.status", 0),
    );
    exit(status);
}

fn handle_node(args: &[String]) {
    let step: String = args.get(1).cloned().unwrap_or_default();
    if let Some(output) = control_text(format!("{step}.node-stdout").as_str()) {
        print!("{output}");
    }
    if let Some(text) = control_text(format!("{step}.node-stderr").as_str()) {
        eprint!("{text}");
    }
    exit(control_status(format!("{step}.node-status").as_str(), 0));
}

fn handle_tar(args: &[String]) {
    if let Some(at) = args.iter().position(|word| return word == "--file")
        && let Some(path) = args.get(at + 1)
    {
        let _ = fs::write(path.as_str(), b"inert archive\n");
        let _ = fs::set_permissions(path.as_str(), fs::Permissions::from_mode(0o644));
    }
    if let Some(output) = control_text("tar.stdout") {
        print!("{output}");
    }
    exit(control_status("tar.status", 0));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let program: String = basename(args.first().map(|value| return value.as_str()).unwrap_or(""));
    let rest: &[String] = if args.is_empty() { &args[..] } else { &args[1..] };
    trace(program.as_str(), rest);
    if program == "mvm" {
        handle_mvm(rest);
    }
    if program == "node" {
        handle_node(rest);
    }
    if program == "tar" {
        handle_tar(rest);
    }
    if program == "python3" {
        exit(control_status("python3.status", 0));
    }
    exit(0);
}
