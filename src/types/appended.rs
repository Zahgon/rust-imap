use imap_proto::UidSetMember;

#[cfg(doc)]
use crate::types::Uid;

#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Appended {
    
    pub uid_validity: Option<u32>,

    pub uids: Option<Vec<UidSetMember>>,
}

#[allow(clippy::derivable_impls)]
impl Default for Appended {
    fn default() -> Appended { panic!("STUB: not implemented") }
}
