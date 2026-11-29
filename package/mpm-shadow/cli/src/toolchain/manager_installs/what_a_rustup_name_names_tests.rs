//! Unit tests of the channel a name `rustup toolchain list` printed stands for.
//! One control per shape rustup can print,
//! plus the two names that begin with a channel and are not it.

use super::what_a_rustup_name_names::the_channel_a_listed_toolchain_names;

#[test]
fn the_names_a_real_rustup_listed_stand_for_the_channel_each_was_installed_as() {
    // What: the rows of a listing a real rustup 1.29.3 printed in a throwaway `RUSTUP_HOME` in this round's probe,
    //  each with the channel it was installed as.
    // Why: rustup names a toolchain by the channel it resolved and the host triple it built for (`src/dist/mod.rs`,
    //  `PartialToolchainDesc::resolve` and `ToolchainDesc`'s `Display`), so the channel is the name without that
    //  triple, and a date between the two belongs to the channel.
    let cases: [(&str, Option<&str>); 6] = [
        ("nightly-x86_64-unknown-linux-gnu", Some("nightly")),
        ("nightly-2026-11-16-x86_64-unknown-linux-gnu", Some("nightly-2026-11-16")),
        ("1.80.0-x86_64-unknown-linux-gnu", Some("1.80.0")),
        ("1.80.0-beta.1-x86_64-unknown-linux-gnu", Some("1.80.0-beta.1")),
        ("stable-aarch64-apple-darwin", Some("stable")),
        ("beta-x86_64-pc-windows-msvc", Some("beta")),
    ];
    for (row, channel) in cases {
        assert_eq!(
            the_channel_a_listed_toolchain_names(row).as_deref(),
            channel,
            "{row}"
        );
    }
}

#[test]
fn a_name_that_only_begins_with_a_channel_is_not_that_channel() {
    // What: the names that made a bare or numbered channel look present while another toolchain carried it
    //  (the second-pass read of `0.2.7-alpha.26`, M1).
    // Why: rustup would print a custom toolchain's own name as it is, and a custom name is not a target tuple, so it
    //  says nothing about any channel; reading it as the channel leaves the channel's own toolchain removed while
    //  the run reports that rustup still lists it.
    // What: names whose text after the channel is a version's beta tag, a malformed date, or words no target tuple
    //  is made of.
    // Why: each of them is another channel or a custom toolchain, so each must read as no channel at all rather than
    //  as the channel it begins with; a name of the shape `<channel>-<word>-<word>` is a target tuple to rustup as
    //  soon as both words are names it lists, which is why `nightly-x-y` is not in this list.
    for row in [
        "nightly-mytoolchain",
        "nightly-2026-1-07-x86_64-unknown-linux-gnu",
        "nightly-2026-11-167",
        "mytoolchain",
        "",
    ] {
        assert_eq!(the_channel_a_listed_toolchain_names(row), None, "{row:?}");
    }
    // What: the numbered channel beside a beta of it: the beta is a channel of its own, not a target of `1.80.0`.
    // Why: its own text is what a lock would name, so reading it as `1.80.0` is what left the beta's toolchain
    //  looking like the released one still installed.
    assert_eq!(
        the_channel_a_listed_toolchain_names("1.80.0-beta.1").as_deref(),
        Some("1.80.0-beta.1")
    );
}

#[test]
fn every_name_rustup_builds_a_target_tuple_out_of_is_one_alone() {
    // What: each name of the copied list, as the only part of a tuple after a channel.
    // Why: rustup accepts a tuple that holds just an arch, an os or an env, so every name in the list must be read as
    //  one; a name the list lost would make rustup's own listing row unreadable and its toolchain look absent.
    let parts: &str = include_str!("rustup_target_tuple_parts.txt");
    let mut counted: usize = 0;
    for line in parts.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let Some((kind, name)) = line.split_once(' ') else {
            panic!("{line:?} is not a part line");
        };
        assert!(
            matches!(kind, "arch" | "os" | "env"),
            "{line:?} names no part this parse knows"
        );
        assert_eq!(
            the_channel_a_listed_toolchain_names(&format!("nightly-{name}")).as_deref(),
            Some("nightly"),
            "{kind} {name}"
        );
        counted += 1;
    }
    assert!(counted > 0, "the list holds no part");
}

#[test]
fn a_channel_is_followed_by_a_hyphen_and_a_target_rustup_would_read() {
    // L3 of the second-pass read of 0.2.7-alpha.27: rustup's own parse of a toolchain name is
    // `^(channel)(?:-(YYYY-MM-DD))?(?:-(.+))?$` (`src/dist/mod.rs`, `ParsedToolchainDesc::from_str`), so a target
    // needs the hyphen before it and at least one character of its own. A version joined straight to a word
    // (`1.80.0linux`), a name ending in a hyphen (`nightly-`) and a date joined to its target
    // (`nightly-2026-11-16x86_64-unknown-linux-gnu`) are none of them a toolchain name rustup reads: they are
    // custom names, and a custom name says nothing about any channel.
    for row in [
        "1.80.0linux",
        "1.80.0x86_64-unknown-linux-gnu",
        "1.80.0-beta.1linux",
        "nightly-",
        "stable-",
        "1.80.0-",
        "1.80.0-beta.1-",
        "nightly-2026-11-16x86_64-unknown-linux-gnu",
        "nightly-2026-11-16-",
    ] {
        assert_eq!(the_channel_a_listed_toolchain_names(row), None, "{row:?}");
    }
    // The controls: the same names with the hyphen rustup's pattern needs are the channel's toolchain.
    for (row, channel) in [
        ("1.80.0-x86_64-unknown-linux-gnu", "1.80.0"),
        ("nightly-x86_64-unknown-linux-gnu", "nightly"),
        ("nightly-2026-11-16-x86_64-unknown-linux-gnu", "nightly-2026-11-16"),
    ] {
        assert_eq!(
            the_channel_a_listed_toolchain_names(row).as_deref(),
            Some(channel),
            "{row:?}"
        );
    }
}
