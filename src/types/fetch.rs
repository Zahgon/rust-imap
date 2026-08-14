use super::{Flag, Seq, Uid};
use crate::error::Error;
use crate::parse::{parse_many_into, MapOrNot};
use crate::types::UnsolicitedResponse;
use chrono::{DateTime, FixedOffset};
use imap_proto::types::{
    AttributeValue, BodyStructure, Envelope, MessageSection, Response, SectionPath,
};
use ouroboros::self_referencing;
use std::collections::VecDeque;
use std::slice::Iter;

const DATE_TIME_FORMAT: &str = "%d-%b-%Y %H:%M:%S %z";

#[self_referencing]
pub struct Fetches {
    data: Vec<u8>,
    #[borrows(data)]
    #[covariant]
    pub(crate) fetches: Vec<Fetch<'this>>,
}

impl Fetches {
    
    pub(crate) fn parse(
        owned: Vec<u8>,
        unsolicited: &mut VecDeque<UnsolicitedResponse>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }

    pub fn iter(&self) -> Iter<'_, Fetch<'_>> { panic!("STUB: not implemented") }

    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub fn get(&self, index: usize) -> Option<&Fetch<'_>> { panic!("STUB: not implemented") }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Fetch<'a> {
    
    pub message: Seq,

    pub uid: Option<Uid>,

    pub size: Option<u32>,

    pub(crate) fetch: Vec<AttributeValue<'a>>,
    pub(crate) flags: Vec<Flag<'static>>,
}

impl<'a> Fetch<'a> {
    
    pub fn flags(&self) -> &[Flag<'a>] { panic!("STUB: not implemented") }

    pub fn mod_seq(&self) -> Option<u64> { panic!("STUB: not implemented") }

    pub fn header(&self) -> Option<&[u8]> { panic!("STUB: not implemented") }

    pub fn body(&self) -> Option<&[u8]> { panic!("STUB: not implemented") }

    pub fn text(&self) -> Option<&[u8]> { panic!("STUB: not implemented") }

    pub fn envelope(&self) -> Option<&Envelope<'_>> { panic!("STUB: not implemented") }

    pub fn section(&self, path: &SectionPath) -> Option<&[u8]> { panic!("STUB: not implemented") }

    pub fn internal_date(&self) -> Option<DateTime<FixedOffset>> { panic!("STUB: not implemented") }

    pub fn bodystructure(&self) -> Option<&BodyStructure<'a>> { panic!("STUB: not implemented") }

    pub fn gmail_labels(&'a self) -> Option<impl Iterator<Item = &'a str>> {
        self.fetch.iter().find_map(|av| match av {
            AttributeValue::GmailLabels(labels) => Some(labels.iter().map(|cow| cow.as_ref())),
            _ => None,
        })
    }

    pub fn into_owned(self) -> Fetch<'static> { panic!("STUB: not implemented") }
}
