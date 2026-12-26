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
use super::pipe_identity::{
    address_of,
    token_user_storage,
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
use windows::Win32::Foundation::HANDLE;
/// Imports the Win32 calls that read the pipe's DACL and its access entry.
/// What:
///     `GetSecurityInfo` reads the kernel object's DACL;
///     `GetAce` takes one entry;
///     `EqualSid` compares its SID with the current user's SID;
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
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::Authorization::{
    ConvertStringSidToSidW,
    GetSecurityInfo,
    SE_KERNEL_OBJECT,
};
use windows::Win32::Security::{
    ACCESS_ALLOWED_ACE,
    ACL,
    DACL_SECURITY_INFORMATION,
    EqualSid,
    GetAce,
    PSECURITY_DESCRIPTOR,
    PSID,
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
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    GetCurrentProcessId,
    OpenProcessToken,
};
use windows::core::{
    HSTRING,
    PCWSTR,
    PWSTR,
};

/// What:
///     `ACCESS_ALLOWED_ACE_TYPE` is the Win32 ACE type of an allow entry.
/// Why:
///     The one entry on the pipe's DACL must be an allow entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCESS_ALLOWED_ACE_TYPE = 0;
/// ```
const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;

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
    let mut buffer: Vec<usize> = token_user_storage(needed);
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
    // What:     `descriptor` receives the pipe's security descriptor and `dacl_pointer` its DACL.
    // Why:      The test compares the one access entry's SID with this person's SID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let descriptor: PSECURITY_DESCRIPTOR = null; let daclPointer: ACL | null = null;
    // ```
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let mut dacl_pointer: *mut ACL = std::ptr::null_mut();
    // What:     Reads the pipe object's DACL through `GetSecurityInfo`.
    // Why:      This is the permission list Windows actually enforces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = getSecurityInfo(pipe.raw(), SE_KERNEL_OBJECT, DACL_SECURITY_INFORMATION, null, null, daclPointer, null, descriptor);
    // ```
    // SAFETY: the pipe handle is open and the descriptor and DACL out slots are writable.
    let status = unsafe {
        GetSecurityInfo(
            pipe.raw(),
            SE_KERNEL_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(&mut dacl_pointer),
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
    // What:     Asserts the pipe has a DACL.
    // Why:      An absent DACL would allow everyone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(daclPointer).not.toBeNull();
    // ```
    assert!(!dacl_pointer.is_null(), "the pipe has a DACL");
    // What:     `ace_count` is the number of entries in the DACL.
    // Why:      Only one entry, for this person, is allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aceCount = daclPointer.aceCount;
    // ```
    // SAFETY: the DACL pointer came from GetSecurityInfo and is live until the descriptor is freed.
    let ace_count: u16 = unsafe { (*dacl_pointer).AceCount };
    assert_eq!(ace_count, 1, "the DACL has one access entry");
    // What:     `ace_pointer` receives the first access-control entry.
    // Why:      Its SID is compared with this person's token SID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let acePointer: void* = null; getAce(daclPointer, 0, acePointer);
    // ```
    let mut ace_pointer: *mut core::ffi::c_void = std::ptr::null_mut();
    // SAFETY: the DACL is live and the entry index is within its count.
    unsafe { GetAce(dacl_pointer as *const ACL, 0, &mut ace_pointer) }
        .expect("the DACL entry is read");
    // What:     Views the entry as an allow-access ACE.
    // Why:      The SID starts at the record's `SidStart` field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ace = readAccessAllowedAce(acePointer);
    // ```
    // SAFETY: GetAce returned a pointer inside the live DACL to an ACCESS_ALLOWED_ACE.
    let ace = unsafe { &*(ace_pointer as *const ACCESS_ALLOWED_ACE) };
    // What:     Asserts the entry is an allow entry.
    // Why:      A deny entry would not grant this person access.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ace.header.aceType).toBe(ACCESS_ALLOWED_ACE_TYPE);
    // ```
    assert_eq!(
        ace.Header.AceType, ACCESS_ALLOWED_ACE_TYPE,
        "the entry allows this person"
    );
    // What:     `ace_sid` points at the SID inside the ACE record.
    // Why:      `EqualSid` compares it with the current token's SID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aceSid = ace.sidStartAddress;
    // ```
    let ace_sid: PSID = PSID(std::ptr::addr_of!(ace.SidStart) as *mut core::ffi::c_void);
    // What:     `sid_text` is this process token's user SID in text.
    // Why:      `ConvertStringSidToSidW` turns it back into a binary SID for comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sidText = currentSidText();
    // ```
    let sid_text: String = current_sid_text();
    // What:     `wide_sid` holds the SID text as UTF-16.
    // Why:      The conversion call reads UTF-16.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wideSid = toUtf16(sidText);
    // ```
    let wide_sid: HSTRING = HSTRING::from(sid_text.as_str());
    // What:     `current_sid` receives this person's binary SID.
    // Why:      `EqualSid` needs it as a binary pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let currentSid: PSID = null;
    // ```
    let mut current_sid: PSID = PSID::default();
    // SAFETY: the UTF-16 text outlives the call and the out slot is writable.
    unsafe { ConvertStringSidToSidW(PCWSTR(wide_sid.as_ptr()), &mut current_sid) }
        .expect("this person's SID parses");
    // What:     `same` is true when Windows says the ACE's SID equals this person's SID.
    // Why:      Windows may print a SID as an alias, so comparison uses `EqualSid`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const same = equalSid(currentSid, aceSid);
    // ```
    let same: bool = unsafe { EqualSid(current_sid, ace_sid) }.is_ok();
    // What:     Frees the binary SID and the security descriptor.
    // Why:      The test owns both native allocations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // localFree(currentSid); localFree(descriptor);
    // ```
    // SAFETY: both pointers came from Windows allocations and are freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(current_sid.0)));
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    // What:     Asserts the single ACE names this person's SID.
    // Why:      Only this person may connect to the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(same).toBe(true);
    // ```
    assert!(same, "the single ACE names this person's SID");
    drop(pipe);
}

#[test]
fn the_token_user_buffer_has_the_structures_alignment() {
    // What:     Allocates the storage used for a token user entry.
    // Why:      TOKEN_USER must sit at its pointer alignment for the cast to be sound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const storage = tokenUserStorage(64);
    // ```
    let storage: Vec<usize> = token_user_storage(64);
    // What:     Asserts the buffer is non-empty and aligned for TOKEN_USER.
    // Why:      A byte buffer would not promise this alignment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(storage.length).toBeGreaterThan(0);
    // expect(storage.byteOffset % alignOf(TOKEN_USER)).toBe(0);
    // ```
    assert!(!storage.is_empty());
    assert_eq!(
        storage.as_ptr() as usize % std::mem::align_of::<TOKEN_USER>(),
        0,
        "the token user storage is aligned for TOKEN_USER"
    );
}
