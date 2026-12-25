//! SimHash takes a strict bitwise majority of BLAKE2b-64 hashes of word trigrams.

use blake2::{digest::consts::U8, Blake2b, Digest};

/// Hashes at least three normalized words, counting repeated trigrams separately.
pub fn hash(words: &[&str]) -> String {
    debug_assert!(words.len() >= 3);
    let mut weights = [0i64; 64];
    for triple in words.windows(3) {
        let digest = Blake2b::<U8>::new()
            .chain_update(triple[0])
            .chain_update(b" ")
            .chain_update(triple[1])
            .chain_update(b" ")
            .chain_update(triple[2])
            .finalize();
        let bits = u64::from_be_bytes(digest.into());
        for (bit, weight) in weights.iter_mut().enumerate() {
            *weight += if bits & (1u64 << bit) != 0 { 1 } else { -1 };
        }
    }
    let mut signature = 0u64;
    for (bit, weight) in weights.into_iter().enumerate() {
        if weight > 0 {
            signature |= 1u64 << bit;
        }
    }
    format!("{signature:016x}")
}

#[test]
fn hashes_a_single_utf8_trigram() {
    assert_eq!(hash(&["foto", "com", "café"]), "05f4956b7ae7ef0e");
}

#[test]
fn clears_tied_bits_and_preserves_leading_zeros() {
    assert_eq!(hash(&["sol", "mar", "e", "céu"]), "0048002111002284");
}

#[test]
fn takes_a_majority_across_overlapping_trigrams() {
    assert_eq!(hash(&["a", "b", "c", "d", "e"]), "b8cc82868b2378b2");
}

#[test]
fn counts_each_occurrence_of_a_trigram() {
    assert_eq!(hash(&["a", "b", "a", "b", "a"]), "450a180bab222d9a");
}
