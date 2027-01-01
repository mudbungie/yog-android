//! **The key this device makes for itself, and the word both ends show** (yog REMOTE
//! §15.1 steps 2 and 3).
//!
//! A registering device generates an ML-DSA-87 pair and sends only the public half.
//! The private half is written beside the leaf and goes nowhere else — which
//! is the whole of what the offer changed about enrollment: nothing that is
//! the device ever travels.
//!
//! **The confirmation word** is six characters of SHA-256 over the public key
//! (DER `SubjectPublicKeyInfo`) followed by the operator CA (DER, the first
//! certificate of what the server handed back): the digest's first thirty
//! bits, five at a time, most significant first, each an index into
//! [`ALPHABET`]. The server computes the same from what it signed and what it
//! holds, so an impostor between the two cannot make them agree.

use ring::rand::{SecureRandom, SystemRandom};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

/// The alphabet a code and a word are spelled in: capitals and digits without
/// `I`, `O`, `0` and `1`, because a person reads them.
pub const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// What the PKCS#8 of an ML-DSA-87 private key says ahead of its seed: version
/// 0, `id-ml-dsa-87`, and the seed form of the key (RFC 9881). The 32 bytes
/// after it are the whole private key.
const SEED_HEAD: [u8; 22] = [
    0x30, 0x34, 0x02, 0x01, 0x00, 0x30, 0x0b, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04,
    0x03, 0x13, 0x04, 0x22, 0x80, 0x20,
];

/// What a device whose random source or key generation failed is told.
const NO_KEY: &str = "this device could not generate a key";

/// A key pair made on this device.
pub struct Made {
    /// The private key, PKCS#8 DER. Written beside the leaf and nowhere else.
    pub pkcs8: Vec<u8>,
    /// The public key, DER `SubjectPublicKeyInfo`.
    pub spki: Vec<u8>,
}

/// Make one, from the system's random source: 32 random bytes are the whole
/// private key, and the TLS stack that will sign with it derives the public
/// half ([`spki`]).
pub fn make() -> Result<Made, String> {
    let mut seed = [0u8; 32];
    SystemRandom::new()
        .fill(&mut seed)
        .map_err(|_| NO_KEY.to_owned())?;
    let pkcs8 = [SEED_HEAD.as_slice(), &seed].concat();
    let spki = spki(&pkcs8).ok_or_else(|| NO_KEY.to_owned())?;
    Ok(Made { pkcs8, spki })
}

/// The public half of a private key (PKCS#8 DER), as the
/// `SubjectPublicKeyInfo` the word is read from, whatever its
/// algorithm: a key made before ML-DSA has a word too. `None` for bytes that
/// are no key.
pub fn spki(pkcs8: &[u8]) -> Option<Vec<u8>> {
    let key = PrivateKeyDer::Pkcs8(pkcs8.into());
    let signer = rustls::crypto::aws_lc_rs::sign::any_supported_type(&key).ok()?;
    Some(signer.public_key()?.to_vec())
}

/// [`spki`] for a private key as its PEM file holds it.
pub fn spki_of(key_pem: &str) -> Option<Vec<u8>> {
    let key = PrivateKeyDer::from_pem_slice(key_pem.as_bytes()).ok()?;
    spki(key.secret_der())
}

/// DER as the PEM block `label` names, 64 columns to the line.
pub fn pem(label: &str, der: &[u8]) -> String {
    let body = base64(der);
    let lines: Vec<_> = body
        .as_bytes()
        .chunks(64)
        .map(String::from_utf8_lossy)
        .collect();
    format!(
        "-----BEGIN {label}-----\n{}\n-----END {label}-----\n",
        lines.join("\n")
    )
}

/// Standard base64, padded. Hand-rolled because the dependency set is closed
/// and the decode half is already `rustls-pki-types`'.
fn base64(bytes: &[u8]) -> String {
    const SYMBOLS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let symbol =
        |index: u32| char::from(SYMBOLS.get((index & 63) as usize).copied().unwrap_or(b'='));
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let word = chunk
            .iter()
            .chain([0, 0].iter())
            .take(3)
            .fold(0u32, |word, byte| (word << 8) | u32::from(*byte));
        text.push(symbol(word >> 18));
        text.push(symbol(word >> 12));
        text.push(if chunk.len() > 1 {
            symbol(word >> 6)
        } else {
            '='
        });
        text.push(if chunk.len() > 2 { symbol(word) } else { '=' });
    }
    text
}

/// **The confirmation word** for a public key and the CA the server handed
/// back, or the refusal a `ca` with no certificate in it earns.
pub fn word(spki: &[u8], ca_pem: &str) -> Result<String, String> {
    let ca = CertificateDer::pem_slice_iter(ca_pem.as_bytes())
        .next()
        .and_then(Result::ok)
        .ok_or("the server's answer carried no CA certificate")?;
    let mut hashed = ring::digest::Context::new(&ring::digest::SHA256);
    hashed.update(spki);
    hashed.update(ca.as_ref());
    let digest = hashed.finish();
    let bits = digest
        .as_ref()
        .iter()
        .take(4)
        .fold(0u32, |bits, byte| (bits << 8) | u32::from(*byte));
    Ok((0..6)
        .map(|n| {
            let index = (bits >> (27 - 5 * n)) & 31;
            char::from(ALPHABET.get(index as usize).copied().unwrap_or(b'?'))
        })
        .collect())
}

#[cfg(test)]
pub(crate) mod tests;
