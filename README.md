# perceptual-simhash

Rust implementation of 64-bit SimHash over overlapping word trigrams.

## Usage

From a Rust application, point Cargo to your checkout of this library. Adjust the path to its location. Cargo fetches the optimized core automatically.

```sh
cargo add --path ../perceptual-simhash
```

```rust
let text = "A sequence of words repeated across the document. ".repeat(8);
let signature = perceptual_simhash::hash(&text);
assert!(signature.is_some());
```

Pass UTF-8 text as `&str`. The function applies NFKC normalization and Unicode case folding, then groups letters, numbers and underscores into words. Fewer than three words yield `None`.

The `Option<String>` holds a 16-digit lowercase hexadecimal hash, including leading zeros. Compare the 64 decoded bits by Hamming distance.

Each three-word window contributes a BLAKE2b-64 digest. Repeated trigrams vote each time they occur. A strict majority sets a bit, so ties produce zero.

Text preparation uses Unicode 16.0 for NFKC, case folding and word categories, matching Python 3.14. Changing Unicode versions may change word boundaries and previously stored fingerprints.

## Implementation notes

Rust feeds borrowed word slices and separators directly into each trigram digest. A single pass updates 64 signed counters, so the algorithm keeps no list of digests. A positive counter sets the bit and a tie leaves it clear, reproducing the reference’s strict majority.

The speedup comes from `perceptual-core::text::with_words`. It borrows lowercase ASCII, uses direct ASCII case conversion where needed and skips full Unicode normalization only when the entire input is known to be in NFKC. The trigram and signature calculations are unchanged.

### Core dependency

Cargo fetches [`perceptual-core` 0.1.1 at `af263ec2`](https://github.com/3esmit/perceptual-core/commit/af263ec2d75f7cc13195be66c73bb2b6fdaedf9e) with the `text` feature. MinHash and SimHash share the same revision. The core fixes all three Unicode table versions. This library works in an isolated checkout without a sibling core directory or a Cargo override. Run `cargo tree -i perceptual-core` here to check the resolved source.

**Compatibility.** The v6 and v7 builds matched the references on 105,494 text cases per API, including 99,825 cases built by placing the five columns of the Unicode 16 normalization test file in a word context. Checks covered the complete word sequence, all 128 MinHash values, all 64 SimHash bits and the absence of a result for short inputs. A separate sweep exercised every Unicode scalar in four contexts for word preparation, with 4,448,256 checks per version.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 4 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Input sizes count UTF-8 bytes before normalization. The cases cover ASCII, Portuguese, mixed scripts and a longer sequence of numbered entries.

The v7 benchmark loaded the pinned 0.1.1 Git revision directly. Both releases used identical Rust source for text processing.

The independent Python reference normalizes the full text, computes an eight-byte BLAKE2b digest for each word trigram and tallies the votes with a strict majority. All four 16-digit signatures matched.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and Python 3.14

All 4 outputs matched. Rust had a lower median in 4 of 4 cases. Each row uses 51 warm Rust calls and 25 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 15.92 | 27.21 | 29.37 | 422.6 | 1453.5 | 15.530× | 36,751 |
| Latin 6272 B | 508.1 | 780.5 | 1104.2 | 27,147 | 54,244 | 34.779× | 1281.2 |
| Unicode 7920 B | 477.4 | 876.9 | 1412.2 | 16,193 | 40,386 | 18.465× | 1140.3 |
| Long 34788 B | 2732.3 | 3570.8 | 4415.6 | 119,503 | 189,558 | 33.467× | 280.0 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 32.55 | 624.5 | 2.06 | 17.73 | 1.34 | 7.20 |
| Latin 6272 B | 993.0 | 25,111 | 2.18 | 17.73 | 1.46 | 7.20 |
| Unicode 7920 B | 911.5 | 15,444 | 2.24 | 17.98 | 1.52 | 7.20 |
| Long 34788 B | 4111.1 | 104,132 | 2.18 | 18.11 | 1.46 | 7.52 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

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

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Earlier optimization study · v5 and v6</summary>

The earlier study compared v5 and v6 using 36 batches of 13 calls per implementation and input. These medians are in µs. Wins count batches with a lower median than the preceding Rust implementation.

| Input | Prior Rust µs | Optimized Rust µs | Reference µs | Time saved vs prior | Reference / optimized | Wins vs prior |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 24.17 | 15.26 | 418.4 | 36.9% | 27.42× | 36/36 |
| Latin 6272 B | 653.6 | 442.3 | 10,728.0 | 32.3% | 24.26× | 36/36 |
| Unicode 7920 B | 563.1 | 466.7 | 8,638.4 | 17.1% | 18.51× | 33/36 |
| Long 34788 B | 3,863.7 | 2,459.0 | 62,354.0 | 36.4% | 25.36× | 36/36 |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-simhash/blob/fcac761859388b165e95704b47f271bfcd82e768/LICENSE).
