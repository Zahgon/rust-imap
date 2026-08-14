
use std::error::Error as StdError;
use std::fmt;
use std::io::Error as IoError;
#[cfg(any(feature = "native-tls", feature = "rustls-tls"))]
use std::net::TcpStream;
use std::result;
use std::str::Utf8Error;

use base64::DecodeError;
use bufstream::IntoInnerError as BufError;
use imap_proto::{types::ResponseCode, Response};
#[cfg(feature = "native-tls")]
use native_tls::Error as TlsError;
#[cfg(feature = "native-tls")]
use native_tls::HandshakeError as TlsHandshakeError;
#[cfg(feature = "rustls-tls")]
use rustls_connector::HandshakeError as RustlsHandshakeError;

pub type Result<T> = result::Result<T, Error>;

#[derive(Debug)]
#[non_exhaustive]
pub struct Bad {
    
    pub information: String,
    
    pub code: Option<ResponseCode<'static>>,
}

impl fmt::Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Debug)]
#[non_exhaustive]
pub struct No {
    
    pub information: String,
    
    pub code: Option<ResponseCode<'static>>,
}

impl fmt::Display for No {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Debug)]
#[non_exhaustive]
pub struct Bye {
    
    pub information: String,
    
    pub code: Option<ResponseCode<'static>>,
}

impl fmt::Display for Bye {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    
    Io(IoError),
    
    #[cfg(feature = "rustls-tls")]
    RustlsHandshake(RustlsHandshakeError<TcpStream>),
    
    #[cfg(feature = "native-tls")]
    TlsHandshake(TlsHandshakeError<TcpStream>),
    
    #[cfg(feature = "native-tls")]
    Tls(TlsError),
    
    Bad(Bad),
    
    No(No),
    
    Bye(Bye),
    
    ConnectionLost,
    
    Parse(ParseError),
    
    Validate(ValidateError),
    
    Append,
    
    Unexpected(Response<'static>),
    
    MissingStatusResponse,
    
    TagMismatch(TagMismatch),
    
    StartTlsNotAvailable,
    
    TlsNotConfigured,
}

impl From<IoError> for Error {
    fn from(err: IoError) -> Error { panic!("STUB: not implemented") }
}

impl From<ParseError> for Error {
    fn from(err: ParseError) -> Error { panic!("STUB: not implemented") }
}

impl<T> From<BufError<T>> for Error {
    fn from(err: BufError<T>) -> Error { panic!("STUB: not implemented") }
}

#[cfg(feature = "rustls-tls")]
impl From<RustlsHandshakeError<TcpStream>> for Error {
    fn from(err: RustlsHandshakeError<TcpStream>) -> Error { panic!("STUB: not implemented") }
}

#[cfg(feature = "native-tls")]
impl From<TlsHandshakeError<TcpStream>> for Error {
    fn from(err: TlsHandshakeError<TcpStream>) -> Error { panic!("STUB: not implemented") }
}

#[cfg(feature = "native-tls")]
impl From<TlsError> for Error {
    fn from(err: TlsError) -> Error { panic!("STUB: not implemented") }
}

impl<'a> From<Response<'a>> for Error {
    fn from(err: Response<'a>) -> Error { panic!("STUB: not implemented") }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl StdError for Error {
    #[allow(deprecated)]
    fn description(&self) -> &str { panic!("STUB: not implemented") }

    fn cause(&self) -> Option<&dyn StdError> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub enum ParseError {
    
    Invalid(Vec<u8>),
    
    Authentication(String, Option<DecodeError>),
    
    DataNotUtf8(Vec<u8>, Utf8Error),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl StdError for ParseError {
    fn description(&self) -> &str { panic!("STUB: not implemented") }

    fn cause(&self) -> Option<&dyn StdError> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct ValidateError {
    
    pub(crate) command_synopsis: String,
    
    pub(crate) argument: String,
    
    pub(crate) offending_char: char,
}

impl fmt::Display for ValidateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl StdError for ValidateError {
    fn description(&self) -> &str { panic!("STUB: not implemented") }

    fn cause(&self) -> Option<&dyn StdError> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TagMismatch {
    
    pub(crate) expect: u32,
    
    pub(crate) actual: std::result::Result<u32, Vec<u8>>,
}

impl fmt::Display for TagMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl StdError for TagMismatch {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_error_display() {
        assert_eq!(
            ValidateError {
                command_synopsis: "COMMAND arg1 arg2".to_owned(),
                argument: "arg2".to_string(),
                offending_char: '\n'
            }
            .to_string(),
            "Invalid character '\\n' in argument 'arg2' of command 'COMMAND arg1 arg2'"
        );
    }
}
