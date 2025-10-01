# Performance Benchmarks

This directory contains performance benchmarks for rForth using the `criterion` crate.

## Purpose

Benchmarks measure performance of:
- **Stack operations** (push/pop speed)
- **Arithmetic primitives** (calculation throughput)
- **Control structures** (IF/THEN/ELSE/DO/LOOP performance)
- **Word compilation** (compilation speed)
- **Recursive algorithms** (factorial, fibonacci performance)
- **File I/O operations** (SAVE-WORDS/LOAD-WORDS speed)

## Running Benchmarks

```bash
# Install criterion
cargo install criterion

# Run all benchmarks
cargo bench

# Run specific benchmark
cargo bench stack_operations

# Generate HTML reports
cargo bench -- --output-format html
```

## Benchmark Categories

### Core Performance
- `stack_benchmarks.rs` - Data stack operations and manipulation

### Stress Testing & Analysis
- `analyze_control_robustness.rs` - Control structure robustness analysis
- `analyze_stack_robustness.rs` - Stack operation stress testing
- `stress_test_control_structures.rs` - Complex control flow stress testing

### Planned Benchmarks
- `arithmetic_benchmarks.rs` - Mathematical operations (planned)
- `control_flow_benchmarks.rs` - IF/DO/LOOP performance (planned)
- `word_definition_benchmarks.rs` - Compilation performance (planned)
- `recursive_benchmarks.rs` - Recursive algorithm performance (planned)
- `file_io_benchmarks.rs` - File operations performance (planned)
- `memory_benchmarks.rs` - Memory allocation patterns (planned)
- `dictionary_benchmarks.rs` - Word lookup performance (planned)

## Target Performance Goals

- **Stack operations**: < 10ns per operation
- **Arithmetic**: < 50ns per calculation
- **Control flow**: < 100ns per branch
- **Word lookup**: < 200ns per lookup
- **Compilation**: < 1ms per word

---

*README.md - Version 1.0.0 - Created: 2025-01-15 - Benchmarking documentation*