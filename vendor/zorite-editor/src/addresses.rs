//! Use the same Markdown token spans for pointing, opening and copying.
//! Never make the host guess which whitespace or punctuation was clicked.
use super::*;
use markdown_syntax::LinkHit;

pub(super) fn interactable(line: &str, explicit: bool) -> Vec<(Range<usize>, LinkHit)> {
    if !explicit {
        return markdown_syntax::links(line);
    }
    let mut scheme_case = None;
    // The dependency recognises lower-case bare schemes. Normalise just
    // those bytes for lexing and always extract the case-sensitive source.
    if line.contains("://") {
        for (i, _) in line.match_indices("://") {
            for n in [4usize, 5] {
                if let Some(prefix) = i.checked_sub(n).and_then(|j| line.get(j..i))
                    && prefix.bytes().any(|b| b.is_ascii_uppercase())
                    && prefix.eq_ignore_ascii_case(if n == 4 { "http" } else { "https" })
                {
                    scheme_case.get_or_insert_with(|| line.to_owned())[i - n..i]
                        .make_ascii_lowercase();
                }
            }
        }
    }
    let mut tokens = markdown_syntax::links(scheme_case.as_deref().unwrap_or(line));
    let mut until = 0;
    tokens.retain_mut(|(span, hit)| {
        if span.start < until || line[..span.start].ends_with('!') {
            return false;
        }
        let text = &line[span.clone()];
        match hit {
            LinkHit::Page(name) if text.starts_with("[[") => {
                if scheme_case.is_some() {
                    *name = zorite_markdown::syntax::wiki_target_display(&text[2..text.len() - 2])
                        .0
                        .to_string();
                }
            }
            LinkHit::Url(url) if text.starts_with('[') => {
                let Some(split) = text.find("](") else {
                    return false;
                };
                let start = span.start + split + 2;
                let target = &line[start..span.end - 1];
                if is_web(target.trim().trim_start_matches('<')) {
                    // Ignore balanced parentheses within a web address.
                    let mut depth = 1usize;
                    for (i, b) in line.as_bytes()[start..].iter().enumerate() {
                        match b {
                            b'(' => depth += 1,
                            b')' => depth -= 1,
                            _ => continue,
                        }
                        if depth == 0 {
                            span.end = start + i + 1;
                            break;
                        }
                    }
                    if depth != 0 {
                        return false;
                    }
                }
                *url = line[start..span.end - 1].trim().to_owned();
                if let Some(s) = url
                    .strip_prefix('<')
                    .and_then(|s| s.strip_suffix('>'))
                    .filter(|s| is_web(s))
                {
                    *url = s.to_owned();
                }
            }
            LinkHit::Url(url) => {
                let s = text.trim_end_matches([
                    '。', '！', '？', '，', '、', '；', '：', '”', '’', '»', '…', '）', '】', '*',
                ]);
                span.end = span.start + s.len();
                // The lexer strips trailing ')' and ']' indiscriminately.
                // Restore only the balanced closing delimiters of the address.
                let open = |a, b| {
                    s.bytes().fold(0usize, |n, c| {
                        if c == a {
                            n + 1
                        } else if c == b {
                            n.saturating_sub(1)
                        } else {
                            n
                        }
                    })
                };
                let (mut round, mut square) = (open(b'(', b')'), open(b'[', b']'));
                for b in &line.as_bytes()[span.end..] {
                    match b {
                        b')' if round > 0 => round -= 1,
                        b']' if square > 0 => square -= 1,
                        _ => break,
                    }
                    span.end += 1;
                }
                *url = line[span.clone()].to_owned();
            }
            _ => return false,
        }
        until = span.end;
        true
    });
    tokens
}

fn is_web(s: &str) -> bool {
    s.split_once("://").is_some_and(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")
    })
}

impl EditorState {
    pub(super) fn link_target(&self, offset: usize) -> Option<(String, bool)> {
        if !self.explicit_links
            || self.composition.is_some()
            || !self.content.is_char_boundary(offset)
        {
            return None;
        }
        let row = self.row_col(offset).0;
        let line = self.line_str(row);
        if self.scan_data().fence_odd[row] || line_edit::fence_marker(line).is_some() {
            return None;
        }
        let col = offset - self.line_starts()[row];
        interactable(line, true)
            .into_iter()
            .find_map(|(span, hit)| {
                if !span.contains(&col) {
                    return None;
                }
                match hit {
                    LinkHit::Page(target) => Some((target, true)),
                    LinkHit::Url(target) => Some((target, false)),
                    _ => None,
                }
            })
    }

    pub(super) fn follow_link_at(&self, offset: usize, cx: &mut Context<Self>) -> bool {
        let Some((target, wiki)) = self.link_target(offset) else {
            return false;
        };
        cx.emit(EditorEvent::FollowLocalLink {
            target: target.into(),
            wiki,
        });
        true
    }
    pub(super) fn copy_address(&self, offset: usize, cx: &mut Context<Self>) {
        if let Some((target, _)) = self.link_target(offset) {
            Self::write_plain_clipboard(target, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn address_ranges_and_opacity() {
        use super::*;
        for (s, expected) in [
            (
                "see (https://a.test/東京_(猫)).",
                "https://a.test/東京_(猫)",
            ),
            ("[title](https://a.test/abc_(1))", "https://a.test/abc_(1)"),
            ("HTTPS://пример.рф/Ёж！", "HTTPS://пример.рф/Ёж"),
            ("`https://no` ![x](http://no) [[Cat|kitty]]", "Cat"),
            ("[go](<https://a.test>)", "https://a.test"),
            ("[go](<https://a.test/東京_(1)>)", "https://a.test/東京_(1)"),
            ("[local](../Moscow%20A.md#X)", "../Moscow%20A.md#X"),
        ] {
            let t = interactable(s, true);
            assert_eq!(t.len(), 1, "{s}");
            let (span, hit) = &t[0];
            assert!(s.get(span.clone()).is_some());
            match hit {
                LinkHit::Page(t) | LinkHit::Url(t) => assert_eq!(t, expected),
                _ => panic!(),
            }
        }
        assert!(interactable("![[image]] `https://a.test` #tag", true).is_empty());
    }
}
