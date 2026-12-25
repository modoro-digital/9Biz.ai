//! Authentication primitives for local development. No reversible password storage.
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use hmac::{Hmac, Mac};
use ninebiz_domain::{Fault, Result};
use ninebiz_ports::{Clock, Secrets};
use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before Unix epoch")
            .as_secs() as i64
    }
}

pub fn random_id() -> Result<String> {
    let mut bytes = [0u8; 32];
    OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| Fault::Unavailable)?;
    Ok(B64.encode(bytes))
}

pub fn hash(value: &str) -> String {
    B64.encode(Sha256::digest(value.as_bytes()))
}

fn mac(key: &str, data: &str) -> Hmac<Sha256> {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("HMAC accepts variable-length keys");
    mac.update(data.as_bytes());
    mac
}
pub(crate) fn sign(key: &str, data: &str) -> String {
    B64.encode(mac(key, data).finalize().into_bytes())
}
pub(crate) fn valid(key: &str, data: &str, proof: &str) -> bool {
    proof.len() == 43
        && B64
            .decode(proof)
            .is_ok_and(|bytes| mac(key, data).verify_slice(&bytes).is_ok())
}

fn password_hash(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|s| s.to_string())
        .map_err(|_| Fault::Unavailable)
}

pub struct LocalSecrets {
    dummy_phc: String,
}

impl LocalSecrets {
    pub fn new() -> Result<Self> {
        Ok(Self {
            dummy_phc: password_hash(&random_id()?)?,
        })
    }
}
impl Secrets for LocalSecrets {
    fn random(&self) -> Result<String> {
        random_id()
    }
    fn digest(&self, value: &str) -> String {
        hash(value)
    }
    fn password_hash(&self, password: &str) -> Result<String> {
        password_hash(password)
    }
    fn verify(&self, password: &str, phc: Option<&str>) -> bool {
        let Ok(parsed) = PasswordHash::new(phc.unwrap_or(&self.dummy_phc)) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
            && phc.is_some()
    }
    fn csrf(&self, token: &str) -> String {
        sign(token, "9biz.csrf.v1")
    }
    fn csrf_valid(&self, token: &str, proof: &str) -> bool {
        valid(token, "9biz.csrf.v1", proof)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn secrets_are_bound_to_the_session() {
        let k = random_id().unwrap();
        let code = sign(&k, "9biz.csrf.v1");
        assert!(valid(&k, "9biz.csrf.v1", &code));
        assert!(!valid(&random_id().unwrap(), "9biz.csrf.v1", &code));
        assert!(!valid(&k, "cursor", &code));
    }
}
