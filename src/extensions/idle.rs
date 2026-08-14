
use crate::client::Session;
use crate::error::{Error, Result};
use crate::parse::parse_idle;
use crate::types::UnsolicitedResponse;
use crate::Connection;
#[cfg(feature = "native-tls")]
use native_tls::TlsStream;
#[cfg(feature = "rustls-tls")]
use rustls_connector::TlsStream as RustlsStream;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::ops::DerefMut;
use std::time::Duration;

#[derive(Debug)]
pub struct Handle<'a, T: Read + Write> {
    session: &'a mut Session<T>,
    timeout: Duration,
    keepalive: bool,
    done: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WaitOutcome {
    
    TimedOut,
    
    MailboxChanged,
}

pub fn stop_on_any(_response: UnsolicitedResponse) -> bool { panic!("STUB: not implemented") }

pub trait SetReadTimeout {
    
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<()>;
}

impl<'a, T: Read + Write + 'a> Handle<'a, T> {
    pub(crate) fn make(session: &'a mut Session<T>) -> Self { panic!("STUB: not implemented") }

    fn init(&mut self) -> Result<()> { panic!("STUB: not implemented") }

    fn terminate(&mut self) -> Result<()> { panic!("STUB: not implemented") }

    fn wait_inner<F>(&mut self, reconnect: bool, mut callback: F) -> Result<WaitOutcome>
    where
        F: FnMut(UnsolicitedResponse) -> bool,
    { panic!("STUB: not implemented") }
}

impl<'a, T: SetReadTimeout + Read + Write + 'a> Handle<'a, T> {
    
    pub fn timeout(&mut self, interval: Duration) -> &mut Self { panic!("STUB: not implemented") }

    pub fn keepalive(&mut self, keepalive: bool) -> &mut Self { panic!("STUB: not implemented") }

    pub fn wait_while<F>(&mut self, callback: F) -> Result<WaitOutcome>
    where
        F: FnMut(UnsolicitedResponse) -> bool,
    { panic!("STUB: not implemented") }
}

impl<'a, T: Read + Write + 'a> Drop for Handle<'a, T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl SetReadTimeout for Connection {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<()> { panic!("STUB: not implemented") }
}

impl SetReadTimeout for TcpStream {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<()> { panic!("STUB: not implemented") }
}

#[cfg(feature = "native-tls")]
impl SetReadTimeout for TlsStream<TcpStream> {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<()> { panic!("STUB: not implemented") }
}

#[cfg(feature = "rustls-tls")]
impl SetReadTimeout for RustlsStream<TcpStream> {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<()> { panic!("STUB: not implemented") }
}
