use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rand::Rng;
use ntt::ntt::{butterfly, butterfly_old, ntt_nr, ntt_nr_old, init_roots_reverse_ordered};

fn u64_4_gen() {
    let mut rng = rand::rng();
    [rng.random::<u64>(), rng.random::<u64>(), rng.random::<u64>(), rng.random::<u64>()]
}


fn compare_butterfly(c: &mut Criterion) {
    let mut rng = rand::rng(); 
    let even1 = 

    let mut group = c.benchmark_group("ntt-butterfly");
    group.bench_function("ark-ff", |b| b.iter(|| butterfly_old(black_box(&Fr::new(BigInt(u64_4_gen()))), black_box(&Fr::new(BigInt(u64_4_gen))), black_box(Fr::new(BigInt(u64_4_gen))))));
    group.bench_function("block-multiplier", |b| b.iter(|| butterfly(black_box(&Fr::new(BigInt(u64_4_gen()))), black_box(&Fr::new(BigInt(u64_4_gen))), black_box(Fr::new(BigInt(u64_4_gen))))));
    group.finish();
    };

fn compare_ntt(c: &mut Criterion) {
    let roots = init_roots_reverse_ordered(v.len());
    let two = 2u128;
    let pow = rng.gen_range(10..=30);
    let vec_size: usize = two.pow(pow);
    let mut v = Vec::with_capacity(vec_size);
    for x in v.iter_mut() {
    *x = u64_4_gen();
    }
    let mut group = c.benchmark_group("ntt-nr");
    group.bench_function("ark-ff", |b| b.iter(|| ntt_nr(black_box(&roots, NTT::new(v)))));
    group.bench_function("block-multiplier", |b| b.iter(|| ntt_nr_old(black_box(&roots, NTT::new(v)))));
    group.finish();
};



criterion_group!(benches, compare_butterfly, compare_ntt);
criterion_main!(benches);
