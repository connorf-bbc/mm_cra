// Benches the 2 ipv4 LPM matcher implementations in lpm.rs, for comparison to eachother and to
// the md-java-common implementation
//
// Sample java performance: LongestPrefixMatcherPerfTest
// Total insertion time: 15ms
// Total lookup time: 343ms (2915451 lookups/s)
// Lookup hit rate: 0.173688

use criterion::BenchmarkId;
use criterion::Criterion;
use criterion::Throughput;
use criterion::{black_box, criterion_group, criterion_main};

use cidr::Ipv4Cidr;
use core::net::Ipv4Addr;
use mm_cra::lpm::V4Matcher;
use rand::{SeedableRng, Rng};
use rand::rngs::StdRng;

fn bench_lpm(c: &mut Criterion) {
    let mut rng = StdRng::seed_from_u64(0xB1D1);

    let mut group = c.benchmark_group("V4Matcher");

    let mut v4matcher = V4Matcher::<String>::new();

    // add
    let mut to_add: Vec<Ipv4Cidr> = Vec::new();

    for _ in 0..100_000 {
        let random_bits: u32 = rng.random::<u32>();
        let random_prefix: u8 = rng.random_range(16..=31);

        let mask = Ipv4Cidr::new(Ipv4Addr::UNSPECIFIED, random_prefix).unwrap().mask();
        let cidr = Ipv4Cidr::new(Ipv4Addr::from_bits(random_bits & mask.to_bits()), random_prefix).unwrap();
        to_add.push(cidr);
    }


    group.throughput(Throughput::Elements(100_000));
    group.bench_with_input(BenchmarkId::new("add", "100k"), &to_add, |b, to_add| {
        b.iter(|| {
            for prefix in to_add.iter() {
                v4matcher.add(prefix, black_box(vec!["val".to_string()]));
            }
        });
    });

    // matches
    let mut to_lookup: Vec<Ipv4Addr> = Vec::new();

    for _ in 0..1_000_000 {
        let random_bits: u32 = rng.random::<u32>();

        let address = Ipv4Addr::from_bits(random_bits);
        to_lookup.push(address);
    }

    group.throughput(Throughput::Elements(1_000_000));
    group.bench_with_input(BenchmarkId::new("matches", "1M"), &to_lookup, |b, to_lookup| {
        b.iter(|| {
            for prefix in to_lookup.iter() {
                v4matcher.matches(prefix);
            }
        });
    });
}

criterion_group!(benches, bench_lpm);
criterion_main!(benches);
