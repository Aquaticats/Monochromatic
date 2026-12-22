pub mod a;
pub mod b;
pub use a::value;
pub use a::value;
pub use crate::b::*;
use a::x as y;
use b::{item, self};
use a::{nested::{inner, deep}, other};
mod inner_module { use a::hidden; }
