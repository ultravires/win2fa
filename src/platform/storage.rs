use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB};
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use anyhow::{Context, Result};

pub fn encrypt_data(data: &[u8]) -> Result<Vec<u8>> {
    unsafe {
        let mut input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        
        CryptProtectData(
            &mut input,
            None,
            None,
            None,
            None,
            0,
            &mut output,
        ).ok().context("DPAPI Encryption failed")?;
        
        let result = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(HLOCAL(output.pbData as _));
        Ok(result)
    }
}

pub fn decrypt_data(data: &[u8]) -> Result<Vec<u8>> {
    unsafe {
        let mut input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        
        CryptUnprotectData(
            &mut input,
            None,
            None,
            None,
            None,
            0,
            &mut output,
        ).ok().context("DPAPI Decryption failed")?;
        
        let result = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(HLOCAL(output.pbData as _));
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dpapi_roundtrip() {
        let original = b"My secret 2FA token data";
        let encrypted = encrypt_data(original).expect("Encryption failed");
        assert_ne!(original.to_vec(), encrypted);
        
        let decrypted = decrypt_data(&encrypted).expect("Decryption failed");
        assert_eq!(original.to_vec(), decrypted);
    }
}
