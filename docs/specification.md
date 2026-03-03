# CENTRA-NF Specification (v0.1)

This document records language rules and architecture decisions:

1. **Divisions Order**
   - IDENTIFICATION DIVISION.
   - ENVIRONMENT DIVISION.
   - DATA DIVISION.
   - PROCEDURE DIVISION.

2. **Supported Keywords**
   - DIVISIONS: IDENTIFICATION, ENVIRONMENT, DATA, PROCEDURE
   - OPERATIONS: COMPRESS, VERIFY-INTEGRITY
   - DATA TYPES: VIDEO-MP4, IMAGE-JPG, FINANCIAL-DECIMAL

3. **Division Semantics**
   - **IDENTIFICATION**: free-form identifiers
   - **ENVIRONMENT**: key/value pairs where value is a quoted string (e.g. `OS "Linux"`)
   - **DATA**: declarations of variables with an associated data type (e.g. `INPUT VIDEO-MP4`)
   - **PROCEDURE**: sequence of operations; arguments are ignored by parser, only keywords recorded

4. **Compiler Pipeline**
   - Lexer → Parser → AST → IR → Runtime call
   - AST minimal, explicit; IR deterministic
   - Errors must be loud and fail on invalid syntax

3. **Compiler Pipeline**
   - Lexer → Parser → AST → IR → Runtime call
   - AST minimal, explicit; IR deterministic
   - Errors must be loud and fail on invalid syntax

4. **Runtime Safety**
   - All buffers use `Vec<u8>` ownership
   - No global mutable state
   - Zero-copy where feasible

5. **Security**
   - `VERIFY-INTEGRITY` triggers SHA-256 via `cnf-security`
   - Hashing deterministic

6. **Protocol**
   - `COMPRESS` calls `cobol_protocol_v153` layers L1–L3
   - Protocol logic resides only in `cobol-protocol-v153`

7. **Development Style**
   - Explicit, readable Rust
   - Comment architectural intent only
   - One responsibility per module
