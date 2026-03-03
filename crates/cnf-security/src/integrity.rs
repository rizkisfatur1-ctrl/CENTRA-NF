// SHA-256 verification logic for VERIFY-INTEGRITY keyword

use sha2::{Digest, Sha256};

/// Compute SHA-256 hash of given buffer and return hex string.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    hex::encode(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_deterministic() {
        let sample = b"hello";
        let h1 = sha256_hex(sample);
        let h2 = sha256_hex(sample);
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
    }
}
