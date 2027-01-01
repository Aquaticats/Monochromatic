//! Starts a private speech capture whose module forwards each utterance to the user's service.
//!
//! The session process resolves the user's speech service address before the private server overrides its environment,
//! then passes the address into the module configuration.

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports the helper-aware supervisor executable locator.
use crate::helper_process_lifetime::supervisor_program;

/// Imports the environment resolver for the user's speech service address.
use crate::speech_service_address::user_speech_service_address_from_environment;

/// Imports the server type and its host program finder from the module root.
use super::{
    SpeechCapture,
    find_speech_dispatcher,
};

/// Starting the private capture with audible voice enabled.
impl SpeechCapture {
    /// Starts a private server whose module forwards each utterance to the user's speech service.
    ///
    /// What:
    ///      `pub fn start_with_audible_voice() -> Result<Self>`.
    ///  Resolves the user's speech service address from this process's environment before starting.
    /// Why:
    ///       Only the session process can see the host `SPEECHD_ADDRESS` and runtime directory,
    ///  and the recording module forwards to the resolved address after recording.
    ///
    /// # Errors
    ///
    /// Fails when either helper or the address is missing,
    ///  or when the user's speech service cannot be reached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static startWithAudibleVoice(): SpeechCapture { ... }
    /// ```
    pub fn start_with_audible_voice() -> Result<Self> {
        let audible_service = user_speech_service_address_from_environment()
            .context("resolving the user's speech service address for audible voice")?;
        let dispatcher = find_speech_dispatcher()?;
        let module_program =
            supervisor_program().context("locating the speech recording module executable")?;
        return Self::start_with_programs_and_audible_service(
            &dispatcher,
            &module_program,
            Some(audible_service.as_str()),
        );
    }
}
