use connectrpc::{ConnectError, RequestContext};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

pub struct Credentials(Vec<(String, [u8; 32])>);

pub fn valid_key(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

impl Credentials {
    pub fn parse(value: &str) -> Result<Self, String> {
        let mut owners: Vec<(String, [u8; 32])> = Vec::new();
        for pair in value.split(',') {
            let (name, key) = pair.split_once(':').ok_or("Expected owner:token pairs")?;
            if !valid_key(name) || key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(
                    "Use a valid owner ID and a 64-character hexadecimal bearer token".into(),
                );
            }
            let digest: [u8; 32] = Sha256::digest(key.as_bytes()).into();
            if owners
                .iter()
                .any(|(owner, hash)| owner == name || hash == &digest)
            {
                return Err("Owner and token must each be unique".into());
            }
            owners.push((name.to_owned(), digest));
        }
        Ok(Self(owners))
    }
    pub fn owner(&self, ctx: &RequestContext) -> Result<String, ConnectError> {
        let key = ctx
            .header("authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .unwrap_or_default();
        let digest: [u8; 32] = Sha256::digest(key.as_bytes()).into();
        let mut authenticated = None;
        for (owner, secret) in &self.0 {
            if bool::from(secret.ct_eq(&digest)) {
                authenticated = Some(owner.clone())
            }
        }
        authenticated
            .ok_or_else(|| ConnectError::unauthenticated("A valid bearer token is required"))
    }
}
