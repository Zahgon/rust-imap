
#[cfg(doc)]
use crate::{extensions::list_status::ExtendedNames, types::*};

pub mod capabilities {
    use crate::types::Capabilities;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> Capabilities { panic!("STUB: not implemented") }
}

pub mod fetches {
    use crate::types::Fetches;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> Fetches { panic!("STUB: not implemented") }
}

pub mod names {
    use crate::types::Names;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> Names { panic!("STUB: not implemented") }
}

pub mod extended_names {
    use crate::extensions::list_status::ExtendedNames;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> ExtendedNames { panic!("STUB: not implemented") }
}

pub mod acl_response {
    use crate::types::AclResponse;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> AclResponse { panic!("STUB: not implemented") }
}

pub mod list_rights_response {
    use crate::types::ListRightsResponse;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> ListRightsResponse { panic!("STUB: not implemented") }
}

pub mod my_rights_response {
    use crate::types::MyRightsResponse;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> MyRightsResponse { panic!("STUB: not implemented") }
}

pub mod quota_response {
    use crate::types::QuotaResponse;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> QuotaResponse { panic!("STUB: not implemented") }
}

pub mod quota_root_response {
    use crate::types::QuotaRootResponse;
    use std::collections::VecDeque;

    pub fn parse(input: impl Into<Vec<u8>>) -> QuotaRootResponse { panic!("STUB: not implemented") }
}
