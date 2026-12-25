//! Tests of the Windows pipe name and its per-person permission list.

/// Imports the pipe address builder under test.
/// What:
///     `address_of` builds the pipe name and SDDL permission list.
/// Why:
///     The tests check the name names the application and session and the DACL allows only this person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressOf } from './pipe_identity';
/// ```
use super::pipe_identity::address_of;
/// Imports the listening-pipe creator so the real OS DACL can be read back.
/// What:
///     `create_listening_pipe` creates the pipe with the address's security descriptor.
/// Why:
///     The DACL test checks what Windows stored on the real pipe,
/// not only the SDDL text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createListeningPipe } from './server';
/// ```
use super::server::create_listening_pipe;
/// Imports the Win32 calls that read the pipe's DACL back as SDDL text.
/// What:
///     `GetSecurityInfo` reads the kernel object's DACL;
///     `ConvertSecurityDescriptorToStringSecurityDescriptorW` prints it;
///     `SE_KERNEL_OBJECT` and `DACL_SECURITY_INFORMATION` select the object and part.
/// Why:
///     The test observes the permission list the OS actually stored on the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security descriptor read-back.
/// ```
use windows::Win32::Foundation::{
    HLOCAL,
    LocalFree,
};
use windows::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW,
    GetSecurityInfo,
    SDDL_REVISION_1,
    SE_KERNEL_OBJECT,
};
use windows::Win32::Security::{
    DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
};
/// Imports the process,
/// session and SID readers for the expected session number.
/// What:
///     `ProcessIdToSessionId` maps this process to its session;
///     `GetCurrentProcessId` gives its process number;
///     `GetCurrentProcess` and `OpenProcessToken` with `GetTokenInformation` read the current user SID.
/// Why:
///     The test compares the pipe name with the OS's answers rather than typed values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process and token lookup.
/// ```
use windows::Win32::Security::{
    GetTokenInformation,
    TOKEN_QUERY,
    TOKEN_USER,
    TokenUser,
};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    GetCurrentProcessId,
    OpenProcessToken,
};
/// Imports the owned handle wrapper and UTF-16 pointer.
/// What:
///     `OwnedHandle` closes the token handle;
///     `PWSTR` receives allocated SID and DACL text.
/// Why:
///     The test frees native allocations on every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and string output.
/// ```
use super::pipe_io::OwnedHandle;
use windows::Win32::Foundation::HANDLE;
use windows::core::PWSTR;

/// What:
///     `current_sid_text` reads this process's user SID as `S-1-...` text.
/// Why:
///     Both expectations compare against the OS's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentSidText(): string
/// ```
fn current_sid_text() -> String {
    // What:     `token_slot` receives the opened token.
    // Why:      The user SID lives inside this token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let tokenSlot: HANDLE = null;
    // ```
    let mut token_slot = HANDLE::default();
    // What:     Opens this process's token for reading.
    // Why:      The token information call needs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openProcessToken(getCurrentProcess(), TOKEN_QUERY, tokenSlot);
    // ```
    // SAFETY: the pseudo handle is this process and the out slot is writable.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token_slot) }
        .expect("this process's token opens");
    // What:     `token` owns the opened token handle.
    // Why:      It closes at the end of this function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = new OwnedHandle(tokenSlot);
    // ```
    let token = OwnedHandle::new(token_slot);
    // What:     `needed` receives the required user-entry buffer size.
    // Why:      The first query only reports that size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let needed = 0;
    // ```
    let mut needed: u32 = 0;
    // What:     Probes the token user entry size with a null buffer.
    // Why:      The second query then allocates the right size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { getTokenInformation(token, TokenUser, null, 0, needed); } catch { }
    // ```
    // SAFETY: a zero-length probe with a live token and output slot.
    let _ = unsafe { GetTokenInformation(token.raw(), TokenUser, None, 0, &mut needed) };
    // What:     `buffer` is the byte buffer for the user entry.
    // Why:      `GetTokenInformation` writes the entry there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = new Uint8Array(needed);
    // ```
    let mut buffer: Vec<u8> = vec![0u8; needed as usize];
    // What:     Reads the token user entry into the buffer.
    // Why:      Its `User.Sid` field is the SID to convert.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // getTokenInformation(token, TokenUser, buffer, needed, needed);
    // ```
    // SAFETY: the buffer has the size Windows reported.
    unsafe {
        GetTokenInformation(
            token.raw(),
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            needed,
            &mut needed,
        )
    }
    .expect("the token user entry is read");
    // What:     Views the buffer as the `TOKEN_USER` record.
    // Why:      The SID pointer is a field of that record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = new DataView(buffer);
    // ```
    // SAFETY: the buffer holds the aligned TOKEN_USER Windows wrote.
    let entry = unsafe { &*(buffer.as_ptr() as *const TOKEN_USER) };
    // What:     `sid_text` receives the allocated SID text.
    // Why:      The conversion call writes its pointer here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sidText: PWSTR = null;
    // ```
    let mut sid_text = PWSTR::null();
    // What:     Converts the binary SID to text.
    // Why:      The pipe name and SDDL compare against this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // convertSidToStringSidW(entry.user.sid, sidText);
    // ```
    // SAFETY: the SID is inside the live buffer and the out slot is writable.
    unsafe { ConvertSidToStringSidW(entry.User.Sid, &mut sid_text) }
        .expect("the current SID prints");
    // What:     Copies the allocated SID text into an owned string.
    // Why:      The native allocation is freed next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = sidText.toString();
    // ```
    // SAFETY: the pointer is the NUL-terminated string just allocated.
    let text = unsafe { sid_text.to_string() }.expect("the SID text is valid UTF-16");
    // What:     Frees the SID text allocation.
    // Why:      The test must not leak native memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // localFree(sidText);
    // ```
    // SAFETY: the pointer came from ConvertSidToStringSidW and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(sid_text.0.cast())));
    }
    // What:     Returns the SID text.
    // Why:      Both tests compare against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
}

/// What:
///     `current_session_number` asks Windows for this process's session number.
/// Why:
///     The expected pipe name contains that exact number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentSessionNumber(): number
/// ```
fn current_session_number() -> u32 {
    // What:     `session` receives the session number.
    // Why:      `ProcessIdToSessionId` writes it here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let session = 0;
    // ```
    let mut session: u32 = 0;
    // What:     Maps this process id to its session number.
    // Why:      The test compares the name against the OS's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // processIdToSessionId(getCurrentProcessId(), session);
    // ```
    // SAFETY: the out slot is writable and the process id is this process's own.
    unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) }
        .expect("this process's session number is read");
    // What:     Returns the session number.
    // Why:      The name expectation includes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return session;
    // ```
    return session;
}

#[test]
fn a_pipes_name_names_the_application_and_the_persons_session() {
    // What:     `app_id` is one test application id.
    // Why:      The name must carry it in a safe form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appId = 'dev.monochromatic.test-app';
    // ```
    let app_id: &str = "dev.monochromatic.test-app";
    // What:     `address` is the pipe name and permission list for this app and person.
    // Why:      Both fields are checked below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressOf(appId);
    // ```
    let address = address_of(app_id).expect("the pipe address is built");
    // What:     `expected_prefix` is the fixed name start plus the app id and session.
    // Why:      The name must be per application and per session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `\\\\.\\pipe\\monochromatic-opened-files-${appId}.${currentSessionNumber()}.`;
    // ```
    let expected_prefix: String = format!(
        "\\\\.\\pipe\\monochromatic-opened-files-{app_id}.{}.",
        current_session_number()
    );
    // What:     Asserts the name starts with the fixed prefix, app id and session.
    // Why:      The first rule is the pipe is named for the application and this person's session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(address.name.startsWith(expectedPrefix)).toBe(true);
    // ```
    assert!(address.name.starts_with(&expected_prefix));
    // What:     `sid` is this process's user SID text.
    // Why:      The name and permission list must both name this person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sid = currentSidText();
    // ```
    let sid: String = current_sid_text();
    // What:     Asserts the name ends with this user's SID and the DACL names only that SID.
    // Why:      The pipe belongs to one person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(address.name.endsWith(`.${sid}`)).toBe(true);
    // expect(address.sddl).toBe(`D:P(A;;GA;;;${sid})`);
    // ```
    assert!(address.name.ends_with(&format!(".{sid}")));
    assert_eq!(address.sddl, format!("D:P(A;;GA;;;{sid})"));
}

#[test]
fn the_pipe_permission_list_allows_only_this_person() {
    // What:     `address` is the test pipe's name and SDDL permission list.
    // Why:      The real pipe is created with it and its DACL read back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressOf('dev.monochromatic.test-dacl');
    // ```
    let app_id: String = format!("dev.monochromatic.test-dacl.{}", std::process::id());
    let address = address_of(&app_id).expect("the pipe address is built");
    // What:     `pipe` is the real listening pipe created with that DACL.
    // Why:      The OS security descriptor is what the test inspects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pipe = createListeningPipe(address);
    // ```
    let pipe = create_listening_pipe(&address).expect("the listening pipe is created");
    // What:     `descriptor` receives the pipe's security descriptor.
    // Why:      Its DACL is converted to SDDL text next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let descriptor: PSECURITY_DESCRIPTOR = null;
    // ```
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    // What:     Reads the pipe object's DACL.
    // Why:      This is the permission list Windows actually enforces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = getSecurityInfo(pipe.raw(), SE_KERNEL_OBJECT, DACL_SECURITY_INFORMATION, ..., descriptor);
    // ```
    // SAFETY: the pipe handle is open and the descriptor out slot is writable.
    let status = unsafe {
        GetSecurityInfo(
            pipe.raw(),
            SE_KERNEL_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            None,
            None,
            Some(&mut descriptor),
        )
    };
    // What:     Asserts the OS read the DACL successfully.
    // Why:      A failed read would leave nothing to inspect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(status).toBe(ERROR_SUCCESS);
    // ```
    assert_eq!(status.0, 0, "the pipe DACL is read back");
    // What:     `dacl_text` receives the allocated SDDL string.
    // Why:      The test checks the one ACE names only this person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let daclText: PWSTR = null;
    // ```
    let mut dacl_text = PWSTR::null();
    // What:     Converts the security descriptor's DACL to SDDL text.
    // Why:      SDDL shows every access-control entry plainly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // convertSecurityDescriptorToStringSecurityDescriptorW(descriptor, SDDL_REVISION_1, DACL_SECURITY_INFORMATION, daclText);
    // ```
    // SAFETY: the descriptor is live and the text out slot is writable.
    unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            DACL_SECURITY_INFORMATION,
            &mut dacl_text,
            None,
        )
    }
    .expect("the pipe DACL prints as SDDL");
    // What:     Copies the DACL text into an owned string.
    // Why:      The native allocation is freed below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dacl = daclText.toString();
    // ```
    // SAFETY: the pointer is the NUL-terminated string just allocated.
    let dacl: String = unsafe { dacl_text.to_string() }.expect("the DACL text is valid UTF-16");
    // What:     `sid` is this process's user SID text.
    // Why:      The single ACE must name this SID and nobody else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sid = currentSidText();
    // ```
    let sid: String = current_sid_text();
    // What:     Frees the DACL text and security descriptor allocations.
    // Why:      The test owns both native allocations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // localFree(daclText); localFree(descriptor);
    // ```
    // SAFETY: both pointers came from the conversion and GetSecurityInfo and are freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(dacl_text.0.cast())));
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    // What:     Asserts the DACL has one entry naming this person's SID.
    // Why:      Only this person may connect to the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(dacl).toContain(`;;;${sid})`);
    // expect([...dacl].filter((c) => c === '(').length).toBe(1);
    // ```
    assert!(dacl.contains(&format!(";;;{sid})")), "the DACL names this person: {dacl}");
    assert_eq!(dacl.matches('(').count(), 1, "the DACL has one access entry: {dacl}");
    // What:     Drops the pipe after its handle served the check.
    // Why:      The test name is released for any later test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pipe.close();
    // ```
    drop(pipe);
}
