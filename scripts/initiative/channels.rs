// Standalone lookup benchmark. Fixed-width payloads model observed in-vector slot sizes.
// Inner heaps, table glyph owners and allocator headers are outside the accounting.
use std::{env, fs, hint::black_box, mem::size_of, time::Instant};
const BLOCK: usize = 256;
enum Store<const N: usize> {
    Dense(Vec<[u8; N]>),
    Indexed(Vec<u32>, Vec<[u8; N]>),
    Ranked(Vec<u64>, Vec<u32>, Vec<[u8; N]>),
    Blocks(Vec<Option<Box<[[u8; N]; BLOCK]>>>),
}
impl<const N: usize> Store<N> {
    fn build(kind: &str, has: &[bool]) -> Self {
        let val = |i: usize| {
            let mut a = [0u8; N];
            a[0] = (1 + i % 254) as u8;
            a
        };
        let count = has.iter().filter(|x| **x).count();
        let indices = || has.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i);
        match kind {
            "dense" => Self::Dense(
                has.iter()
                    .enumerate()
                    .map(|(i, b)| if *b { val(i) } else { [0; N] })
                    .collect(),
            ),
            "indexed" => {
                let mut k = Vec::with_capacity(count);
                let mut v = Vec::with_capacity(count);
                for i in indices() {
                    k.push(i as u32);
                    v.push(val(i));
                }
                Self::Indexed(k, v)
            }
            "ranked" => {
                let mut bits = vec![0u64; has.len().div_ceil(64)];
                let mut ranks = Vec::with_capacity(bits.len());
                let mut v = Vec::with_capacity(count);
                for i in indices() {
                    bits[i / 64] |= 1u64 << (i % 64);
                    v.push(val(i));
                }
                let mut sum = 0;
                for mask in &bits {
                    ranks.push(sum);
                    sum += mask.count_ones();
                }
                Self::Ranked(bits, ranks, v)
            }
            "blocks" => {
                let mut blocks = vec![None; has.len().div_ceil(BLOCK)];
                for i in indices() {
                    let block = blocks[i / BLOCK].get_or_insert_with(|| Box::new([[0; N]; BLOCK]));
                    block[i % BLOCK] = val(i);
                }
                Self::Blocks(blocks)
            }
            _ => unreachable!(),
        }
    }
    fn bytes(&self) -> usize {
        match self {
            Self::Dense(v) => v.capacity() * N,
            Self::Indexed(k, v) => k.capacity() * 4 + v.capacity() * N,
            Self::Ranked(b, r, v) => b.capacity() * 8 + r.capacity() * 4 + v.capacity() * N,
            Self::Blocks(b) => {
                b.capacity() * size_of::<Option<Box<[[u8; N]; BLOCK]>>>()
                    + b.iter().flatten().count() * BLOCK * N
            }
        }
    }
    fn lookup(&self, i: usize) -> u8 {
        match self {
            Self::Dense(v) => v[i][0],
            Self::Indexed(k, v) => k.binary_search(&(i as u32)).map_or(0, |x| v[x][0]),
            Self::Ranked(b, r, v) => {
                let mask = 1u64 << (i % 64);
                let word = b[i / 64];
                if word & mask == 0 {
                    0
                } else {
                    v[(r[i / 64] + (word & (mask - 1)).count_ones()) as usize][0]
                }
            }
            Self::Blocks(b) => b[i / BLOCK].as_ref().map_or(0, |v| v[i % BLOCK][0]),
        }
    }
}
fn measure<const N: usize>(bit: usize, has: &[bool], seq: &[usize], rand: &[usize]) {
    for k in ["dense", "indexed", "ranked", "blocks"] {
        let s = Store::<N>::build(k, has);
        for (i, b) in has.iter().enumerate() {
            assert_eq!(s.lookup(i), if *b { (1 + i % 254) as u8 } else { 0 });
        }
        for (access, trace) in [("sequential", seq), ("random", rand)] {
            for rep in 0..4 {
                let t = Instant::now();
                let mut check = 0u64;
                for &i in trace {
                    check += black_box(s.lookup(black_box(i))) as u64;
                }
                println!(
                    "{bit},{N},{},{},{k},{},{access},{rep},{},{},{}",
                    has.len(),
                    has.iter().filter(|x| **x).count(),
                    s.bytes(),
                    trace.len(),
                    t.elapsed().as_nanos(),
                    black_box(check)
                );
            }
        }
    }
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let input = fs::read(&args[1]).unwrap();
    let n = input.len();
    assert!(n > 0);
    let seq: Vec<_> = (0..200000).map(|i| i % n).collect();
    let mut x = 0xABC12389u32;
    let rand: Vec<_> = (0..200000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as usize % n
        })
        .collect();
    for (bit, width) in args[2]
        .split(',')
        .map(|v| v.parse::<usize>().unwrap())
        .enumerate()
    {
        let has: Vec<_> = input.iter().map(|b| b & (1 << bit) != 0).collect();
        macro_rules! go{($($w:literal),*)=>{match width {$($w=>measure::<$w>(bit,&has,&seq,&rand),)*_=>panic!("unsupported slot width {width}")}}}
        go!(8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128);
    }
}
