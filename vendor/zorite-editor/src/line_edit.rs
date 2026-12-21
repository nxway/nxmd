//! Plan one source replacement. The editor records it as one undoable edit.
use crate::markdown_syntax::{blockquote_prefix, list_prefix, task_prefix};
use std::ops::Range;

pub(crate) fn newline(
    source: &str,
    mut range: Range<usize>,
    hard: bool,
    markdown: bool,
) -> (Range<usize>, String) {
    // End on a CRLF row can be reported between its two bytes.
    for offset in [&mut range.start, &mut range.end] {
        if source.as_bytes().get(*offset) == Some(&b'\n')
            && *offset > 0
            && source.as_bytes()[*offset - 1] == b'\r'
        {
            *offset -= 1;
        }
    }
    let before = &source[..range.start];
    let start = before.rfind('\n').map_or(0, |n| n + 1);
    let rest = &source[start..];
    let end = rest.find('\n').unwrap_or(rest.len());
    let line = rest[..end].strip_suffix('\r').unwrap_or(&rest[..end]);
    let eol = if rest[..end].ends_with('\r')
        || (end == rest.len()
            && before
                .rsplit_once('\n')
                .is_some_and(|(prior, _)| prior.ends_with('\r')))
    {
        "\r\n"
    } else {
        "\n"
    };
    if !markdown || fenced(&source[..start], line) {
        return (range, eol.into());
    }
    let quote = blockquote_prefix(line).unwrap_or(0);
    if range.start < start + quote {
        return (range, eol.into());
    }
    let body = &line[quote..];
    let mut insertion = String::new();
    if hard {
        // A Markdown hard break terminates inline content. On a blank row
        // the same two spaces would become selectable indentation.
        let left = &before[(start + quote).min(range.start)..];
        let marker = task_prefix(left)
            .map(|(len, ..)| len)
            .or_else(|| list_prefix(left).map(|(len, ..)| len))
            .unwrap_or(0);
        if !left[marker..].trim_matches([' ', '\t']).is_empty() {
            let spaces = left
                .bytes()
                .rev()
                .take_while(|&b| b == b' ')
                .take(2)
                .count();
            insertion.push_str(&" ".repeat(2 - spaces));
        }
    }
    insertion.push_str(eol);
    insertion.push_str(&line[..quote]);
    // On a hanging continuation, Enter resumes the owning item's list.
    let owner = if list_prefix(body).is_some() {
        Some(body)
    } else {
        continuation_owner(&source[..start], &line[..quote], body)
    };
    if let Some((marker, (prefix, indent, ..))) = owner.and_then(|m| Some((m, list_prefix(m)?))) {
        let content = task_prefix(marker).map_or(prefix, |(len, ..)| len);
        let item = list_prefix(body).is_some();
        if range.is_empty() && !hard && item && body[content..].trim().is_empty() {
            // An empty child ends just its own level. Use the actual parent's
            // marker (including a mixed list's delimiter), never a guessed
            // number of spaces. A standalone indented item has no parent.
            let mut next = String::new();
            if indent > 0 {
                for prior in source[..start].lines().rev() {
                    let Some(prior) = prior.strip_prefix(&line[..quote]) else {
                        break;
                    };
                    if prior.trim().is_empty() || leading_bytes(prior) >= indent {
                        continue;
                    }
                    if list_prefix(prior).is_some() {
                        next_marker(prior, &mut next);
                        break;
                    }
                    if leading_bytes(prior) == 0 {
                        break;
                    }
                }
            }
            return (start + quote..start + line.len(), next);
        }
        // Splitting the marker itself must not invent a second checkbox.
        if !item || range.start >= start + quote + content {
            if hard {
                insertion.push_str(&marker[..indent]);
                for byte in marker[indent..content].bytes() {
                    insertion.push(if byte == b'\t' { '\t' } else { ' ' });
                }
            } else {
                next_marker(marker, &mut insertion);
            }
        }
    } else if hard {
        insertion.push_str(&body[..body.len() - body.trim_start_matches([' ', '\t']).len()]);
    }
    (range, insertion)
}

pub(crate) fn leading_bytes(text: &str) -> usize {
    text.len() - text.trim_start_matches([' ', '\t']).len()
}

pub(crate) fn remove_indent(text: &str, width: usize) -> usize {
    if text.starts_with('\t') {
        1
    } else {
        text.bytes().take(width).take_while(|&b| b == b' ').count()
    }
}

fn continuation_owner<'a>(previous: &'a str, quote: &str, body: &str) -> Option<&'a str> {
    let ws = leading_bytes(body);
    if ws == 0 {
        return None;
    }
    let mut loose = false;
    for prior in previous.lines().rev() {
        if prior.trim().is_empty() {
            loose = true;
            continue;
        }
        let prior = prior.strip_prefix(quote)?;
        if let Some((prefix, indent, ..)) = list_prefix(prior) {
            if ws >= prefix || (!loose && ws >= indent) {
                return Some(prior);
            }
            if indent == 0 {
                break;
            }
        } else if !prior.starts_with([' ', '\t']) {
            break;
        }
    }
    None
}

fn next_marker(item: &str, out: &mut String) {
    let Some((prefix, indent, ordered, _)) = list_prefix(item) else {
        return;
    };
    let digits = &item[indent..prefix - 2];
    // Preserve leading zeros, delimiter, separator and the existing item.
    // Never use the scanner's display fallback for out-of-range ordinals.
    if ordered
        && let Ok(n) = digits.parse::<u32>()
        && let Some(next) = n.checked_add(1)
    {
        out.push_str(&item[..indent]);
        let next = next.to_string();
        out.extend(std::iter::repeat_n(
            '0',
            digits.len().saturating_sub(next.len()),
        ));
        out.push_str(&next);
        out.push_str(&item[prefix - 2..prefix]);
    } else {
        out.push_str(&item[..prefix]);
    }
    if let Some((end, ..)) = task_prefix(item) {
        out.push_str("[ ]");
        out.push(if item.as_bytes().get(end - 1) == Some(&b'\t') {
            '\t'
        } else {
            ' '
        });
    }
}

/// A Tab inside a list affects the row, including its hanging paragraphs.
/// A normal prose or code caret receives literal spaces at the insertion site.
pub(crate) fn list_line(previous: &str, line: &str) -> bool {
    if fenced(previous, line) {
        return false;
    }
    let q = blockquote_prefix(line).unwrap_or(0);
    let body = &line[q..];
    q != 0
        || list_prefix(body).is_some()
        || continuation_owner(previous, &line[..q], body).is_some()
}

/// Return the indentation point within a line. Keep quoted lists inside
/// their enclosing quote. Ordinary indentation stays at the line start.
pub(crate) fn indentation_point(line: &str) -> usize {
    let quote = blockquote_prefix(line).unwrap_or(0);
    let body = &line[quote..];
    if list_prefix(body).is_some() || body.starts_with([' ', '\t']) {
        quote
    } else {
        0
    }
}

pub(crate) fn fenced(previous: &str, current: &str) -> bool {
    previous.lines().fold(None, advance_fence).is_some() || fence_marker(current).is_some()
}

/// An example containing three backticks cannot close a longer Markdown
/// fence. Share this rule with the editor's cached per-line scan.
pub(super) fn advance_fence(open: Option<(u8, usize)>, line: &str) -> Option<(u8, usize)> {
    let Some((ch, len, suffix)) = fence_marker(line) else {
        return open;
    };
    match open {
        Some((mark, width)) if mark == ch && len >= width && suffix.trim().is_empty() => None,
        None => Some((ch, len)),
        _ => open,
    }
}

pub(super) fn fence_marker(line: &str) -> Option<(u8, usize, &str)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let ch = *trimmed.as_bytes().first()?;
    if !matches!(ch, 96 | 126) {
        return None;
    }
    let len = trimmed.bytes().take_while(|&b| b == ch).count();
    (len >= 3).then_some((ch, len, &trimmed[len..]))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn end(s: &str, hard: bool) -> String {
        let (r, t) = newline(s, s.len()..s.len(), hard, true);
        let mut out = s.to_owned();
        out.replace_range(r, &t);
        out
    }
    #[test]
    fn nested_exits_and_marker_spelling() {
        for (src, result) in [
            ("- [x]", ""),
            ("- parent\n    + [ ] ", "- parent\n- "),
            ("007) [X] 東京\r\n    - ", "007) [X] 東京\r\n008) [ ] "),
            ("7. root\n  * parent\n    - ", "7. root\n  * parent\n  * "),
            ("> - [ ] one\n>     2. ", "> - [ ] one\n> - [ ] "),
            ("099. note", "099. note\n100. "),
            ("0009) task", "0009) task\n0010) "),
            ("4294967296. big", "4294967296. big\n4294967296. "),
            ("1)\t[X]\ttext", "1)\t[X]\ttext\n2)\t[ ]\t"),
            ("    ~~~rs\n    - literal", "    ~~~rs\n    - literal\n"),
        ] {
            assert_eq!(end(src, false), result);
        }
        let src = "007) [X] first\r\n008) next";
        assert_eq!(
            newline(src, 10..12, false, true),
            (10..12, "\r\n008) [ ] ".into())
        );
        assert_eq!(newline(src, 6..6, false, true), (6..6, "\r\n".into()));
    }

    #[test]
    fn loose_nested_item_resumes_its_owning_list() {
        let source = "7. Outer\n   1. Inner\n\n   continued";
        assert_eq!(end(source, false), format!("{source}\n8. "));
        assert_eq!(end(source, true), format!("{source}  \n   "));
        let tight = "7. Outer\n   1. Inner\n   continued";
        assert_eq!(end(tight, false), format!("{tight}\n   2. "));
        let independent = "1. Earlier\n\nUnrelated\n\n   prose";
        assert_eq!(end(independent, false), format!("{independent}\n"));
    }

    #[test]
    fn hard_break_on_blank_row_does_not_create_selectable_spaces() {
        for eol in ["\n", "\r\n"] {
            let source = format!("МММ{eol}");
            assert_eq!(end(&source, true), format!("{source}{eol}"));
        }
    }

    #[test]
    fn hard_break_only_marks_inline_content_before_the_selection() {
        for (source, caret, insertion) in [
            ("word", 0, "\n"),
            ("word", 2, "  \n"),
            (" ", 1, "\n "),
            ("> ", 2, "\n> "),
            ("- ", 2, "\n  "),
            ("- [ ] ", 6, "\n      "),
            ("- body", 6, "  \n  "),
        ] {
            assert_eq!(newline(source, caret..caret, true, true).1, insertion);
        }
        assert_eq!(newline("one", 0..3, true, true), (0..3, "\n".into()));
    }

    #[test]
    fn source_breaks() {
        assert_eq!(end("hello", false), "hello\n");
        assert_eq!(end("hello ", true), "hello  \n");
        assert_eq!(end("a\r\nb", true), "a\r\nb  \r\n");
        assert_eq!(end("   7) [x] task", false), "   7) [x] task\n   8) [ ] ");
        assert_eq!(end("   * task", true), "   * task  \n     ");
        assert_eq!(end("   * ", false), "");
        assert_eq!(
            end("7) [x] Task  \n       continued", false),
            "7) [x] Task  \n       continued\n8) [ ] "
        );
        assert_eq!(end("> quote", true), "> quote  \n> ");
        assert_eq!(end("~~~rs\n- literal", true), "~~~rs\n- literal\n");
        let (r, t) = newline("a\r\nb", 2..2, false, true);
        assert_eq!((r, t), (1..1, "\r\n".into()));
    }
}
