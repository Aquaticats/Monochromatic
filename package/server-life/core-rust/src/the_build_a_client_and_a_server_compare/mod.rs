//! What:
//!  The build a client and a server compare,
//!  and the one way both send and read its first message and answer.
//! Why:
//!  A client and a server must share one build type and one encoding for good,
//!  whatever folder either half lives in.
//!
//! Files in this folder,
//! each using only files listed before it:
//! - `the_build_and_its_messages.rs`:
//!   the build value,
//!   the two answers,
//!   and the codecs that send and read them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: one `export *` from the file above.
//! ```

/// The build and the codecs that carry it between client and server.
pub mod the_build_and_its_messages;

/// The build a client asks for and a server compares.
pub use the_build_and_its_messages::Build;
/// The two first messages a client may send.
pub use the_build_and_its_messages::FirstMessage;
/// The three words a server can answer a build with.
pub use the_build_and_its_messages::BuildAnswer;
/// The send and read calls of the first messages and the answer.
pub use the_build_and_its_messages::{
    receive_answer,
    receive_first_message,
    send_answer,
    send_ask_to_end,
    send_build,
};
