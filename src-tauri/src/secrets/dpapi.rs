//! Current-user DPAPI. A checksum of the opaque Windows blob detects accidental file damage
//! even when CryptUnprotectData succeeds. DPAPI remains responsible for secret protection.
//! Read both earlier formats until the next successful write.
use std::io;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use windows::core::PCWSTR;

pub fn protect(json: Vec<u8>) -> io::Result<Vec<u8>> {
    let protected = transform(json, true)?;
    let checksum = hex::encode(Sha256::digest(&protected));
    let encoded = format!("dp1:{}:{checksum}", STANDARD.encode(protected));
    serde_json::to_vec(&encoded).map_err(io::Error::other)
}

pub fn open(bytes: Vec<u8>) -> io::Result<Vec<u8>> {
    if bytes.trim_ascii_start().starts_with(b"{") {
        return Ok(bytes);
    }
    let encoded: String = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid protected data");
    let blob = if let Some(record) = encoded.strip_prefix("dp1:") {
        let (data, checksum) = record.split_once(':').ok_or_else(invalid)?;
        let blob = STANDARD.decode(data).map_err(|_| invalid())?;
        if hex::encode(Sha256::digest(&blob)) != checksum {
            return Err(invalid());
        }
        blob
    } else {
        // RC1 stored a single Base64 value. A versioned record cannot pass this decoder.
        STANDARD.decode(encoded).map_err(|_| invalid())?
    };
    transform(blob, false)
}

fn transform(mut bytes: Vec<u8>, protect: bool) -> io::Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len().try_into().map_err(io::Error::other)?,
        pbData: bytes.as_mut_ptr(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: input stays live for both calls. DPAPI allocates the result on success
    // and requires LocalFree after the last read.
    unsafe {
        if protect {
            CryptProtectData(
                &input,
                PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
        .map_err(io::Error::other)?;
        if output.pbData.is_null() {
            return Err(io::Error::other("DPAPI returned no data"));
        }
        let buffer = std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize);
        let result = buffer.to_vec();
        buffer.fill(0);
        let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rc1_and_rejects_broken_records_before_decrypting() {
        let plain = br#"{"fixture":"synthetic"}"#.to_vec();
        let old = STANDARD.encode(transform(plain.clone(), true).unwrap());
        assert_eq!(open(serde_json::to_vec(&old).unwrap()).unwrap(), plain);
        let record: String = serde_json::from_slice(&protect(plain).unwrap()).unwrap();
        let (body, checksum) = record.rsplit_once(':').unwrap();
        assert!(body.starts_with("dp1:"));
        for damaged in [
            format!("dp1:{old}:{checksum}"),
            format!("{body}:{}", &checksum[1..]),
            body.to_owned(),
            format!("{record}:extra"),
            record.replacen("dp1:", "dp2:", 1),
        ] {
            assert_eq!(
                open(serde_json::to_vec(&damaged).unwrap())
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
        }
    }

    #[test]
    fn reads_plaintext_then_protects_and_rejects_damage() {
        let legacy = br#"{"example":"test-value"}"#.to_vec();
        assert_eq!(open(legacy.clone()).unwrap(), legacy);
        let protected = protect(legacy.clone()).unwrap();
        assert!(!String::from_utf8_lossy(&protected).contains("test-value"));
        assert_eq!(open(protected.clone()).unwrap(), legacy);
        let mut damaged = protected;
        damaged[8] = if damaged[8] == b'A' { b'B' } else { b'A' };
        assert!(open(damaged).is_err());
    }
}
