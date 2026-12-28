use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OtpEntry {
    pub id: String,
    pub issuer: String,
    pub account: String,
    pub secret_base32: String,
    pub digits: u32,
    pub period: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecretStoreData {
    pub api_keys: HashMap<String, String>,
    pub otp_entries: Vec<OtpEntry>,
}

fn secrets_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("MeNotch-rs").join("secrets.dpapi")
}

/// Encrypts bytes using Windows DPAPI (CurrentUser scope, hardware-backed credentials)
pub fn dpapi_protect(plain: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: plain.len() as u32,
            pbData: plain.as_ptr() as *mut u8,
        };
        let mut out_blob = CRYPT_INTEGER_BLOB::default();
        if CryptProtectData(
            &in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .is_err()
        {
            return None;
        }
        let result = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize).to_vec();
        let _ = LocalFree(HLOCAL(out_blob.pbData as *mut _));
        Some(result)
    }
}

/// Decrypts bytes encrypted with DPAPI for the current Windows user
pub fn dpapi_unprotect(cipher: &[u8]) -> Option<Vec<u8>> {
    if cipher.is_empty() {
        return None;
    }
    unsafe {
        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: cipher.len() as u32,
            pbData: cipher.as_ptr() as *mut u8,
        };
        let mut out_blob = CRYPT_INTEGER_BLOB::default();
        if CryptUnprotectData(
            &in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .is_err()
        {
            return None;
        }
        let result = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize).to_vec();
        let _ = LocalFree(HLOCAL(out_blob.pbData as *mut _));
        Some(result)
    }
}

impl SecretStoreData {
    pub fn load() -> Self {
        let path = secrets_path();
        if let Ok(raw) = fs::read(&path) {
            if let Some(plain) = dpapi_unprotect(&raw) {
                if let Ok(data) = serde_json::from_slice::<SecretStoreData>(&plain) {
                    return data;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = secrets_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_vec(self) {
            if let Some(enc) = dpapi_protect(&json) {
                let _ = fs::write(path, enc);
            }
        }
    }

    pub fn set_key(&mut self, provider: &str, value: &str) {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            self.api_keys.remove(provider);
        } else {
            self.api_keys.insert(provider.to_string(), trimmed.to_string());
        }
        self.save();
    }

    pub fn get_key(&self, provider: &str) -> Option<&str> {
        self.api_keys.get(provider).map(|s| s.as_str()).filter(|s| !s.is_empty())
    }

    pub fn masked_key(&self, provider: &str) -> String {
        match self.get_key(provider) {
            Some(k) if k.len() > 8 => format!("{}••••{}", &k[..4], &k[k.len() - 4..]),
            Some(_) => "••••••••".to_string(),
            None => "Chưa nhập".to_string(),
        }
    }
}

// ============================================================================
// Pure-Rust Zero-Dependency RFC 6238 TOTP (Base32 + SHA-1 + HMAC-SHA1)
// ============================================================================

pub fn decode_base32(input: &str) -> Option<Vec<u8>> {
    let mut bits: u32 = 0;
    let mut bit_count: u8 = 0;
    let mut out = Vec::new();
    for ch in input.chars() {
        if ch.is_whitespace() || ch == '-' || ch == '=' {
            continue;
        }
        let val = match ch.to_ascii_uppercase() {
            'A'..='Z' => (ch.to_ascii_uppercase() as u8) - b'A',
            '2'..='7' => (ch as u8) - b'2' + 26,
            _ => return None,
        };
        bits = (bits << 5) | (val as u32);
        bit_count += 5;
        if bit_count >= 8 {
            bit_count -= 8;
            out.push(((bits >> bit_count) & 0xFF) as u8);
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

fn hmac_sha1(key: &[u8], msg: &[u8]) -> [u8; 20] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha1(key);
        k[..20].copy_from_slice(&hashed);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5Cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(msg);
    let inner_hash = sha1(&inner);

    let mut outer = Vec::with_capacity(84);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    sha1(&outer)
}

/// Computes current TOTP code and remaining seconds in period
pub fn compute_totp(secret_base32: &str, digits: u32, period: u64, unix_secs: u64) -> Option<(String, u64)> {
    let key = decode_base32(secret_base32)?;
    let p = period.max(15);
    let step = unix_secs / p;
    let remaining = p - (unix_secs % p);
    let hash = hmac_sha1(&key, &step.to_be_bytes());
    let offset = (hash[19] & 0x0F) as usize;
    let bin = (((hash[offset] & 0x7F) as u32) << 24)
        | ((hash[offset + 1] as u32) << 16)
        | ((hash[offset + 2] as u32) << 8)
        | (hash[offset + 3] as u32);
    let d = digits.clamp(6, 8);
    let modulo = 10u32.pow(d);
    let code = format!("{:0width$}", bin % modulo, width = d as usize);
    Some((code, remaining))
}

pub fn compute_totp_now(entry: &OtpEntry) -> Option<(String, u64)> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    compute_totp(&entry.secret_base32, entry.digits, entry.period, now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc6238_sha1_totp_vector_matches() {
        // RFC 6238 test secret: "12345678901234567890" -> Base32: GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ
        let (code, _) = compute_totp("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", 8, 30, 59).unwrap();
        assert_eq!(code, "94287082");
    }

    #[test]
    fn dpapi_roundtrip_works_on_windows() {
        let plain = b"MeNotch-DPAPI-Secret-Test";
        let enc = dpapi_protect(plain).expect("dpapi protect");
        assert_ne!(enc.as_slice(), plain);
        let dec = dpapi_unprotect(&enc).expect("dpapi unprotect");
        assert_eq!(dec.as_slice(), plain);
    }
}
