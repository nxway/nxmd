//! Explicit editor gestures are the only route to the platform browser.
//! Parsing a note or hovering a link never asks the OS to open a target.
use super::{Context, Window, Workspace};
use anyhow::{Result, ensure};
use url::Url;

fn web_address(target: &str) -> Result<Url> {
    let (scheme, rest) = target.split_once("://").unwrap_or_default();
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    ensure!(
        (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
            && !authority.is_empty()
            && !authority.contains('@')
            && !target.chars().any(|c| c.is_control()
                || c.is_whitespace()
                || matches!(c,'\\'|'"'|'<'|'>'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')),
        "Expected an HTTP or HTTPS address without credentials or spaces"
    );
    let url = Url::parse(target)?;
    ensure!(
        matches!(url.scheme(), "http" | "https")
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none(),
        "Invalid web address"
    );
    Ok(url)
}

impl Workspace {
    pub(super) fn follow_link(
        &mut self,
        raw: &str,
        wiki: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        if !wiki
            && raw.split_once(':').is_some_and(|(scheme, _)| {
                scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")
            })
        {
            cx.open_url(web_address(raw)?.as_str());
            return Ok(());
        }
        self.follow_local_link(raw, wiki, w, cx)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_explicit_web_addresses() {
        for denied in [
            "http:note",
            "http:///path",
            "https://",
            "https://:8/a",
            "https://u@host",
            "https://foo\n.test",
            "https://example.test/\"",
            "https://example.test\\folder",
            "http://host/\u{202e}rev",
            "https://[::1",
            "file:///documents",
            "mailto:x@y",
            "shell:AppsFolder",
            "//host",
            "javascript:alert(1)",
            "data:text/plain,abc",
        ] {
            assert!(super::web_address(denied).is_err(), "{denied}");
        }
        for allowed in [
            "HtTpS://例え.テスト/λ?q=1&b=2#章",
            "http://[::1]:8000",
            "https://example.test/a%20b",
        ] {
            assert!(super::web_address(allowed).is_ok(), "{allowed}");
        }
    }
}
