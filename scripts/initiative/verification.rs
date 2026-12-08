// Microbench of exact-byte comparison and byte-line indexing, independent of production storage.
use std::{
    env, fs,
    hint::black_box,
    io::{self, Read},
    path::Path,
    time::Instant,
};
fn full(path: &Path, expected: &[u8]) -> io::Result<bool> {
    Ok(fs::read(path)? == expected)
}
fn stream(path: &Path, expected: &[u8], scratch: &mut [u8]) -> io::Result<bool> {
    let mut file = fs::File::open(path)?;
    let mut offset = 0;
    loop {
        let n = match file.read(scratch) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            r => r?,
        };
        if n == 0 {
            return Ok(offset == expected.len());
        }
        if expected.get(offset..offset + n) != Some(&scratch[..n]) {
            return Ok(false);
        }
        offset += n;
    }
}
fn starts(text: &[u8]) -> Vec<usize> {
    std::iter::once(0)
        .chain(
            text.iter()
                .enumerate()
                .filter(|(_, b)| **b == b'\n')
                .map(|(i, _)| i + 1),
        )
        .collect()
}
fn update(ix: &[usize], a: usize, b: usize, new: &[u8]) -> Vec<usize> {
    let l = ix.partition_point(|x| *x <= a);
    let r = ix.partition_point(|x| *x <= b);
    let mut out = Vec::with_capacity(ix.len() + new.len());
    out.extend_from_slice(&ix[..l]);
    out.extend(
        new.iter()
            .enumerate()
            .filter(|(_, v)| **v == b'\n')
            .map(|(i, _)| a + i + 1),
    );
    out.extend(ix[r..].iter().map(|x| x - (b - a) + new.len()));
    out
}
fn main() -> io::Result<()> {
    let dir = env::args().nth(1).unwrap();
    fs::create_dir(&dir)?;
    println!("task,units,method,rep,ns");
    for (count, size) in [(100, 8192), (4, 1048576)] {
        let data: Vec<_> = (0..size).map(|i| (i % 251) as u8).collect();
        let mut buf = vec![0; 65536];
        let paths: Vec<_> = (0..count)
            .map(|i| Path::new(&dir).join(format!("{count}-{i}.md")))
            .collect();
        for p in &paths {
            fs::write(p, &data)?;
        }
        for r in 0..31 {
            for m in if r % 2 == 0 { [0, 1] } else { [1, 0] } {
                let t = Instant::now();
                for p in &paths {
                    assert!(if m == 0 {
                        full(p, &data)?
                    } else {
                        stream(p, &data, &mut buf)?
                    });
                }
                println!("verify,{count},{m},{r},{}", t.elapsed().as_nanos());
            }
        }
        let p = &paths[0];
        for i in [0, size - 1] {
            let mut altered = data.clone();
            altered[i] ^= 7;
            fs::write(p, altered)?;
            assert!(!full(p, &data)? && !stream(p, &data, &mut buf)?);
        }
        fs::remove_file(p)?;
        assert!(full(p, &data).is_err() && stream(p, &data, &mut buf).is_err());
    }
    for k in [10, 100, 1024, 4096] {
        let original: Vec<_> = b"abc\r\n1234567\n"
            .iter()
            .cycle()
            .take(k * 1024)
            .copied()
            .collect();
        let ix = starts(&original);
        let insert = "東\r\n".as_bytes();
        for r in 0..31 {
            let a = original.len() * (1 + r % 3) / 4;
            let b = a + 1;
            let source = [&original[..a], insert, &original[b..]].concat();
            let expected = starts(&source);
            for m in if r % 2 == 0 { [1, 0] } else { [0, 1] } {
                let t = Instant::now();
                let v = if m == 0 {
                    starts(black_box(&source))
                } else {
                    update(black_box(&ix), a, b, insert)
                };
                let ns = t.elapsed().as_nanos();
                assert_eq!(v, expected);
                println!("index,{k},{m},{r},{ns}");
            }
        }
    }
    fs::remove_dir_all(dir)
}
