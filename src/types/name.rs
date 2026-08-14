use crate::error::Error;
use crate::parse::{parse_many_into, MapOrNot};
use crate::types::UnsolicitedResponse;
use imap_proto::{MailboxDatum, NameAttribute, Response};
use ouroboros::self_referencing;
use std::borrow::Cow;
use std::collections::VecDeque;
use std::slice::Iter;

#[self_referencing]
pub struct Names {
    data: Vec<u8>,
    #[borrows(data)]
    #[covariant]
    pub(crate) names: Vec<Name<'this>>,
}

impl Names {
    
    pub(crate) fn parse(
        owned: Vec<u8>,
        unsolicited: &mut VecDeque<UnsolicitedResponse>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }

    pub fn iter(&self) -> Iter<'_, Name<'_>> { panic!("STUB: not implemented") }

    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub fn get(&self, index: usize) -> Option<&Name<'_>> { panic!("STUB: not implemented") }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Name<'a> {
    pub(crate) attributes: Vec<NameAttribute<'a>>,
    pub(crate) delimiter: Option<Cow<'a, str>>,
    pub(crate) name: Cow<'a, str>,
}

impl<'a> Name<'a> {
    
    pub fn attributes(&self) -> &[NameAttribute<'a>] { panic!("STUB: not implemented") }

    pub fn delimiter(&self) -> Option<&str> { panic!("STUB: not implemented") }

    pub fn name(&self) -> &str { panic!("STUB: not implemented") }

    pub fn into_owned(self) -> Name<'static> { panic!("STUB: not implemented") }
}
