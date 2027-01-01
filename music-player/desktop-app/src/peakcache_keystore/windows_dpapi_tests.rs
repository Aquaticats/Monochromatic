//! Unit tests for the Windows DPAPI peak-cache keystore adapter.

use super::*;

#[test]
fn dpapi_round_trips_and_rejects_missing_or_corrupt_blob() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock is after the epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!("dpapi-probe-{nanos}"));
    let blob_path = dir.join(DPAPI_FILE);

    assert_eq!(load_quiet_at(&blob_path), KeystoreAnswer::Lost);

    let secret: [u8; 32] = [0x5A_u8; 32];
    assert!(seal_at(&blob_path, secret), "DPAPI seal must succeed");
    let raw = std::fs::read(&blob_path).expect("DPAPI blob written");
    assert!(!raw.is_empty());
    assert!(
        !raw.windows(secret.len()).any(|win| return win == secret),
        "DPAPI blob must not contain plaintext secret bytes"
    );
    assert_eq!(load_quiet_at(&blob_path), KeystoreAnswer::Opened(secret));

    let mut corrupt = raw.clone();
    let last = corrupt.len() - 1;
    corrupt[last] ^= 0xFF;
    std::fs::write(&blob_path, &corrupt).expect("corrupt blob written");
    assert_eq!(load_quiet_at(&blob_path), KeystoreAnswer::Lost);

    let _ = std::fs::remove_dir_all(&dir);
}
