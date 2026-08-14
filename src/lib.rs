
#![deny(missing_docs)]
#![warn(rust_2018_idioms)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod parse;
mod utils;

pub mod types;

mod authenticator;
pub use crate::authenticator::Authenticator;

mod conn;
pub use conn::{Connection, ImapConnection};

mod client;
pub use crate::client::*;
mod client_builder;
#[cfg(any(feature = "native-tls", feature = "rustls-tls"))]
pub use crate::client_builder::TlsKind;
pub use crate::client_builder::{ClientBuilder, ConnectionMode};

pub mod error;
pub use error::{Error, Result};

pub mod extensions;

#[cfg(feature = "test_helpers")]
pub mod testing;

#[cfg(test)]
mod mock_stream;
