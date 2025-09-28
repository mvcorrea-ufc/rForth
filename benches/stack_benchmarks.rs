//! Stack operation performance benchmarks
//!
//! Measures the performance of core data stack operations that form
//! the foundation of Forth execution performance.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rforth::core::vm::ForthVM;

fn bench_stack_push_pop(c: &mut Criterion) {
    c.bench_function("stack_push_single", |b| {
        b.iter(|| {
            let mut vm = ForthVM::new();
            black_box(vm.data_stack().push(42));
        })
    });

    c.bench_function("stack_pop_single", |b| {
        b.iter(|| {
            let mut vm = ForthVM::new();
            vm.data_stack().push(42).unwrap();
            black_box(vm.data_stack().pop());
        })
    });

    c.bench_function("stack_push_pop_sequence", |b| {
        b.iter(|| {
            let mut vm = ForthVM::new();
            for i in 0..100 {
                vm.data_stack().push(black_box(i)).unwrap();
            }
            for _ in 0..100 {
                black_box(vm.data_stack().pop().unwrap());
            }
        })
    });
}

fn bench_stack_operations(c: &mut Criterion) {
    c.bench_function("dup_operation", |b| {
        b.iter(|| {
            let mut vm = ForthVM::new();
            vm.execute_line("42 DUP").unwrap();
            black_box(vm.data_stack().as_slice());
        })
    });

    c.bench_function("swap_operation", |b| {
        b.iter(|| {
            let mut vm = ForthVM::new();
            vm.execute_line("10 20 SWAP").unwrap();
            black_box(vm.data_stack().as_slice());
        })
    });

    c.bench_function("rot_operation", |b| {
        b.iter(|| {
            let mut vm = ForthVM::new();
            vm.execute_line("1 2 3 ROT").unwrap();
            black_box(vm.data_stack().as_slice());
        })
    });
}

criterion_group!(benches, bench_stack_push_pop, bench_stack_operations);
criterion_main!(benches);