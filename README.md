# simhash

Version 0.1.0

Rust implementation of 64-bit SimHash over overlapping word trigrams.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| Python 3.14 | **95.80%** | 15.53×–34.78× | 4/4 | 4/4 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-simhash.git --branch main simhash
```

```rust
let text = "A sequence of words repeated across the document. ".repeat(8);
let signature = simhash::hash(&text);
assert!(signature.is_some());
```

Pass UTF-8 text as `&str`. The function applies NFKC normalization and Unicode case folding, then groups letters, numbers and underscores into words. Fewer than three words yield `None`.

The `Option<String>` holds a 16-digit lowercase hexadecimal hash, including leading zeros. Compare the 64 decoded bits by Hamming distance.

Each three-word window contributes a BLAKE2b-64 digest. Repeated trigrams vote each time they occur. A strict majority sets a bit, so ties produce zero.

Text preparation uses Unicode 16.0 for NFKC, case folding and word categories, matching Python 3.14. Use the same Unicode tables for indexing and lookup to keep word boundaries consistent.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. Python 3.14

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| ASCII 305 B | **93.56% less** | 15.53× | 27.21 | 422.561 |
| Latin 6272 B | **97.12% less** | 34.78× | 780.547 | 27,146.575 |
| Unicode 7920 B | **94.58% less** | 18.47× | 876.94 | 16,192.952 |
| Long 34788 B | **97.01% less** | 33.47× | 3,570.808 | 119,502.632 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 25 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| ASCII 305 B | 29.37 | 1453.5 | 36,751 |
| Latin 6272 B | 1104.2 | 54,244 | 1281.2 |
| Unicode 7920 B | 1412.2 | 40,386 | 1140.3 |
| Long 34788 B | 4415.6 | 189,558 | 280.0 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 32.55 | 624.5 | 2.06 | 17.73 | 1.34 | 7.20 |
| Latin 6272 B | 993.0 | 25,111 | 2.18 | 17.73 | 1.46 | 7.20 |
| Unicode 7920 B | 911.5 | 15,444 | 2.24 | 17.98 | 1.52 | 7.20 |
| Long 34788 B | 4111.1 | 104,132 | 2.18 | 18.11 | 1.46 | 7.52 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 305 | 1,345 | 1,345 | 3 / 4 | 1,345 | 16 |
| Latin 6272 B | 6,272 | 39,056 | 39,056 | 3 / 9 | 39,056 | 16 |
| Unicode 7920 B | 7,920 | 40,704 | 40,704 | 3 / 10 | 40,704 | 16 |
| Long 34788 B | 34,788 | 131,088 | 131,088 | 2 / 11 | 131,088 | 16 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 43.94 | 10.69 | 32.55 | 0 | 99.99% | 1837 | 0 | 1 |
| Latin 6272 B | 2869.8 | 7.66 | 989.5 | 3.52 | 99.94% | 64 | 0 | 1 |
| Unicode 7920 B | 804.9 | 8.61 | 911.5 | 0 | 99.60% | 57 | 0 | 1 |
| Long 34788 B | 5285.2 | 9.29 | 4104.7 | 6.36 | 99.98% | 14 | 0 | 1 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 1.86 | 2.06 | 1.30 | 132 | 0 |
| Latin 6272 B | 1.81 | 2.18 | 1.41 | 132 | 0 |
| Unicode 7920 B | 1.80 | 2.24 | 1.47 | 132 | 0 |
| Long 34788 B | 1.84 | 2.18 | 1.41 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| Latin 6272 B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| Unicode 7920 B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| Long 34788 B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with simhash 2.1.2 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 78.98 | 202.0 | 97.29 | 36.46 | yes |
| Latin 6272 B | 3225.1 | 4800.6 | 3223.9 | 36.61 | yes |
| Unicode 7920 B | 2018.0 | 4100.7 | 2605.1 | 36.85 | yes |
| Long 34788 B | 16,478 | 41,898 | 17,411 | 36.61 | yes |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Input sizes count UTF-8 bytes before normalization. The cases cover ASCII, Portuguese, mixed scripts and a longer sequence of numbered entries.

The independent Python reference normalizes the full text, computes an eight-byte BLAKE2b digest for each word trigram and tallies the votes with a strict majority. All four 16-digit signatures matched.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust feeds borrowed word slices and separators directly into each trigram digest. A single pass updates 64 signed counters, so the algorithm keeps no list of digests. A positive counter sets the bit and a tie leaves it clear, reproducing the reference’s strict majority.

`perceptual_core::text::with_words` borrows lowercase ASCII directly and converts uppercase ASCII in a single copy. For other input, it skips full normalization only when the Unicode quick check confirms NFKC for the entire string.

### Core dependency

Cargo fetches `perceptual-core` with the `text` feature. MinHash and SimHash share its Unicode tables for normalization, case folding and word boundaries. Cargo selects a compatible version from the `release/0.1` branch. If your application stores signatures, keep its `Cargo.lock` under version control and check existing signatures before updating dependencies.

**Compatibility.** The suite checks all 64 bits and the absence of a result for short inputs. All 105,494 cases match the reference. They include 99,825 sequences from the five columns of the Unicode 16 normalization suite, each embedded in a word context. A separate check covers every Unicode scalar in four contexts for a total of 4,448,256 word preparation checks.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-simhash/blob/main/LICENSE).
