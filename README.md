# perceptual-simhash

Rust implementation of 64-bit SimHash over overlapping word trigrams.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-simhash.git perceptual-simhash
```

```rust
let text = "A sequence of words repeated across the document. ".repeat(8);
let signature = perceptual_simhash::hash(&text);
assert!(signature.is_some());
```

Pass UTF-8 text as `&str`. The function applies NFKC normalization and Unicode case folding, then groups letters, numbers and underscores into words. Fewer than three words yield `None`.

The `Option<String>` holds a 16-digit lowercase hexadecimal hash, including leading zeros. Compare the 64 decoded bits by Hamming distance.

Each three-word window contributes a BLAKE2b-64 digest. Repeated trigrams vote each time they occur. A strict majority sets a bit, so ties produce zero.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
