use super::{Flag, Uid};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub struct Mailbox {
    
    pub flags: Vec<Flag<'static>>,

    pub exists: u32,

    pub recent: u32,

    pub unseen: Option<u32>,

    pub permanent_flags: Vec<Flag<'static>>,

    pub uid_next: Option<Uid>,

    pub uid_validity: Option<u32>,

    pub highest_mod_seq: Option<u64>,

    pub is_read_only: bool,
}

#[allow(clippy::derivable_impls)]
impl Default for Mailbox {
    fn default() -> Mailbox { panic!("STUB: not implemented") }
}

impl fmt::Display for Mailbox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}
