use std::hint::black_box;
use ark_ff::BigInt;
use ark_bn254::Fr;
use criterion::{criterion_group, criterion_main, Criterion};
use rand::Rng;
use ntt::{ntt::{butterfly, butterfly_old, init_roots_reverse_ordered, ntt_nr, ntt_nr_old}, Pow2OrZero, NTT};

fn u64_4_gen() -> [u64;4] {
    let mut rng = rand::rng();
    [rng.random::<u64>(), rng.random::<u64>(), rng.random::<u64>(), rng.random::<u64>()]
}


fn compare_butterfly(c: &mut Criterion) {
    let even = &Fr::new(BigInt(u64_4_gen()));
    let odd = &Fr::new(BigInt(u64_4_gen()));
    let omega = Fr::new(BigInt(u64_4_gen()));
    let mut group = c.benchmark_group("ntt-butterfly");
    group.bench_function("ark-ff",           |b| b.iter(|| butterfly_old(even, odd, omega.clone())));
    group.bench_function("block-multiplier", |b| b.iter(|| butterfly(even, odd, omega)));
    group.finish();
    }

fn compare_ntt(c: &mut Criterion) {
    let mut rng = rand::rng();
    let two = 2usize;
    let pow: usize = rng.random_range(4..=30);
    let vec_size: usize = two.pow(pow.try_into().unwrap());
    
    let mut v = Vec::with_capacity(vec_size);
    for x in v.iter_mut() {
    *x = Fr::new(BigInt(u64_4_gen()));
    }

    let mut values = NTT::new(v).unwrap();
    let roots = init_roots_reverse_ordered(values.len());

    
    let mut group = c.benchmark_group("ntt-nr");
    group.bench_function("ark-ff",           |b| b.iter(|| black_box(ntt_nr_old(black_box(&roots[..]),black_box(&mut values)))));
    group.bench_function("block-multiplier", |b| b.iter(|| black_box(ntt_nr(black_box(&roots[..]), black_box(&mut values)))));
    group.finish();
}



criterion_group!(benches, compare_butterfly, compare_ntt);
criterion_main!(benches);
