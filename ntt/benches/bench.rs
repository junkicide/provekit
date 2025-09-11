use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};
use rand::Rng;
use ntt::{NTT, ntt::{butterfly, butterfly_old, ntt_nr, ntt_nr_old, init_roots_reverse_ordered}};

fn u64_4_gen() -> [u64;4] {
    let mut rng = rand::rng();
    [rng.random::<u64>(), rng.random::<u64>(), rng.random::<u64>(), rng.random::<u64>()]
}


fn compare_butterfly(c: &mut Criterion) {
    let mut rng = rand::rng(); 
    let even1 = 

    let mut group = c.benchmark_group("ntt-butterfly");
    group.bench_function("ark-ff", |b| b.iter(|| butterfly_old(&Fr::new(BigInt(u64_4_gen())), &Fr::new(BigInt(u64_4_gen)),Fr::new(BigInt(u64_4_gen)))));
    group.bench_function("block-multiplier", |b| b.iter(|| butterfly(&Fr::new(BigInt(u64_4_gen())), &Fr::new(BigInt(u64_4_gen)), Fr::new(BigInt(u64_4_gen)))));
    group.finish();
    };

fn compare_ntt(c: &mut Criterion) {
    let two = 2usize;
    let pow: usize = rng.gen_range(10..=30);
    let vec_size: usize = two.pow(pow);
    let roots = init_roots_reverse_ordered(vec_size);

    let mut v = Vec::with_capacity(vec_size);
    for x in v.iter_mut() {
    *x = Fr::new(BigInt(u64_4_gen()));
    }
    let mut group = c.benchmark_group("ntt-nr");
    group.bench_function("ark-ff", |b| b.iter(|| ntt_nr(&roots, NTT::new(v))));
    group.bench_function("block-multiplier", |b| b.iter(|| ntt_nr_old(&roots, NTT::new(v).unwrap())));
    group.finish();
};



criterion_group!(benches, compare_butterfly, compare_ntt);
criterion_main!(benches);
