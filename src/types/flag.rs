use std::borrow::Cow;

#[cfg(doc)]
use crate::types::Mailbox;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
#[non_exhaustive]
pub enum Flag<'a> {
    
    Seen,

    Answered,

    Flagged,

    Deleted,

    Draft,

    Recent,

    MayCreate,

    Custom(Cow<'a, str>),
}

impl Flag<'static> {
    fn system(s: &str) -> Option<Self> { panic!("STUB: not implemented") }

    pub fn from_strs<S: ToString>(
        v: impl IntoIterator<Item = S>,
    ) -> impl Iterator<Item = Flag<'static>> {
        v.into_iter().map(|s| Flag::from(s.to_string()))
    }
}

impl<'a> Flag<'a> {
    
    pub fn into_owned(self) -> Flag<'static> { panic!("STUB: not implemented") }
}

impl<'a> std::fmt::Display for Flag<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl<'a> From<String> for Flag<'a> {
    fn from(s: String) -> Self { panic!("STUB: not implemented") }
}

impl<'a> From<&'a str> for Flag<'a> {
    fn from(s: &'a str) -> Self { panic!("STUB: not implemented") }
}
