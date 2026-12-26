#![doc = include_str!("../README.md")]
//! SimHash of overlapping word trigrams using BLAKE2b-64.
#![forbid(unsafe_code)]

mod algorithm;
use perceptual_core::text;

/// Return a 16-digit lowercase hexadecimal fingerprint, including leading zeros.
///
/// NFKC normalization and Unicode case folding precede word splitting.
/// Returns None if the input contains fewer than three words.
pub fn hash(input: &str) -> Option<String> {
    text::with_words(input, algorithm::hash)
}

#[test]
fn hashes_normalized_trigrams() {
    assert_eq!(
        hash("ＦＯＴＯ com, CAFE\u{301}!").as_deref(),
        Some("05f4956b7ae7ef0e")
    );
}

#[test]
fn ignores_short_and_normalizes_unicode_text() {
    assert_eq!(hash("Só duas!"), None);
    let key = hash(&"Ａção Straße, CAFÉ １２３. ".repeat(14));
    assert!(key.is_some());
    assert_eq!(key, hash(&"ação strasse cafe\u{301} 123 ".repeat(14)));
}

#[test]
fn uses_unicode_16_for_word_boundaries_and_normalization() {
    assert!(hash("a b \u{a7f1}").is_none());
    assert!(hash("a b \u{1c89}").is_some());
    assert_eq!(hash("a b \u{1c89}"), hash("a b \u{1c8a}"));
}
