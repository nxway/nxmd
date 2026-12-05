#[path = "../../vendor/zorite-editor/src/literal_find.rs"]
pub mod literal_find;
#[test]
fn independent_folded_text_oracle() {
    use unicase::UniCase;
    use unicode_segmentation::UnicodeSegmentation;
    let mut cases = Vec::new();
    for n in [0, 1, 62, 63, 64, 65, 127, 128, 129, 255, 256, 257, 511] {
        cases.push(format!(
            "{}Straße\r\n{}",
            "a".repeat(n),
            "a".repeat(513 - n)
        ));
    }
    let atoms = [
        "ab",
        "A",
        "ß",
        "İ",
        "ſ",
        "Σς",
        "ﬃ",
        "👩‍💻",
        "🇺🇸",
        "ПрИвЕт",
        "東京",
        "é",
        "e\u{301}",
        "\r\n",
        "\n",
    ];
    let mut seed = 0x9fe0c77au32;
    for _ in 0..48 {
        let mut s = String::new();
        for _ in 0..180 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(atoms[seed as usize % atoms.len()]);
        }
        cases.push(s)
    }
    let mut total = 0;
    let mut intervals = 0;
    for src in cases {
        let mut folded = String::new();
        let mut map = Vec::new();
        for (i, g) in src.grapheme_indices(true) {
            let t = UniCase::new(g).to_folded_case();
            folded.push_str(&t);
            map.extend(std::iter::repeat_n((i..i + g.len(), folded.len()), t.len()));
        }
        for q in [
            "",
            "a",
            "aa",
            "ss",
            "S",
            "sΣ",
            "i",
            "\u{307}",
            "FF",
            "fi",
            "💻",
            "🇺",
            "привЕТ",
            "東京",
            "É",
            "\u{301}",
            "\n",
            "\r",
            "\r\n",
            "ΣΣ",
        ] {
            let needle = UniCase::new(q).to_folded_case();
            let mut expected = Vec::new();
            let mut pos = 0;
            while !q.is_empty()
                && let Some(n) = folded[pos..].find(&needle)
            {
                let first = n + pos;
                let last = first + needle.len() - 1;
                expected.push(map[first].0.start..map[last].0.end);
                pos = map[last].1;
            }
            let m = literal_find::LiteralMatches::scan(&src, q, || false).unwrap();
            assert_eq!(expected.len(), m.len());
            for (i, r) in expected.iter().enumerate() {
                assert_eq!(m.range(i).as_ref(), Some(r))
            }
            assert!(m.range(expected.len()).is_none());
            for a in (0..=src.len()).step_by(17) {
                for size in [1, 63, 64, 65, 192] {
                    let b = a + size;
                    assert_eq!(
                        m.intersecting(a..b),
                        expected.partition_point(|r| r.end <= a)
                            ..expected.partition_point(|r| r.start < b)
                    );
                    intervals += 1;
                }
            }
            total += 1;
        }
    }
    println!(
        "{total} independent count/range comparisons; {intervals} visible-interval comparisons"
    );
}
