//! Verifikasi tanda tangan digital dengan kriptografi bawaan Windows (CNG), untuk paket ekstensi dan pembaruan.
use windows::Win32::Security::Cryptography::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// RSA PKCS#1 v1.5 dengan SHA-256.
    Rsa,
    /// ECDSA P-256 dengan SHA-256; tanda tangannya berbentuk DER.
    Ecdsa,
}

struct Key(BCRYPT_KEY_HANDLE);
impl Drop for Key {
    fn drop(&mut self) {
        let _ = unsafe { BCryptDestroyKey(self.0) };
    }
}

struct Hash(BCRYPT_HASH_HANDLE);
impl Drop for Hash {
    fn drop(&mut self) {
        let _ = unsafe { BCryptDestroyHash(self.0) };
    }
}

/// SHA-256 dari beberapa potongan berurutan, tanpa menggabungkannya di memori.
fn digest(parts: &[&[u8]]) -> Option<[u8; 32]> {
    let mut out = [0u8; 32];
    unsafe {
        let mut h = BCRYPT_HASH_HANDLE::default();
        BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut h, None, None, 0).ok().ok()?;
        let h = Hash(h);
        for p in parts {
            BCryptHashData(h.0, p, 0).ok().ok()?;
        }
        BCryptFinishHash(h.0, &mut out, 0).ok().ok()?;
    }
    Some(out)
}

/// Kunci publik dari bentuk SubjectPublicKeyInfo (DER).
fn import(spki: &[u8]) -> Option<Key> {
    unsafe {
        let mut n = 0u32;
        CryptDecodeObjectEx(X509_ASN_ENCODING, X509_PUBLIC_KEY_INFO, spki, 0, None, None, &mut n).ok()?;
        let mut buf = vec![0u64; (n as usize).div_ceil(8)]; // u64: strukturnya berisi pointer
        CryptDecodeObjectEx(X509_ASN_ENCODING, X509_PUBLIC_KEY_INFO, spki, 0, None, Some(buf.as_mut_ptr() as _), &mut n).ok()?;
        let mut key = BCRYPT_KEY_HANDLE::default();
        CryptImportPublicKeyInfoEx2(X509_ASN_ENCODING, buf.as_ptr() as _, CRYPT_IMPORT_PUBLIC_KEY_FLAGS(0), None, &mut key).ok()?;
        Some(Key(key))
    }
}

/// Tanda tangan ECDSA dari DER (SEQUENCE berisi dua INTEGER) ke r dan s, masing-masing 32 byte.
fn flat(der: &[u8]) -> Option<[u8; 64]> {
    let [0x30, n, rest @ ..] = der else { return None };
    if *n as usize != rest.len() {
        return None;
    }
    let (mut out, mut rest) = ([0u8; 64], rest);
    for half in out.chunks_mut(32) {
        let [0x02, n, tail @ ..] = rest else { return None };
        let v = tail.get(..*n as usize)?;
        rest = &tail[v.len()..];
        let v = if v.len() == 33 && v[0] == 0 { &v[1..] } else { v };
        half.get_mut(32usize.checked_sub(v.len())?..)?.copy_from_slice(v);
    }
    rest.is_empty().then_some(out)
}

/// Benar hanya bila `sig` dibuat oleh pemilik kunci `spki` atas gabungan `parts`.
pub fn verify(kind: Kind, spki: &[u8], parts: &[&[u8]], sig: &[u8]) -> bool {
    let (Some(key), Some(hash)) = (import(spki), digest(parts)) else { return false };
    let pad = BCRYPT_PKCS1_PADDING_INFO { pszAlgId: BCRYPT_SHA256_ALGORITHM };
    unsafe {
        match kind {
            Kind::Rsa => BCryptVerifySignature(key.0, Some(&pad as *const _ as _), &hash, sig, BCRYPT_PAD_PKCS1).is_ok(),
            Kind::Ecdsa => flat(sig).is_some_and(|s| BCryptVerifySignature(key.0, None, &hash, &s, BCRYPT_FLAGS(0)).is_ok()),
        }
    }
}

#[cfg(test)]
#[path = "sign_test.rs"]
pub mod tests;
