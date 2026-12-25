//! What:
//! Answering questions for the address of a name.
//! Why:
//! Without an answer no program gets as far as a connection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('names in packets', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// Every test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer } from './names_in_packets.ts';
/// ```
use super::answer;

/// What:
/// A question for a name.
/// The last byte of `kind` says what is asked for.
/// Why:
/// It is put together as programs do it.
fn question(
    name: &str,
    kind: u8,
) -> Vec<u8> {
    let mut packet: Vec<u8> = vec![7, 9, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for part in name.split('.') {
        packet.push(u8::try_from(part.len()).expect("is short"));
        packet.extend(part.as_bytes());
    }
    packet.extend([0, 0, kind, 0, 1]);
    return packet;
}

/// Every name leads to this computer.
/// The answer repeats the number and the question,
/// as programs expect.
#[test]
fn every_name_leads_here() {
    let asked = question("api.github.com", 1);
    let reply = answer(&asked).expect("is a question");
    assert_eq!(reply[..2], asked[..2]);
    assert_eq!(reply[2] & 0x80, 0x80);
    assert_eq!(reply[12..asked.len()], asked[12..]);
    assert!(reply.ends_with(&[127, 0, 0, 1]));
}

/// For other kinds the answer is good and empty,
/// so a program goes on with the kind that works.
#[test]
fn other_kinds_get_an_empty_answer() {
    for kind in [28, 65, 16] {
        let asked = question("a.example", kind);
        let reply = answer(&asked).expect("is a question");
        assert_eq!(
            (reply.len(), reply[3] & 0x0f, reply[7]),
            (asked.len(), 0, 0)
        );
    }
}

/// A packet that breaks off anywhere gets no answer and does no harm.
#[test]
fn broken_packets_do_no_harm() {
    let whole = question("a.example", 1);
    for length in 0..whole.len() {
        assert_eq!(answer(&whole[..length]), None, "{length}");
    }
    assert_eq!(answer(&[0xff; 40]), None);
}
