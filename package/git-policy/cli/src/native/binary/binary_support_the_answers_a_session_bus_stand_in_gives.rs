//! The D-Bus answers a stand-in session bus gives a client,
//! one member at a time.
//!
//! What:
//!  The bytes of a method return, of an error named
//!  `org.freedesktop.systemd1.NoSuchUnit`,
//!  of the unique name `Hello` answers with,
//!  of a unit's object path,
//!  of the `inactive` state,
//!  and of an empty list of where a unit listens.
//! Why:
//!  They are the answers the stand-in bus beside this file gives
//!  (`binary_support_a_session_bus_that_answers_for_a_manager.rs`),
//!  and they sit in a file of their own because the bus's own file is at the
//!  repository linter's line bound.
//!  The wire format is the subset `zbus` sends and reads for these members,
//!  written by hand:
//!  no claim about a real manager's behaviour rests on it.
//! Gotcha:
//!  every builder takes the call's own serial number, because a D-Bus client
//!  matches an answer to its call by that number and by nothing else.

/// The reply a bus gives a call:
/// a method return that names the call's number.
pub(super) fn return_for(serial: u32) -> Vec<u8> {
    let mut message: Vec<u8> = vec![b'l', 2, 0, 1, 0, 0, 0, 0];
    message.extend(serial.to_le_bytes());
    message.extend(8u32.to_le_bytes());
    message.extend([5, 1, b'u', 0]);
    message.extend(serial.to_le_bytes());
    return message;
}

/// A method return with a signature and a body,
/// naming the call it answers.
pub(super) fn return_with(
    serial: u32,
    signature: &str,
    body: &[u8],
) -> Vec<u8> {
    let mut fields: Vec<u8> = vec![5, 1, b'u', 0];
    fields.extend(serial.to_le_bytes());
    while fields.len() % 8 != 0 {
        fields.push(0);
    }
    fields.extend([8, 1, b'g', 0, u8::try_from(signature.len()).expect("short")]);
    fields.extend(signature.as_bytes());
    fields.push(0);
    let mut message: Vec<u8> = vec![b'l', 2, 0, 1];
    message.extend(u32::try_from(body.len()).expect("short").to_le_bytes());
    message.extend(serial.to_le_bytes());
    message.extend(u32::try_from(fields.len()).expect("short").to_le_bytes());
    message.extend(fields);
    while message.len() % 8 != 0 {
        message.push(0);
    }
    message.extend(body);
    return message;
}

/// The reply to `Hello`:
/// the connection's unique name.
pub(super) fn unique_name_return(serial: u32) -> Vec<u8> {
    let name: &str = ":1.42";
    let mut body: Vec<u8> = u32::try_from(name.len())
        .expect("short")
        .to_le_bytes()
        .to_vec();
    body.extend(name.as_bytes());
    body.push(0);
    return return_with(serial, "s", &body);
}

/// The reply a bus gives a call that names a unit the manager does not hold:
/// an error message named `org.freedesktop.systemd1.NoSuchUnit`.
pub(super) fn no_such_unit(serial: u32) -> Vec<u8> {
    let name: &str = "org.freedesktop.systemd1.NoSuchUnit";
    let mut fields: Vec<u8> = vec![5, 1, b'u', 0];
    fields.extend(serial.to_le_bytes());
    while fields.len() % 8 != 0 {
        fields.push(0);
    }
    fields.extend([4, 1, b's', 0]);
    fields.extend(u32::try_from(name.len()).expect("short").to_le_bytes());
    fields.extend(name.as_bytes());
    fields.push(0);
    let mut message: Vec<u8> = vec![b'l', 3, 0, 1, 0, 0, 0, 0];
    message.extend(serial.to_le_bytes());
    message.extend(u32::try_from(fields.len()).expect("short").to_le_bytes());
    message.extend(fields);
    while message.len() % 8 != 0 {
        message.push(0);
    }
    return message;
}

/// The reply to `GetUnit`:
/// the object path of the unit,
/// whichever unit was asked for.
pub(super) fn unit_path_return(serial: u32) -> Vec<u8> {
    let path: &str = "/org/freedesktop/systemd1/unit/stand_2din";
    let mut body: Vec<u8> = u32::try_from(path.len())
        .expect("short")
        .to_le_bytes()
        .to_vec();
    body.extend(path.as_bytes());
    body.push(0);
    return return_with(serial, "o", &body);
}

/// The reply to the `ActiveState` read:
/// a variant holding `inactive`,
/// because the stand-in's stop is immediate.
pub(super) fn inactive_state_return(serial: u32) -> Vec<u8> {
    let state: &str = "inactive";
    let mut body: Vec<u8> = vec![1, b's', 0, 0];
    body.extend(u32::try_from(state.len()).expect("short").to_le_bytes());
    body.extend(state.as_bytes());
    body.push(0);
    return return_with(serial, "v", &body);
}

/// The reply to a question about where a unit listens,
/// when this manager made no address of its own:
/// a variant holding an empty list of address pairs (`a(ss)`).
pub(super) fn no_address_made_return(serial: u32) -> Vec<u8> {
    // What: the body of the variant: a length of zero, then padding to the eight-byte boundary an entry would start on, and no entry after it.
    // Why:  an empty list is what a manager that holds no unit says, and the wrapper reads it as no proof either way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = [0, 0, 0, 0, 0, 0, 0, 0];
    // ```
    let mut body: Vec<u8> = Vec::new();
    body.extend(0u32.to_le_bytes());
    while body.len() % 8 != 0 {
        body.push(0);
    }
    // What: the variant's own signature: its length, `a(ss)`, the byte that ends it, and padding to eight bytes.
    // Why:  `zbus` reads the signature to know how to decode what follows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapped = [5, 'a', '(', 's', 's', ')', 0, 0, ...body];
    // ```
    let mut wrapped: Vec<u8> = vec![5, b'a', b'(', b's', b's', b')', 0, 0];
    wrapped.extend(body);
    return return_with(serial, "v", &wrapped);
}
