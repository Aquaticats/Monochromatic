//! What:
//!  Unit controls for claim record text,
//!  paths and generation listings.
//! Why:
//!  The TypeScript suite rejects torn and malformed claim files and checks path joining.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(decodeClaimRecord(encodeClaimRecord(record))).toEqual(record);
//! ```

/// Import the record functions and types under test.
use super::{
    ClaimPathInput,
    ClaimRecord,
    ClaimRecordLookup,
    ListGenerationsInput,
    claim_path,
    decode_claim_record,
    encode_claim_record,
    list_generations,
};
/// Import filesystem setup calls.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder.
use tempfile::{
    Builder,
    TempDir,
};

/// Creates a disposable tree under the package build directory.
fn disposable_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return Builder::new()
        .prefix("claim-identity-record-")
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}

/// Every record kind and namespace presence round-trips through text.
#[test]
fn reads_back_every_kind_of_record_it_writes() {
    let records: [ClaimRecord; 3] = [
        ClaimRecord::Released,
        ClaimRecord::Owned {
            pid: 12,
            birth: String::from("linux:42@b"),
            namespace: None,
        },
        ClaimRecord::Owned {
            pid: 13,
            birth: String::from("linux:43@b"),
            namespace: Some(String::from("pid:[1]")),
        },
    ];
    for record in records {
        let text: String = encode_claim_record(&record);
        assert_eq!(
            decode_claim_record(text.as_str()),
            ClaimRecordLookup::Record {
                record,
            }
        );
    }
}

/// Malformed and torn claim texts decode as no claim.
#[test]
fn rejects_text_that_is_not_a_claim() {
    let rejected: [&str; 8] = [
        "",
        "cargo-mutants owner-claim v2\nreleased\n",
        "cargo-mutants owner-claim v1\npid=0\nbirth=x\nnamespace=-\n",
        "cargo-mutants owner-claim v1\npid=012\nbirth=x\nnamespace=-\n",
        "cargo-mutants owner-claim v1\npid=1\nbirth=\nnamespace=-\n",
        "cargo-mutants owner-claim v1\npid=1\nbirth=x\n",
        "cargo-mutants owner-claim v1\r\nreleased\r\n",
        "cargo-mutants owner-claim v1\n",
    ];
    for text in rejected {
        assert_eq!(decode_claim_record(text), ClaimRecordLookup::NotAClaim);
    }
    let empty_namespace: ClaimRecordLookup =
        decode_claim_record("cargo-mutants owner-claim v1\npid=1\nbirth=x\nnamespace=\n");
    assert_eq!(
        empty_namespace,
        ClaimRecordLookup::Record {
            record: ClaimRecord::Owned {
                pid: 1,
                birth: String::from("x"),
                namespace: Some(String::new()),
            },
        }
    );
}

/// Path joining normalizes dot segments and keeps relative paths.
#[test]
fn claim_path_joins_and_normalizes_like_node() {
    let absolute: String = claim_path(&ClaimPathInput {
        directory: "/d",
        prefix: "item.owner",
        generation: 2,
    });
    assert_eq!(absolute, "/d/item.owner.2");
    let relative: String = claim_path(&ClaimPathInput {
        directory: "relative",
        prefix: "p",
        generation: 1,
    });
    assert_eq!(relative, "relative/p.1");
    let normalized: String = claim_path(&ClaimPathInput {
        directory: "/d/sub/../other",
        prefix: "p",
        generation: 1,
    });
    assert_eq!(normalized, "/d/other/p.1");
    let empty: String = claim_path(&ClaimPathInput {
        directory: "",
        prefix: "p",
        generation: 1,
    });
    assert_eq!(empty, "p.1");
    let root_parent: String = claim_path(&ClaimPathInput {
        directory: "/..",
        prefix: "p",
        generation: 1,
    });
    assert_eq!(root_parent, "/p.1");
}

/// Generations sort ascending and reject non-canonical names.
#[test]
fn lists_sorted_generations_and_ignores_other_names() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    for name in [
        "item.owner.10",
        "item.owner.2",
        "item.owner.01",
        "item.owner.abc",
        "other.owner.1",
        "item.owner.1",
    ] {
        fs::write(root.join(name), "").expect("claim file");
    }
    let input: ListGenerationsInput<'_> = ListGenerationsInput {
        directory: root.to_str().expect("UTF-8 fixture path"),
        prefix: "item.owner",
    };
    let found: Vec<u64> = list_generations(&input).expect("generation listing");
    assert_eq!(found, vec![1, 2, 10]);
}
