use crate::error::Error;
use crate::parse::{parse_until_done, MapOrNot};
use crate::types::UnsolicitedResponse;
#[cfg(doc)]
use crate::Session;
use imap_proto::types::AclRight;
use imap_proto::Response;
use ouroboros::self_referencing;
use std::borrow::Cow;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy)]
pub enum AclModifyMode {
    
    Replace,
    
    Add,
    
    Remove,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct AclRights {
    pub(crate) data: HashSet<AclRight>,
}

impl AclRights {
    
    pub fn contains<T: Into<AclRight>>(&self, right: T) -> bool { panic!("STUB: not implemented") }
}

impl Display for AclRights {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl From<HashSet<AclRight>> for AclRights {
    fn from(hash: HashSet<AclRight>) -> Self { panic!("STUB: not implemented") }
}

impl From<Vec<AclRight>> for AclRights {
    fn from(vec: Vec<AclRight>) -> Self { panic!("STUB: not implemented") }
}

impl TryFrom<&str> for AclRights {
    type Error = AclRightError;

    fn try_from(input: &str) -> Result<Self, Self::Error> { panic!("STUB: not implemented") }
}

#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum AclRightError {
    
    InvalidRight,
}

impl Display for AclRightError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl std::error::Error for AclRightError {}

#[self_referencing]
pub struct AclResponse {
    data: Vec<u8>,
    #[borrows(data)]
    #[covariant]
    pub(crate) acl: Acl<'this>,
}

impl AclResponse {
    
    pub(crate) fn parse(
        owned: Vec<u8>,
        unsolicited: &mut VecDeque<UnsolicitedResponse>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }

    pub fn parsed(&self) -> &Acl<'_> { panic!("STUB: not implemented") }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Acl<'a> {
    
    pub(crate) mailbox: Cow<'a, str>,
    
    pub(crate) acls: Vec<AclEntry<'a>>,
}

impl<'a> Acl<'a> {
    
    pub fn mailbox(&self) -> &str { panic!("STUB: not implemented") }

    pub fn acls(&self) -> &[AclEntry<'_>] { panic!("STUB: not implemented") }
}

#[derive(Debug, Eq, PartialEq, Clone)]
#[non_exhaustive]
pub struct AclEntry<'a> {
    
    pub identifier: Cow<'a, str>,
    
    pub rights: AclRights,
}

#[self_referencing]
pub struct ListRightsResponse {
    data: Vec<u8>,
    #[borrows(data)]
    #[covariant]
    pub(crate) rights: ListRights<'this>,
}

impl ListRightsResponse {
    
    pub(crate) fn parse(
        owned: Vec<u8>,
        unsolicited: &mut VecDeque<UnsolicitedResponse>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }

    pub fn parsed(&self) -> &ListRights<'_> { panic!("STUB: not implemented") }
}

#[derive(Debug, Eq, PartialEq)]
pub struct ListRights<'a> {
    
    pub(crate) mailbox: Cow<'a, str>,
    
    pub(crate) identifier: Cow<'a, str>,
    
    pub(crate) required: AclRights,
    
    pub(crate) optional: AclRights,
}

impl ListRights<'_> {
    
    pub fn mailbox(&self) -> &str { panic!("STUB: not implemented") }

    pub fn identifier(&self) -> &str { panic!("STUB: not implemented") }

    pub fn required(&self) -> &AclRights { panic!("STUB: not implemented") }

    pub fn optional(&self) -> &AclRights { panic!("STUB: not implemented") }
}

#[self_referencing]
pub struct MyRightsResponse {
    data: Vec<u8>,
    #[borrows(data)]
    #[covariant]
    pub(crate) rights: MyRights<'this>,
}

impl MyRightsResponse {
    
    pub(crate) fn parse(
        owned: Vec<u8>,
        unsolicited: &mut VecDeque<UnsolicitedResponse>,
    ) -> Result<Self, Error> { panic!("STUB: not implemented") }

    pub fn parsed(&self) -> &MyRights<'_> { panic!("STUB: not implemented") }
}

#[derive(Debug, Eq, PartialEq)]
pub struct MyRights<'a> {
    
    pub(crate) mailbox: Cow<'a, str>,
    
    pub(crate) rights: AclRights,
}

impl MyRights<'_> {
    
    pub fn mailbox(&self) -> &str { panic!("STUB: not implemented") }

    pub fn rights(&self) -> &AclRights { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_acl_rights_to_string() {
        let rights: AclRights = vec![
            AclRight::Lookup,
            AclRight::Read,
            AclRight::Seen,
            AclRight::Custom('0'),
        ]
        .into();
        let expected = "0lrs";

        assert_eq!(rights.to_string(), expected);
    }

    #[test]
    fn test_str_to_acl_rights() {
        let right_string = "lrskx0";

        let rights: Result<AclRights, _> = right_string.try_into();

        assert_eq!(
            rights,
            Ok(vec![
                AclRight::Lookup,
                AclRight::Read,
                AclRight::Seen,
                AclRight::CreateMailbox,
                AclRight::DeleteMailbox,
                AclRight::Custom('0'),
            ]
            .into())
        );
    }

    #[test]
    fn test_str_to_acl_rights_invalid_right_character() {
        let right_string = "l_";

        let rights: Result<AclRights, _> = right_string.try_into();

        assert_eq!(rights, Err(AclRightError::InvalidRight));

        assert_eq!(
            format!("{}", rights.unwrap_err()),
            "Rights may only be lowercase alpha numeric characters"
        );
    }

    #[test]
    fn test_acl_rights_contains() {
        let rights: AclRights = "lrskx".try_into().unwrap();

        assert!(rights.contains('l'));
        assert!(rights.contains(AclRight::Lookup));
        assert!(!rights.contains('0'));
        assert!(!rights.contains(AclRight::Custom('0')));
    }
}
