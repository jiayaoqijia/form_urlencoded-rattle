# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `form_urlencoded`

Copyright (c) 2013-2016 The rust-url developers, under the [MIT](licenses/form_urlencoded/LICENSE-MIT) or
[Apache-2.0](licenses/form_urlencoded/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `form_urlencoded/src/lib.rt`, `form_urlencoded/src/serializer.rt` | The interface of version 1.2.3, in its `src/lib.rs`: the names, the signatures, what each function does, and the texts of the panics. The shortest functions are as there |
| `form_urlencoded/src/read.rt`, `form_urlencoded/src/write.rt` | Which pairs and pieces it gives, and when it borrows. The code is new |
| `example/src/main.rt` | The example of its documentation |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Our other repositories

By the same authors and under the same license:

| Files | From |
|:--|:--|
| `form_urlencoded/src/scan.rt`, the tables in `read.rt` and `write.rt`, `specs/Percent.antt`, `specs/Laws/Percent.antt`, and `Runs`, `Lanes`, `Values` and `Escapes` in `proofs` | [percent-encoding-rattle](https://github.com/jiayaoqijia/percent-encoding-rattle), with changes |
| The table of characters in `form_urlencoded/specs/Utf8.antt` | [utf8parse-rattle](https://github.com/jiayaoqijia/utf8parse-rattle) |

## The definition

`form_urlencoded/specs/Form.antt` follows the steps of the [URL
standard](https://url.spec.whatwg.org/#application/x-www-form-urlencoded) of the WHATWG, and
`form_urlencoded/specs/Utf8.antt` those of its [encoding standard](https://encoding.spec.whatwg.org/#utf-8-decoder).
They copy no text from there. The table of characters is table 3-7 of the [Unicode
standard](https://www.unicode.org/versions/Unicode16.0.0/core-spec/chapter-3/#G27506).

Testing 16 bytes for being in a set with two shuffles is a well known technique without a single source.

## Forms elsewhere in Rattle

The [README](README.md) names other work. Nothing here comes from it, except for what is listed above.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
