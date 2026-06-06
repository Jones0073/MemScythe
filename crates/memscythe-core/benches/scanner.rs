use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

use memscythe_core::Scanner;
use memscythe_process::Address;

const ONE_MIB: usize = 1024 * 1024;
const FOUR_MIB: usize = 4 * 1024 * 1024;
const SIXTEEN_MIB: usize = 16 * 1024 * 1024;

fn make_buffer(size: usize) -> Vec<u8> {
    // Deterministic pseudo-random-ish data without pulling in rand.
    //
    // This avoids benchmarking a zero-filled buffer, which can produce
    // unrealistic branch/cache behaviour.
    let mut bytes = Vec::with_capacity(size);

    let mut state = 0x1234_5678_u64;

    for _ in 0..size {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);

        bytes.push((state >> 32) as u8);
    }

    bytes
}

fn write_value<T>(bytes: &mut [u8], offset: usize, value: T)
where
    T: Copy + IntoNativeBytes,
{
    let encoded = value.to_ne_bytes_vec();
    bytes[offset..offset + encoded.len()].copy_from_slice(&encoded);
}

trait IntoNativeBytes {
    fn to_ne_bytes_vec(self) -> Vec<u8>;
}

impl IntoNativeBytes for u32 {
    fn to_ne_bytes_vec(self) -> Vec<u8> {
        self.to_ne_bytes().to_vec()
    }
}

impl IntoNativeBytes for u64 {
    fn to_ne_bytes_vec(self) -> Vec<u8> {
        self.to_ne_bytes().to_vec()
    }
}

fn scanner_no_hits_u32(c: &mut Criterion) {
    let scanner = Scanner::new();
    let needle = 0xDEAD_BEEF_u32;

    let mut group = c.benchmark_group("scanner/u32/no-hit");

    for size in [ONE_MIB, FOUR_MIB, SIXTEEN_MIB] {
        let bytes = make_buffer(size);
        assert_eq!(
            scanner.scan_exact_bytes(Address(0), &bytes, &needle).len(),
            0,
            "generated no-hit buffer unexpectedly contains the needle"
        );

        group.throughput(Throughput::Bytes(size as u64));

        group.bench_with_input(BenchmarkId::new("collect", size), &bytes, |b, bytes| {
            b.iter(|| {
                let hits = scanner.scan_exact_bytes(
                    black_box(Address(0x1000_0000)),
                    black_box(bytes),
                    black_box(&needle),
                );

                black_box(hits);
            });
        });

        group.bench_with_input(BenchmarkId::new("count", size), &bytes, |b, bytes| {
            b.iter(|| {
                let hit_count = scanner.count_exact_bytes(black_box(bytes), black_box(&needle));

                black_box(hit_count);
            });
        });
    }

    group.finish();
}

fn scanner_sparse_hits_u32(c: &mut Criterion) {
    let scanner = Scanner::new();
    let needle = 0xDEAD_BEEF_u32;

    let mut group = c.benchmark_group("scanner_sparse_hits_u32");

    for size in [ONE_MIB, FOUR_MIB, SIXTEEN_MIB] {
        let mut bytes = make_buffer(size);

        // Place one hit every 64 KiB.
        for offset in (0..size.saturating_sub(size_of::<u32>())).step_by(64 * 1024) {
            write_value(&mut bytes, offset, needle);
        }

        group.throughput(Throughput::Bytes(size as u64));

        group.bench_with_input(BenchmarkId::from_parameter(size), &bytes, |b, bytes| {
            b.iter(|| {
                let hits = scanner.scan_exact_bytes(
                    black_box(Address(0x1000_0000)),
                    black_box(bytes),
                    black_box(&needle),
                );

                black_box(hits);
            });
        });
    }

    group.finish();
}

fn scanner_dense_hits_u32(c: &mut Criterion) {
    let scanner = Scanner::new();
    let needle = 0xDEAD_BEEF_u32;

    let mut group = c.benchmark_group("scanner/u32/dense-hit");

    for size in [ONE_MIB, FOUR_MIB] {
        let mut bytes = make_buffer(size);

        // Place many aligned hits.
        //
        // This stresses Vec allocation and ScanHit creation, not only scanning.
        for offset in (0..size.saturating_sub(size_of::<u32>())).step_by(16) {
            write_value(&mut bytes, offset, needle);
        }

        group.throughput(Throughput::Bytes(size as u64));

        group.bench_with_input(BenchmarkId::new("collect", size), &bytes, |b, bytes| {
            b.iter(|| {
                let hits = scanner.scan_exact_bytes(
                    black_box(Address(0x1000_0000)),
                    black_box(bytes),
                    black_box(&needle),
                );

                black_box(hits);
            });
        });

        group.bench_with_input(BenchmarkId::new("count", size), &bytes, |b, bytes| {
            b.iter(|| {
                let hit_count = scanner.count_exact_bytes(black_box(bytes), black_box(&needle));

                black_box(hit_count);
            });
        });
    }

    group.finish();
}

fn scanner_sparse_hits_u64(c: &mut Criterion) {
    let scanner = Scanner::new();
    let needle = 0xDEAD_BEEF_CAFE_BABE_u64;

    let mut group = c.benchmark_group("scanner_sparse_hits_u64");

    for size in [ONE_MIB, FOUR_MIB, SIXTEEN_MIB] {
        let mut bytes = make_buffer(size);

        for offset in (0..size.saturating_sub(size_of::<u64>())).step_by(64 * 1024) {
            write_value(&mut bytes, offset, needle);
        }

        group.throughput(Throughput::Bytes(size as u64));

        group.bench_with_input(BenchmarkId::from_parameter(size), &bytes, |b, bytes| {
            b.iter(|| {
                let hits = scanner.scan_exact_bytes(
                    black_box(Address(0x1000_0000)),
                    black_box(bytes),
                    black_box(&needle),
                );

                black_box(hits);
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    scanner_no_hits_u32,
    scanner_sparse_hits_u32,
    scanner_dense_hits_u32,
    scanner_sparse_hits_u64,
);

criterion_main!(benches);
