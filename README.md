# PROGRESS & FITUR TERIMPLEMENTASI

## Ringkasan Progres

1. **Arsitektur Dasar**
	- Lexer, parser, AST, IR, dan executor terintegrasi penuh.
	- CLI driver mendukung parsing, IR, eksekusi, dan visualisasi DAG.
	- Buffer pool deterministic, tanpa unsafe Rust.

2. **Fitur Bahasa**
	- DIVISIONS: IDENTIFICATION, ENVIRONMENT, DATA, PROCEDURE.
	- Instruksi: COMPRESS, VERIFY-INTEGRITY, LOAD, SAVE, FOR, IF.
	- Data types: VIDEO-MP4, IMAGE-JPG, FINANCIAL-DECIMAL.
	- Dukungan quoted string, multi-entry, dan parsing environment/data.

3. **Eksekusi & Runtime**
	- Executor mendukung instruksi buffer, kompresi, verifikasi, I/O file.
	- FOR dan IF sudah didukung (minimal: log dan eksekusi body).
	- Eksekusi paralel nyata per layer menggunakan rayon.
	- Visualisasi DAG (DOT/Graphviz) dan CLI export DAG.

4. **Testing & Validasi**
	- Unit test lexer, parser, IR, buffer, executor, DAG.
	- Test integrasi pipeline dan visualisasi.

5. **Dokumentasi**
	- README.md menjelaskan arsitektur, contoh output, visualisasi, dan paralelisme.

## TODO Selanjutnya

- Integrasi test end-to-end CLI & visualisasi
- Ekspor hasil eksekusi ke file/output
- Peningkatan keamanan & validasi input

---
## Eksekusi Paralel per Layer

Scheduler dapat dikembangkan untuk menjalankan node-node pada layer yang sama secara paralel, sehingga operasi yang tidak saling bergantung dapat dieksekusi lebih efisien. Implementasi dasar sudah tersedia dan dapat diintegrasikan dengan thread pool seperti rayon.

## Visualisasi DAG (Graphviz)

Anda dapat mengekspor struktur DAG ke format Graphviz DOT dengan menjalankan:

```
./target/debug/cnf-compiler examples/simple.cnf --dump-dag dag.dot
```

Kemudian visualisasikan dengan Graphviz:

```
dot -Tpng dag.dot -o dag.png
```

Hasilnya berupa gambar DAG yang merepresentasikan dependensi antar operasi/buffer.
# CENTRA-NF: Domain-Specific Language untuk Optimasi Data Center

## Arsitektur Eksekusi

CENTRA-NF menggunakan eksekusi deterministik berbasis DAG (Directed Acyclic Graph) 8-layer. Setiap instruksi yang melibatkan buffer (DATA, COMPRESS, VERIFY-INTEGRITY) akan membentuk node pada DAG dengan dependensi eksplisit antar buffer.

- **Buffer Pool**: Semua data multimedia dikelola melalui pool buffer yang aman dan deterministic.
- **DAG**: Setiap node merepresentasikan operasi (misal: deklarasi buffer, kompresi, verifikasi) dan menyimpan dependencies ke node lain (misal: COMPRESS output tergantung pada input buffer).
- **Eksekusi**: Executor akan menjalankan instruksi secara berurutan, membangun DAG, dan pada akhir eksekusi akan menampilkan struktur DAG yang terbentuk.

## Contoh Output Eksekusi

```
Parse successful. Building IR...
Executing IR with 3 instructions...
ENV CONFIG = default
DATA INPUT : VideoMp4 (node #0)
DATA OUTPUT : ImageJpg (node #1)
COMPRESS INPUT TO OUTPUT (node #2)
DAG Structure:
	Node #0 | Layer: L2 | Depends on: []
	Node #1 | Layer: L2 | Depends on: []
	Node #2 | Layer: L5 | Depends on: [0]
✓ Program completed successfully
```

## Spesifikasi Bahasa (v0.1)

- **DIVISIONS**: IDENTIFICATION, ENVIRONMENT, DATA, PROCEDURE (urutan wajib)
- **KEYWORDS**: COMPRESS, VERIFY-INTEGRITY
- **DATA TYPES**: VIDEO-MP4, IMAGE-JPG, FINANCIAL-DECIMAL
- **SINTAKS**: Nilai environment menggunakan string literal, deklarasi data bertipe, pemisah antar entri menggunakan titik.

## Eksekusi Deterministik

Eksekusi dilakukan layer-by-layer sesuai urutan DAG. Tidak ada global state, semua buffer dan dependensi eksplisit.

## Pengembangan Lanjutan

- Visualisasi DAG
- Eksekusi paralel per layer
- Ekstensi bahasa: loop, kondisional, I/O file

---
# CENTRA-NF Language

This repository hosts the **CENTRA-NF** domain-specific language designed for data center optimization, high-performance compression, multimedia processing, and long-running systems.

## Workspace Structure

- `crates/cnf-compiler/` – Compiler frontend (lexer, parser, AST, IR)
- `crates/cnf-runtime/` – Runtime engine (buffers, DAG, scheduler)
- `crates/cnf-security/` – Security and integrity audit
- `crates/cobol-protocol-v153/` – CORE-FROZEN protocol; do not modify
- `docs/` – Specifications
- `examples/` – Sample `.cnf` source files

## Getting Started

Run `cargo check --all` and `cargo test --all` from workspace root to build and exercise the crates. The example in `examples/simple.cnf` demonstrates a minimal CNF program.

The runtime includes a placeholder 8-layer DAG (`crates/cnf-runtime/src/dag.rs`) and a deterministic scheduler (`crates/cnf-runtime/src/scheduler.rs`) which execute nodes layer-by-layer.

Language semantics now support structured environment entries (key/value), typed data declarations, and the compiler frontend reflects these in its AST and IR.

> **Note**: The development container may not have the Rust toolchain installed; tests cannot run until it's available.