//! Tests of reading the manager's environment from a D-Bus reply body.

use super::read_environment;

/// A hand-built reply body for a `v` holding `as`:
/// one variant signature and two strings.
fn body_of(values: &[&str]) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    body.push(2);
    body.extend(b"as");
    body.push(0);
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let length_at: usize = body.len();
    body.extend([0; 4]);
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let content_start: usize = body.len();
    for value in values {
        while body.len() % 4 != 0 {
            body.push(0);
        }
        body.extend(u32::try_from(value.len()).expect("short").to_le_bytes());
        body.extend(value.as_bytes());
        body.push(0);
    }
    let content_length: u32 =
        u32::try_from(body.len() - content_start).expect("short array content");
    body[length_at..length_at + 4].copy_from_slice(&content_length.to_le_bytes());
    return body;
}

#[test]
fn an_environment_variant_is_read_as_its_entries() {
    let body: Vec<u8> = body_of(&["HOME=/home/person", "XDG_RUNTIME_DIR=/run/user/1000"]);
    assert_eq!(
        read_environment(&body, 0),
        Some(vec![
            String::from("HOME=/home/person"),
            String::from("XDG_RUNTIME_DIR=/run/user/1000"),
        ])
    );
}

#[test]
fn a_reply_of_another_type_is_refused() {
    let mut body: Vec<u8> = body_of(&["HOME=/home/person"]);
    body[1] = b's';
    assert_eq!(read_environment(&body, 0), None);
}
