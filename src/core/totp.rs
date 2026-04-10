use windows::Win32::Security::Cryptography::{
    BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
    BCryptHashData, BCryptOpenAlgorithmProvider, BCRYPT_ALG_HANDLE_HMAC_FLAG,
    BCRYPT_HASH_HANDLE,
};
use windows::core::w;
use anyhow::{Context, Result};

pub struct TotpGenerator {
    secret: Vec<u8>,
    digits: u32,
}

impl TotpGenerator {
    pub fn new(secret: Vec<u8>, digits: u32) -> Self {
        Self { secret, digits }
    }

    pub fn generate(&self, timestamp: u64) -> Result<String> {
        let counter = timestamp / 30;
        let hmac_result = self.hmac_sha1(counter)?;
        
        let offset = (hmac_result[19] & 0xf) as usize;
        let bin_code = (((hmac_result[offset] & 0x7f) as u32) << 24)
            | ((hmac_result[offset + 1] as u32) << 16)
            | ((hmac_result[offset + 2] as u32) << 8)
            | (hmac_result[offset + 3] as u32);
        
        let otp = bin_code % 10u32.pow(self.digits);
        Ok(format!("{:0>width$}", otp, width = self.digits as usize))
    }

    fn hmac_sha1(&self, counter: u64) -> Result<[u8; 20]> {
        unsafe {
            let mut alg_handle = Default::default();
            BCryptOpenAlgorithmProvider(
                &mut alg_handle,
                w!("SHA1"),
                None,
                BCRYPT_ALG_HANDLE_HMAC_FLAG,
            ).ok().context("Failed to open BCrypt algorithm provider")?;

            let mut hash_handle = BCRYPT_HASH_HANDLE::default();
            BCryptCreateHash(
                alg_handle,
                &mut hash_handle,
                None,
                Some(&self.secret),
                0,
            ).ok().context("Failed to create BCrypt hash")?;

            let counter_bytes = counter.to_be_bytes();
            BCryptHashData(hash_handle, &counter_bytes, 0)
                .ok().context("Failed to hash data")?;

            let mut hash_result = [0u8; 20];
            BCryptFinishHash(hash_handle, &mut hash_result, 0)
                .ok().context("Failed to finish BCrypt hash")?;

            let _ = BCryptDestroyHash(hash_handle);
            let _ = BCryptCloseAlgorithmProvider(alg_handle, 0);

            Ok(hash_result)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_totp_rfc6238_vector() {
        let secret = b"12345678901234567890".to_vec();
        let generator = TotpGenerator::new(secret, 8);
        
        let code = generator.generate(59).unwrap();
        assert_eq!(code, "94287082"); 
    }
}
