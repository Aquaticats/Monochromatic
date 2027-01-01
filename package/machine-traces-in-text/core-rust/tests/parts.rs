//! Controls for the line classifiers and branch-text readers the branch scan uses.

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the public functions this test calls.
use monochromatic_machine_traces_in_text::{
    RefusingClass,
    ScanLocation,
    ScannedText,
    added_lines_in,
    class_report_of,
    commit_message_lines_in,
    count_of_class,
    findings_in,
    format_finding,
    holds_a_live_name,
    holds_a_machine_identifier_word,
    holds_a_project_or_account_shape,
    holds_ipv4_address,
    holds_ipv6_address,
    holds_key_material,
    identifier_shapes_in,
    is_a_listing_line,
    kept_listings_in,
    new_file_names_in,
    read_report_of,
    refusing_classes_in_line,
    tree_label_places_in,
};

/// Join parts into one made-up value,
/// so this file holds none of the shapes whole.
fn joined(
    parts: &[&str],
    separator: &str,
) -> String {
    return parts.join(separator);
}

/// Return the class names one evidence line holds.
fn classes_in_evidence(
    line: &str,
    live_names: &[String],
) -> Vec<String> {
    let classes = refusing_classes_in_line(line, live_names, "doc/evidence.md");
    return classes
        .iter()
        .map(|class| return String::from(class.as_str()))
        .collect();
}

/// Build a row a listing prints from its label,
/// state and text after the state.
fn listing_line(
    label: &str,
    state: &str,
    after: &str,
) -> String {
    return format!("{label} {state} {after}");
}

#[test]
fn addresses_are_read_and_placeholders_are_left_alone() {
    let public_v4 = joined(&["111", "222", "33", "44"], ".");
    assert!(holds_ipv4_address(
        format!("it answered on {public_v4}").as_str()
    ));
    assert!(holds_ipv4_address(
        format!("ssh://{public_v4}:22/").as_str()
    ));
    for placeholder in [
        joined(&["203", "0", "113", "9"], "."),
        joined(&["10", "0", "0", "5"], "."),
        joined(&["127", "0", "0", "1"], "."),
        joined(&["172", "16", "4", "4"], "."),
        joined(&["192", "168", "1", "10"], "."),
        joined(&["169", "254", "1", "1"], "."),
        joined(&["100", "64", "0", "7"], "."),
    ] {
        assert!(
            !holds_ipv4_address(format!("it answered on {placeholder}").as_str()),
            "placeholder {placeholder} must not be reported"
        );
    }
    assert!(!holds_ipv4_address("the driver version 4.19.2 ran"));

    let public_v6 = joined(&["2a03", "f00d", "1bad", "c0de", "", "1"], ":");
    assert!(holds_ipv6_address(
        format!("it answered on [{public_v6}]").as_str()
    ));
    let doc_v6 = joined(&["2001", "db8", "", "1"], ":");
    for placeholder in [
        doc_v6,
        String::from("::1"),
        String::from("fe80::1"),
        String::from("fd00::1"),
    ] {
        assert!(
            !holds_ipv6_address(format!("it answered on [{placeholder}]").as_str()),
            "placeholder {placeholder} must not be reported"
        );
    }
    assert!(!holds_ipv6_address(&joined(&["0", "", "*)", ""], ":")));
    assert!(!holds_ipv6_address(&joined(
        &["0", "", "/user.slice/user-1000.slice"],
        ":"
    )));
    assert!(!holds_ipv6_address(
        "the interface 00:1a:2b:3c:4d:5e stayed up"
    ));
    assert!(!holds_ipv6_address("the step ended at 12:30:45"));
}

#[test]
fn identifiers_are_found_by_shape_and_words_and_test_constants_are_left_alone() {
    let hex = joined(&["0f8fad5b", "d9cb469f", "a1657086", "7728950e"], "");
    let uuid = joined(&["0f8fad5b", "d9cb", "469f", "a165", "70867728950e"], "-");
    assert!(
        classes_in_evidence(format!("machine id {hex}").as_str(), &[])
            .contains(&String::from("machine-identifier"))
    );
    assert!(
        classes_in_evidence(format!("it was {uuid} in the listing").as_str(), &[])
            .contains(&String::from("machine-identifier"))
    );
    assert!(
        classes_in_evidence(&format!("const MACHINE_ID = '{hex}';"), &[])
            .contains(&String::from("machine-identifier"))
    );
    let classes = refusing_classes_in_line(
        format!("const AN_INVENTED_MACHINE_ID = '{hex}';").as_str(),
        &[],
        "src/example.unit.test.ts",
    );
    assert!(!classes.contains(&RefusingClass::MachineIdentifier));

    let host = joined(&["vps", "1a2b3c4d", "vps", "ovh", "ca"], ".");
    assert!(
        classes_in_evidence(format!("it answered as {host}").as_str(), &[])
            .contains(&String::from("machine-identifier"))
    );
    for public_host in ["ca.api.ovh.com", "www.ovhcloud.com", "help.ovhcloud.com"] {
        assert!(
            !classes_in_evidence(format!("the key came from {public_host}").as_str(), &[])
                .contains(&String::from("machine-identifier"))
        );
    }
    let digest = joined(&[&"ab".repeat(32)], "");
    assert!(
        !classes_in_evidence(format!("sha256 {digest} of the image").as_str(), &[])
            .contains(&String::from("machine-identifier"))
    );
    assert!(holds_a_machine_identifier_word("the image id was here"));
    // The TypeScript word list names `image`, so a line carrying that word alone
    // is still a line that names an identifier in words.
    assert!(holds_a_machine_identifier_word("the image was there"));
    assert!(!holds_a_machine_identifier_word("the host was there"));
}

#[test]
fn project_and_account_shapes_are_read_only_beside_their_words() {
    let handle = joined(&["zz", "12345", "ovh"], "-");
    let number = joined(&["765", "4321"], "");
    assert!(
        classes_in_evidence(format!("the account {handle}").as_str(), &[])
            .contains(&String::from("project-or-account"))
    );
    assert!(
        classes_in_evidence(
            format!("the account number {number} billed it").as_str(),
            &[]
        )
        .contains(&String::from("project-or-account"))
    );
    assert!(!classes_in_evidence(
        format!("FORCEDACT phase=other-account-task-ended account=another control=refused ms={number}").as_str(),
        &[],
    )
    .contains(&String::from("project-or-account")));
    let quota_answer = "mvm: OVHcloud POST /v1/cloud/project/<project>/instance answered 400: Quota exceeded for ram: Requested 4096, but already used 15872 of 32768 ram";
    assert!(!classes_in_evidence(quota_answer, &[]).contains(&String::from("project-or-account")));
    let account_constant = refusing_classes_in_line(
        "const AN_INVENTED_ACCOUNT = 7654321;",
        &[],
        "src/example.unit.test.ts",
    );
    assert!(!account_constant.contains(&RefusingClass::ProjectOrAccount));
    for region in ["BHS5", "EU-WEST-PAR", "GRA11", "EU-SOUTH-MIL"] {
        assert!(
            classes_in_evidence(format!("the machine stood in {region}").as_str(), &[]).is_empty(),
            "region {region} must be clean"
        );
    }
    assert!(holds_a_project_or_account_shape(
        format!("the account {handle} billed it").as_str()
    ));
    assert!(!holds_a_project_or_account_shape("the account was billed"));
}

#[test]
fn key_material_and_the_ephemeral_key_name_are_recognised() {
    let body = joined(
        &[&"AbCdEfGhIjKlMnOpQrStUvWxYz0123456789+/"
            .chars()
            .take(43)
            .collect::<String>()],
        "",
    );
    assert!(holds_key_material(
        format!("the key was SHA256:{body}").as_str()
    ));
    assert!(!holds_key_material(
        "the fingerprint is written SHA256: and nothing follows"
    ));
    let public_prefix = joined(&["ssh-ed", "25519 "], "");
    let public_material = joined(&["AAAAC3NzaC1lZDI1NTE5", "AAAAIMVMstandinkey"], "");
    assert!(holds_key_material(
        format!("{public_prefix}{public_material}").as_str()
    ));
    assert!(!holds_key_material("the guest only takes ssh-ed25519 keys"));
    let header_start = joined(&["-----BEGIN ", "OPENSSH "], "");
    let header_end = joined(&["PRIVATE KEY", "-----"], "");
    assert!(holds_key_material(
        format!("{header_start}{header_end}").as_str()
    ));
    let ephemeral = joined(&["ephemeral", "0a1b2c3d"], "-");
    assert!(holds_key_material(
        format!("the key was {ephemeral}").as_str()
    ));
    assert!(!holds_key_material("ephemeral-<eight hex digits>"));
    assert!(!holds_key_material("ephemeral-0a1b"));
}

#[test]
fn live_labels_stand_only_unbroken_and_are_found_in_both_forms() {
    let names = vec![String::from("zz-live-one"), String::from("zz-live-two")];
    assert!(holds_a_live_name(
        "the log came from zz-live-one that night",
        &names
    ));
    assert!(holds_a_live_name("domain mvm-zz-live-two answered", &names));
    assert!(holds_a_live_name(
        "doc/planning/example/zz-live-one-build.log",
        &names
    ));
    assert!(!holds_a_live_name(
        "the log came from zz-gone-three",
        &names
    ));
    assert!(!holds_a_live_name("the log came from zz-live-onex", &names));
    let classes = classes_in_evidence("domain mvm-zz-live-two answered", &names);
    assert!(classes.contains(&String::from("live-machine-label")));
    let hex = joined(&["0f8fad5b", "d9cb469f", "a1657086", "7728950e"], "");
    let shapes = identifier_shapes_in(format!("machine id {hex}").as_str());
    assert_eq!(shapes.len(), 1);
    assert_eq!(
        shapes[0].shape,
        monochromatic_machine_traces_in_text::IdentifierShape::ThirtyTwoHex
    );
}

#[test]
fn kept_listing_rows_and_prose_are_told_apart() {
    let label = "zz-gone-three";
    assert!(is_a_listing_line(&listing_line(
        label,
        "active",
        "(2 vCPUs, 8 GiB)"
    )));
    assert!(is_a_listing_line(&listing_line(
        label, "deleting", "in BHS5"
    )));
    assert!(is_a_listing_line(&listing_line(
        label,
        "shut off",
        "(4 vCPUs, 8 GiB)"
    )));
    let identifier = joined(&["0f8fad5b", "d9cb", "469f", "a165", "70867728950e"], "-");
    assert!(is_a_listing_line(&listing_line(
        label,
        "active",
        &format!("(2 vCPUs)  in BHS5  {identifier}")
    )));
    assert!(is_a_listing_line(&listing_line(
        label,
        "running",
        "(2 vCPUs, 8 G"
    )));
    assert!(is_a_listing_line(&listing_line(label, "running", "in EU-")));
    for prefix in ["za", "zb"] {
        assert!(is_a_listing_line(&listing_line(
            &format!("{prefix}-01"),
            "active",
            "(2 vCPUs, 8 GiB)"
        )));
    }
    assert!(!is_a_listing_line("mvm --backend ovh list --prefix yd-"));
    assert!(!is_a_listing_line(" 1    mvm-foo    running"));
    assert!(!is_a_listing_line("the log came from zz-gone-three"));
    assert!(!is_a_listing_line("re-export in the tree in the plan"));
    assert!(!is_a_listing_line("zz-lv-01 active 2 vCPUs, 8 GiB"));
    assert!(!is_a_listing_line(
        "zz-ov-01                 active  (1 vCPU, 1 GiB)"
    ));
    assert!(!is_a_listing_line(
        "zz-ov-01                 active  ( 2 vCPUs, 8 GiB )"
    ));
    assert!(!is_a_listing_line(
        "zz-ov-01                 active  (2\u{2009}vCPUs, 8 GiB)"
    ));
    assert!(!is_a_listing_line(
        "re-export in the root makes the root use the folder)"
    ));
    assert!(!is_a_listing_line(
        "re-export in the root makes the root use the folder)\" and \"So every `lib.rs` in the target tree holds only `mod` lines and"
    ));
    for prose in [
        "re-export in the tree in the plan",
        "co-author error in the plan's prose",
        "re-export running in the same folder",
        "re-create active in the second pass",
        "other rounds' machines are not shown: their names do not begin this round's prefix (2 left out)",
    ] {
        assert!(
            !is_a_listing_line(prose),
            "prose must not be a listing: {prose}"
        );
    }
}

#[test]
fn a_whole_kept_listing_is_refused_at_every_line() {
    let live_names = vec![String::from("zz-live-one"), String::from("zz-live-two")];
    let path = "doc/planning/example/list-before-create.log.txt";
    let additions = vec![
        ScannedText {
            location: ScanLocation::AddedLine {
                path: String::from(path),
                line: 1,
            },
            text: listing_line("zz-live-one", "active", "(2 vCPUs, 8 GiB)"),
        },
        ScannedText {
            location: ScanLocation::AddedLine {
                path: String::from(path),
                line: 2,
            },
            text: listing_line("zz-gone-three", "active", "(2 vCPUs, 8 G"),
        },
        ScannedText {
            location: ScanLocation::AddedLine {
                path: String::from(path),
                line: 3,
            },
            text: listing_line("zz-gone-four", "shut off", "(4 vCPUs, 8 GiB)"),
        },
    ];
    assert_eq!(kept_listings_in(additions.as_slice()).len(), 3);
    let findings = findings_in(additions.as_slice(), live_names.as_slice());
    let printed: Vec<String> = findings
        .iter()
        .map(|finding| return format_finding(finding, live_names.as_slice()))
        .collect();
    assert_eq!(
        printed,
        vec![
            format!("{path}:1\tlive-machine-label"),
            format!("{path}:1\tkept-listing"),
            format!("{path}:2\tkept-listing"),
            format!("{path}:3\tkept-listing"),
        ]
    );
}

#[test]
fn the_refusing_classes_are_the_rules_six_in_order() {
    let classes = [
        RefusingClass::LiveMachineLabel,
        RefusingClass::Address,
        RefusingClass::MachineIdentifier,
        RefusingClass::ProjectOrAccount,
        RefusingClass::Key,
        RefusingClass::KeptListing,
    ];
    let names: Vec<&str> = classes.iter().map(|class| return class.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "live-machine-label",
            "address",
            "machine-identifier",
            "project-or-account",
            "key",
            "kept-listing",
        ]
    );
}

#[test]
fn branch_additions_are_cut_into_their_places() {
    let address = joined(&["111", "222", "33", "44"], ".");
    let diff = joined(
        &[
            "diff --git a/doc/evidence.md b/doc/evidence.md",
            "--- a/doc/evidence.md",
            "+++ b/doc/evidence.md",
            "@@ -0,0 +1,3 @@",
            "+first",
            &format!("+it answered on {address}"),
            "+third",
            "diff --git a/src/example.ts b/src/example.ts",
            "--- a/src/example.ts",
            "+++ b/src/example.ts",
            "@@ -7,2 +8,2 @@ export function example(): void {",
            "-const before = 1;",
            "+const after = 2;",
            "+const later = 3;",
        ],
        "\n",
    );
    let added = added_lines_in(diff.as_str());
    let places: Vec<String> = added
        .iter()
        .map(|addition| {
            return match &addition.location {
                ScanLocation::AddedLine {
                    path,
                    line,
                } => format!("{path}:{line}"),
                _other => panic!("expected an added line"),
            };
        })
        .collect();
    assert_eq!(
        places,
        vec![
            String::from("doc/evidence.md:1"),
            String::from("doc/evidence.md:2"),
            String::from("doc/evidence.md:3"),
            String::from("src/example.ts:8"),
            String::from("src/example.ts:9"),
        ]
    );
    assert!(
        !added
            .iter()
            .any(|addition| return addition.text.starts_with("-const"))
    );

    let names = "doc/planning/example/README.md\ndoc/planning/example/zz-live-one-build.log\n";
    let new_files = new_file_names_in(names);
    assert_eq!(new_files.len(), 2);
    assert_eq!(
        new_files[1].text,
        "doc/planning/example/zz-live-one-build.log"
    );
    assert!(new_file_names_in("").is_empty());

    let log = joined(
        &[
            "@1a2b3c4d5e",
            "the driver ran on the rented machine",
            &format!("and it answered on {address}"),
            "",
            "@6f7a8b9c0d",
            "a second commit that says nothing of a machine",
        ],
        "\n",
    );
    let messages = commit_message_lines_in(log.as_str());
    assert_eq!(messages.len(), 4);
    assert_eq!(messages[2].text, "");
    assert_eq!(
        messages[3].location,
        ScanLocation::CommitMessageLine {
            commit: String::from("6f7a8b9c0d"),
            line: 1
        }
    );
}

#[test]
fn findings_report_their_place_and_class_and_mask_a_live_label() {
    let address = joined(&["111", "222", "33", "44"], ".");
    let live_names = vec![String::from("zz-live-one")];
    let additions = vec![
        ScannedText {
            location: ScanLocation::AddedLine {
                path: String::from("doc/evidence.md"),
                line: 2,
            },
            text: format!("it answered on {address}"),
        },
        ScannedText {
            location: ScanLocation::NewFileName {
                path: String::from("doc/zz-live-one-guest-build.log.txt"),
            },
            text: String::from("doc/zz-live-one-guest-build.log.txt"),
        },
        ScannedText {
            location: ScanLocation::CommitMessageLine {
                commit: String::from("1a2b3c4d5e"),
                line: 2,
            },
            text: format!("and it answered on {address}"),
        },
    ];
    let findings = findings_in(additions.as_slice(), live_names.as_slice());
    let printed: Vec<String> = findings
        .iter()
        .map(|finding| return format_finding(finding, live_names.as_slice()))
        .collect();
    assert_eq!(
        printed,
        vec![
            String::from("doc/evidence.md:2\taddress"),
            String::from(
                "doc/[a live machine's label]-guest-build.log.txt\tlive-machine-label\tnew file name"
            ),
            String::from("commit 1a2b3c4d5e:2\taddress\tcommit message"),
        ]
    );
    assert!(!printed.join("\n").contains("zz-live-one"));
    assert!(!printed.join("\n").contains(address.as_str()));
    assert!(format_finding(&findings[0], live_names.as_slice()).starts_with("doc/evidence.md:2"));

    let listing_location = ScanLocation::AddedLine {
        path: String::from("doc/list.txt"),
        line: 1,
    };
    let listing = vec![ScannedText {
        location: listing_location.clone(),
        text: listing_line("zz-gone-three", "active", "(2 vCPUs, 8 GiB)"),
    }];
    assert_eq!(kept_listings_in(listing.as_slice()), vec![listing_location]);
    let kept_findings = findings_in(listing.as_slice(), &[]);
    assert!(
        kept_findings
            .iter()
            .any(|finding| return finding.class == RefusingClass::KeptListing)
    );

    let report = read_report_of(additions.as_slice(), "origin/main", "HEAD");
    assert!(
        report
            .contains("1 added line, 1 new file name, 1 commit message line of origin/main...HEAD")
    );
    assert_eq!(
        count_of_class(RefusingClass::Address, findings.as_slice()),
        2
    );
    assert_eq!(
        class_report_of(RefusingClass::Address, findings.as_slice()),
        "branch-scan: address: 2"
    );
}

#[test]
fn grep_answers_become_places_without_their_text() {
    let places = tree_label_places_in(
        "HEAD:doc/evidence.txt:3:zz-live-one active\nHEAD:doc/odd:name.txt:7:zz-live-one active\norigin/main:doc/a.txt:3:zz-live-one",
        "HEAD",
    );
    assert_eq!(places.len(), 2);
    assert_eq!(places[0].path, "doc/evidence.txt");
    assert_eq!(places[0].line, 3);
    assert_eq!(places[1].path, "doc/odd:name.txt");
    assert_eq!(places[1].line, 7);
}
