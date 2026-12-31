//! What:
//! Keys that arrive in one of the newer encodings.
//! Why:
//! A person who presses Escape wants to get out,
//! whatever their terminal makes of that key.

use monochromatic_empty_home as _;

/// What:
/// The bytes that a key sends in the classic encoding.
/// Why:
/// Each test gives it a key and compares what comes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classicForm } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/keys_in_the_newer_encodings.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::keys_in_the_newer_encodings::classic_form;

/// What:
/// Whether Ctrl+C is anywhere in some bytes.
/// Why:
/// Keys typed ahead come without any gap between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsCtrlC } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/keys_in_the_newer_encodings.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::keys_in_the_newer_encodings::holds_ctrl_c;

/// Every form of a key has to do what the key does.
#[test]
fn a_key_counts_in_every_encoding() {
    let forms: [(&str, &str); 20] = [
        // Escape alone,
        // with a number for no key held down,
        // with Caps Lock and with Num Lock.
        ("\x1b[27u", "\x1b"),
        ("\x1b[27;1u", "\x1b"),
        ("\x1b[27;65u", "\x1b"),
        ("\x1b[27;129u", "\x1b"),
        // Ctrl+[ has always been Escape.
        ("\x1b[91;5u", "\x1b"),
        // Ctrl+C,
        // also with Num Lock,
        // with the capital letter and the press of the key told,
        // and as xterm sends it.
        ("\x1b[99;5u", "\x03"),
        ("\x1b[99;133u", "\x03"),
        ("\x1b[99:67;5:1u", "\x03"),
        ("\x1b[27;5;99~", "\x03"),
        // Ctrl+D.
        ("\x1b[100;5u", "\x04"),
        // Enter,
        // also on the number pad,
        // and Tab.
        ("\x1b[13u", "\r"),
        ("\x1b[57414u", "\r"),
        ("\x1b[9u", "\t"),
        // Digits,
        // also on the number pad.
        ("\x1b[49u", "1"),
        ("\x1b[57399;129u", "0"),
        ("\x1b[57408u", "9"),
        // Arrows with Num Lock and on the number pad.
        ("\x1b[1;129A", "\x1b[A"),
        ("\x1b[1;129B", "\x1b[B"),
        ("\x1b[57419u", "\x1b[A"),
        ("\x1b[57420u", "\x1b[B"),
    ];
    for (newer, classic) in forms {
        assert_eq!(
            classic_form(newer.as_bytes()),
            classic.as_bytes(),
            "{newer:?}"
        );
    }
}

/// Nobody has agreed to a line with another key,
/// and bytes that are no key at all must not become one.
#[test]
fn any_other_key_stays_as_it_is() {
    let keys: [&str; 14] = [
        // Keys that the question has always known.
        "",
        "\x1b",
        "\x03",
        "\x1b[A",
        // Shift+Enter,
        // Ctrl+Shift+C and Alt+0.
        "\x1b[13;2u",
        "\x1b[99;6u",
        "\x1b[48;3u",
        // Ctrl with an arrow.
        "\x1b[1;5A",
        // Ctrl+C when it is let go.
        "\x1b[99;5:3u",
        // The start of a pasted text.
        "\x1b[200~",
        // Nothing that a terminal sends.
        "\x1b[u",
        "\x1b[27;0u",
        "\x1b[99999999999u",
        "\x1b[;;~",
    ];
    for key in keys {
        assert_eq!(classic_form(key.as_bytes()), key.as_bytes(), "{key:?}");
    }
}

/// Ctrl+C must not get lost between other keys.
#[test]
fn ctrl_c_is_found_between_other_keys() {
    for input in ["ls\x03", "ls\x1b[99;5umore", "\x1b[A\x1b[27;5;99~\x1b[B"] {
        assert!(holds_ctrl_c(input.as_bytes()), "{input:?}");
    }
    for input in ["", "ls -c", "\x1b[A\x1b[99u", "99;5u"] {
        assert!(!holds_ctrl_c(input.as_bytes()), "{input:?}");
    }
}
