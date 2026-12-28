//! Ed25519 signatures in the minisign format.
//!
//! - Public key file: `untrusted comment: …` then base64(`Ed` ‖ key id (8) ‖ public key (32)).
//! - Secret key file: `untrusted comment: …` then base64(`Ed` ‖ kdf `\0\0` ‖ `B2` ‖ salt (32) ‖
//!   opslimit (8) ‖ memlimit (8) ‖ key id (8) ‖ secret key (64) ‖ BLAKE2b-256 checksum (32)).
//!   Only unencrypted keys are read: CI cannot type a passphrase; the secret store guards the key.
//! - Signature block (4 lines): untrusted comment, base64(`ED` ‖ key id ‖ Ed25519 over
//!   BLAKE2b-512(file)), `trusted comment: …`, base64(Ed25519 over signature ‖ trusted comment).
//!
//! A `.minisig` file may hold several blocks one after another (the two-signature rule); standard
//! minisign tools read the first.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use blake2::{Blake2b256, Blake2b512, Digest};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use thiserror::Error;

pub const KEY_ID_LEN: usize = 8;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum KeyError {
    #[error("not a minisign key: {0}")]
    Format(String),
    #[error(
        "encrypted secret keys are not supported; use an unencrypted key held in the secret store"
    )]
    Encrypted,
    #[error("secret key checksum does not match")]
    Checksum,
}

/// The id of a key as minisign prints it: the 8 bytes as a little-endian number, upper-case hex.
pub fn key_id_hex(id: &[u8; KEY_ID_LEN]) -> String {
    format!("{:016X}", u64::from_le_bytes(*id))
}

#[derive(Clone)]
pub struct SecretKey {
    pub key_id: [u8; KEY_ID_LEN],
    signing: SigningKey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKey {
    pub key_id: [u8; KEY_ID_LEN],
    pub key: [u8; 32],
}

impl SecretKey {
    /// A new key pair from 32 random seed bytes and 8 random id bytes.
    pub fn from_seed(seed: [u8; 32], key_id: [u8; KEY_ID_LEN]) -> SecretKey {
        SecretKey {
            key_id,
            signing: SigningKey::from_bytes(&seed),
        }
    }

    pub fn public(&self) -> PublicKey {
        PublicKey {
            key_id: self.key_id,
            key: self.signing.verifying_key().to_bytes(),
        }
    }

    /// The secret key file.
    pub fn to_file(&self) -> String {
        let mut sk = [0u8; 64];
        sk[..32].copy_from_slice(&self.signing.to_bytes());
        sk[32..].copy_from_slice(&self.signing.verifying_key().to_bytes());
        let mut bin = Vec::with_capacity(158);
        bin.extend_from_slice(b"Ed");
        bin.extend_from_slice(&[0, 0]);
        bin.extend_from_slice(b"B2");
        bin.extend_from_slice(&[0u8; 32]);
        bin.extend_from_slice(&0u64.to_le_bytes());
        bin.extend_from_slice(&0u64.to_le_bytes());
        bin.extend_from_slice(&self.key_id);
        bin.extend_from_slice(&sk);
        bin.extend_from_slice(&checksum(&self.key_id, &sk));
        format!(
            "untrusted comment: fire-kb secret key {} (unencrypted; keep it in a secret store, never in a repository)\n{}\n",
            key_id_hex(&self.key_id),
            B64.encode(&bin)
        )
    }

    /// Parse a secret key file, or just its base64 line.
    pub fn parse(text: &str) -> Result<SecretKey, KeyError> {
        let line = key_line(text).ok_or_else(|| KeyError::Format("no key line".into()))?;
        let bin = B64
            .decode(line)
            .map_err(|_| KeyError::Format("not base64".into()))?;
        if bin.len() != 158 {
            return Err(KeyError::Format(format!(
                "{} bytes, expected 158",
                bin.len()
            )));
        }
        if &bin[0..2] != b"Ed" {
            return Err(KeyError::Format("not an Ed25519 key".into()));
        }
        if bin[2..4] != [0, 0] {
            return Err(KeyError::Encrypted);
        }
        if &bin[4..6] != b"B2" {
            return Err(KeyError::Format("unknown checksum algorithm".into()));
        }
        let mut key_id = [0u8; KEY_ID_LEN];
        key_id.copy_from_slice(&bin[54..62]);
        let mut sk = [0u8; 64];
        sk.copy_from_slice(&bin[62..126]);
        if checksum(&key_id, &sk)[..] != bin[126..158] {
            return Err(KeyError::Checksum);
        }
        let mut seed = [0u8; 32];
        seed.copy_from_slice(&sk[..32]);
        let key = SecretKey::from_seed(seed, key_id);
        if key.public().key[..] != sk[32..] {
            return Err(KeyError::Format(
                "the public half does not match the secret half".into(),
            ));
        }
        Ok(key)
    }

    /// One signature block over `data` with `trusted_comment`.
    pub fn sign(&self, data: &[u8], trusted_comment: &str, untrusted_comment: &str) -> String {
        let digest = Blake2b512::digest(data);
        let sig: Signature = self.signing.sign(&digest);
        let sig_bytes = sig.to_bytes();
        let mut global_msg = sig_bytes.to_vec();
        global_msg.extend_from_slice(trusted_comment.as_bytes());
        let global: Signature = self.signing.sign(&global_msg);
        let mut bin1 = Vec::with_capacity(74);
        bin1.extend_from_slice(b"ED");
        bin1.extend_from_slice(&self.key_id);
        bin1.extend_from_slice(&sig_bytes);
        format!(
            "untrusted comment: {untrusted_comment}\n{}\ntrusted comment: {trusted_comment}\n{}\n",
            B64.encode(&bin1),
            B64.encode(global.to_bytes())
        )
    }
}

fn checksum(key_id: &[u8; KEY_ID_LEN], sk: &[u8; 64]) -> [u8; 32] {
    let mut h = Blake2b256::new();
    h.update(b"Ed");
    h.update(key_id);
    h.update(sk);
    h.finalize().into()
}

/// The first line that is not a comment.
fn key_line(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("untrusted comment:"))
}

impl PublicKey {
    pub fn to_file(&self) -> String {
        let mut bin = Vec::with_capacity(42);
        bin.extend_from_slice(b"Ed");
        bin.extend_from_slice(&self.key_id);
        bin.extend_from_slice(&self.key);
        format!(
            "untrusted comment: minisign public key {}\n{}\n",
            key_id_hex(&self.key_id),
            B64.encode(&bin)
        )
    }

    pub fn parse(text: &str) -> Result<PublicKey, KeyError> {
        let line = key_line(text).ok_or_else(|| KeyError::Format("no key line".into()))?;
        let bin = B64
            .decode(line)
            .map_err(|_| KeyError::Format("not base64".into()))?;
        if bin.len() != 42 || &bin[0..2] != b"Ed" {
            return Err(KeyError::Format(
                "not an Ed25519 minisign public key".into(),
            ));
        }
        let mut key_id = [0u8; KEY_ID_LEN];
        key_id.copy_from_slice(&bin[2..10]);
        let mut key = [0u8; 32];
        key.copy_from_slice(&bin[10..42]);
        VerifyingKey::from_bytes(&key)
            .map_err(|_| KeyError::Format("not a valid Ed25519 point".into()))?;
        Ok(PublicKey { key_id, key })
    }

    pub fn id_hex(&self) -> String {
        key_id_hex(&self.key_id)
    }
}

/// One parsed signature block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureBlock {
    pub key_id: [u8; KEY_ID_LEN],
    pub signature: [u8; 64],
    pub trusted_comment: String,
    pub global: [u8; 64],
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SigError {
    #[error("malformed signature file: {0}")]
    Malformed(String),
    #[error("signature does not verify")]
    Bad,
}

/// Parse every 4-line block of a `.minisig` file.
pub fn parse_blocks(text: &str) -> Result<Vec<SignatureBlock>, SigError> {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() || !lines.len().is_multiple_of(4) {
        return Err(SigError::Malformed("expected blocks of four lines".into()));
    }
    let mut out = Vec::new();
    for chunk in lines.chunks(4) {
        if !chunk[0].starts_with("untrusted comment:") {
            return Err(SigError::Malformed(
                "a block starts with an untrusted comment".into(),
            ));
        }
        let bin1 = B64
            .decode(chunk[1].trim())
            .map_err(|_| SigError::Malformed("signature is not base64".into()))?;
        if bin1.len() != 74 {
            return Err(SigError::Malformed("signature has the wrong length".into()));
        }
        if &bin1[0..2] != b"ED" {
            return Err(SigError::Malformed(
                "only pre-hashed (ED) signatures are accepted".into(),
            ));
        }
        let tc = chunk[2]
            .strip_prefix("trusted comment: ")
            .ok_or_else(|| SigError::Malformed("missing trusted comment".into()))?;
        let bin2 = B64
            .decode(chunk[3].trim())
            .map_err(|_| SigError::Malformed("global signature is not base64".into()))?;
        if bin2.len() != 64 {
            return Err(SigError::Malformed(
                "global signature has the wrong length".into(),
            ));
        }
        let mut key_id = [0u8; KEY_ID_LEN];
        key_id.copy_from_slice(&bin1[2..10]);
        let mut signature = [0u8; 64];
        signature.copy_from_slice(&bin1[10..74]);
        let mut global = [0u8; 64];
        global.copy_from_slice(&bin2);
        out.push(SignatureBlock {
            key_id,
            signature,
            trusted_comment: tc.to_string(),
            global,
        });
    }
    Ok(out)
}

/// Verify one block over `data` with `key` (strict Ed25519 verification).
pub fn verify_block(key: &PublicKey, data: &[u8], block: &SignatureBlock) -> Result<(), SigError> {
    let vk = VerifyingKey::from_bytes(&key.key).map_err(|_| SigError::Bad)?;
    let digest = Blake2b512::digest(data);
    let sig = Signature::from_bytes(&block.signature);
    vk.verify_strict(&digest, &sig).map_err(|_| SigError::Bad)?;
    let mut global_msg = block.signature.to_vec();
    global_msg.extend_from_slice(block.trusted_comment.as_bytes());
    let global = Signature::from_bytes(&block.global);
    vk.verify_strict(&global_msg, &global)
        .map_err(|_| SigError::Bad)?;
    Ok(())
}

/// Render blocks back into a `.minisig` file (each block as written by `SecretKey::sign`).
pub fn render_block(block: &SignatureBlock, untrusted_comment: &str) -> String {
    let mut bin1 = Vec::with_capacity(74);
    bin1.extend_from_slice(b"ED");
    bin1.extend_from_slice(&block.key_id);
    bin1.extend_from_slice(&block.signature);
    format!(
        "untrusted comment: {untrusted_comment}\n{}\ntrusted comment: {}\n{}\n",
        B64.encode(&bin1),
        block.trusted_comment,
        B64.encode(block.global)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> SecretKey {
        SecretKey::from_seed([7u8; 32], [1, 2, 3, 4, 5, 6, 7, 8])
    }

    #[test]
    fn secret_key_round_trip() {
        let k = key();
        let parsed = SecretKey::parse(&k.to_file()).unwrap();
        assert_eq!(parsed.public(), k.public());
        assert_eq!(PublicKey::parse(&k.public().to_file()).unwrap(), k.public());
        assert_eq!(k.public().id_hex(), "0807060504030201");
    }

    #[test]
    fn sign_and_verify() {
        let k = key();
        let sig = k.sign(b"hello", "file:x", "test");
        let blocks = parse_blocks(&sig).unwrap();
        assert_eq!(blocks.len(), 1);
        verify_block(&k.public(), b"hello", &blocks[0]).unwrap();
        assert_eq!(
            verify_block(&k.public(), b"hellp", &blocks[0]),
            Err(SigError::Bad)
        );
        let mut forged = blocks[0].clone();
        forged.trusted_comment = "file:y".into();
        assert_eq!(
            verify_block(&k.public(), b"hello", &forged),
            Err(SigError::Bad)
        );
        assert_eq!(render_block(&blocks[0], "test"), sig);
    }

    #[test]
    fn corrupted_keys_are_refused() {
        let file = key().to_file();
        let line = file.lines().nth(1).unwrap();
        let mut bin = B64.decode(line).unwrap();
        bin[100] ^= 1;
        assert!(matches!(
            SecretKey::parse(&B64.encode(&bin)),
            Err(KeyError::Checksum)
        ));
        let mut enc = B64.decode(line).unwrap();
        enc[2] = b'S';
        enc[3] = b'c';
        assert!(matches!(
            SecretKey::parse(&B64.encode(&enc)),
            Err(KeyError::Encrypted)
        ));
    }
}
