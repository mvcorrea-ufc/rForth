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
- `stack_benchmarks.rs` - Data stack operations
- `arithmetic_benchmarks.rs` - Mathematical operations
- `control_flow_benchmarks.rs` - IF/DO/LOOP performance

### Advanced Features  
- `word_definition_benchmarks.rs` - Compilation performance
- `recursive_benchmarks.rs` - Recursive algorithm performance
- `file_io_benchmarks.rs` - File operations performance

### Memory Usage
- `memory_benchmarks.rs` - Memory allocation patterns
- `dictionary_benchmarks.rs` - Word lookup performance

## Target Performance Goals

- **Stack operations**: < 10ns per operation
- **Arithmetic**: < 50ns per calculation
- **Control flow**: < 100ns per branch
- **Word lookup**: < 200ns per lookup
- **Compilation**: < 1ms per word

---

*README.md - Version 1.0.0 - Created: 2025-01-15 - Benchmarking documentation*