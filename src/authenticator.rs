
pub trait Authenticator {
    
    type Response: AsRef<[u8]>;

    fn process(&self, challenge: &[u8]) -> Self::Response;
}
