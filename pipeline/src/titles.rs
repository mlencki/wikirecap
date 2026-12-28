use std::borrow::Cow;

use bstr::ByteSlice;

/// Newer dumps write `The_"Big"_Cat` as `"The_\"Big\"_Cat"`: pageviews since 2023-03, the
/// clickstream since 2024-04. Older ones have titles that merely start and end with a quote.
#[must_use]
pub fn unescape(title: &[u8]) -> Cow<'_, [u8]> {
    let inner = title.strip_prefix(b"\"").and_then(|rest| rest.strip_suffix(b"\""));
    match inner {
        Some(inner) if inner.contains_str(br#"\""#) => Cow::Owned(inner.replace(br#"\""#, br#"""#)),
        _ => Cow::Borrowed(title),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescapes_only_the_new_spelling() {
        for (written, title) in [
            (r#""The_\"Big\"_Cat""#, r#"The_"Big"_Cat"#),
            (r#""\"Big\"_Cat""#, r#""Big"_Cat"#),
            (r#""\"Cat!\"""#, r#""Cat!""#),
            (r#""Cat!""#, r#""Cat!""#),
            (r#""Big"_Cat"#, r#""Big"_Cat"#),
            (r"Cat\Dog", r"Cat\Dog"),
            ("\"", "\""),
        ] {
            assert_eq!(unescape(written.as_bytes()), title.as_bytes(), "{written}");
        }
    }
}
