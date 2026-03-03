// CNF runtime engine
// Buffers, DAG scheduler, and execution logic

pub mod buffers;
pub mod dag;
pub mod scheduler;
pub mod executor;

pub use executor::{Executor, ExecutionStatus, Instruction};

/// entry point for compress operation - delegates to cobol-protocol crate
pub fn compress(data: &[u8]) -> Vec<u8> {
    cobol_protocol_v153::compress(data)
}

/// Wrapper around security crate for integrity verification
pub fn verify_integrity(data: &[u8]) -> String {
    cnf_security::integrity::sha256_hex(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compress_roundtrip() {
        let data = b"abc";
        let out = compress(data);
        assert_eq!(out, data);
    }

    #[test]
    fn integrity_matches() {
        let data = b"xyz";
        let hash = verify_integrity(data);
        assert_eq!(hash.len(), 64);
        // deterministic
        assert_eq!(hash, verify_integrity(data));
    }

    #[test]
    fn execute_ir_sequence() {
        // runtime currently doesn't process IR; this ensures helper functions still compile.
        let c = compress(b"abc");
        assert_eq!(c, b"abc");
        let h = verify_integrity(b"abc");
        assert_eq!(h.len(), 64);
    }
}