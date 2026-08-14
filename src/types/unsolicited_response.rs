use super::{Flag, Seq};

pub use imap_proto::AttributeValue;
pub use imap_proto::ResponseCode;
pub use imap_proto::StatusAttribute;
use imap_proto::{MailboxDatum, Response, Status};

#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnsolicitedResponse {
    
    Bye {
        
        code: Option<ResponseCode<'static>>,
        
        information: Option<String>,
    },

    Exists(u32),

    Expunge(Seq),

    Fetch {
        
        id: u32,
        
        attributes: Vec<AttributeValue<'static>>,
    },

    Flags(Vec<Flag<'static>>),

    Metadata {
        
        mailbox: String,
        
        metadata_entries: Vec<String>,
    },

    Ok {
        
        code: Option<ResponseCode<'static>>,
        
        information: Option<String>,
    },

    Recent(u32),

    Status {
        
        mailbox: String,
        
        attributes: Vec<StatusAttribute>,
    },

    Vanished {
        
        earlier: bool,
        
        uids: Vec<std::ops::RangeInclusive<u32>>,
    },
}

impl<'a> TryFrom<Response<'a>> for UnsolicitedResponse {
    type Error = Response<'a>;

    fn try_from(response: Response<'a>) -> Result<Self, Self::Error> { panic!("STUB: not implemented") }
}
