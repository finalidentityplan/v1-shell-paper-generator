# Final Identity Plan v1 - Shell Paper Generator

Website: [finalidentityplan.org](https://finalidentityplan.org)

Repository: https://github.com/finalidentityplan/v1-shell-paper-generator

This repository contains the program that renders shell data onto paper. It
consumes:

- the certificate encoding defined by
  https://github.com/finalidentityplan/v1-shell-cert-spec
- the H icon mapping defined by
  https://github.com/finalidentityplan/v1-shell-icons-spec

It does not define certificate formats, fragment formats, Base32, Data Matrix,
or H byte mapping. Those are defined by the two shell specification
repositories.

## Implementation

Language: Rust.

CLI:

```bash
v1-shell-paper-generator --lang <mixed|en|zh> <certificate> <output.png>
```

Fixed output: A4 portrait, 300 DPI, 2480 × 3508 PNG.

Fonts: Noto Sans CJK SC Regular/Bold for text, SIL OFL 1.1; DejaVu Sans
Mono for Base32, Bitstream Vera license. All fonts are bundled unmodified
with their license texts and notices.

## Cross-repository references

The H icon assets are **not copied** into this repository. They are consumed
directly from `v1-shell-icons-spec`, pinned as a git submodule:

```text
spec/icons-spec  ->  https://github.com/finalidentityplan/v1-shell-icons-spec
```

The recorded submodule commit selects the exact icon set the build uses, so
the assets cannot drift from the specification.

## Build and run

```bash
git clone --recursive https://github.com/finalidentityplan/v1-shell-paper-generator
# existing clone:
git submodule update --init

cargo test
cargo build --release
./target/release/v1-shell-paper-generator --lang mixed cert.bin letter.png
```

`--lang` accepts `mixed`, `en`, or `zh`. There are no other options.

The embedded font is Noto Sans CJK SC Regular, SIL OFL 1.1. See
[`fonts/FONT-NOTICE.md`](fonts/FONT-NOTICE.md) and
[`fonts/OFL.txt`](fonts/OFL.txt).

### WebAssembly

The same code compiles for `wasm32-unknown-unknown`, with no wasm-bindgen:

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --lib
```

The module exports a small C ABI ([`src/wasm.rs`](src/wasm.rs)):

| export | signature |
|---|---|
| `fip1_paper_alloc` | `(len: usize) -> *mut u8` |
| `fip1_paper_render` | `(cert: *const u8, len: usize, lang: u32, out_len: *mut usize) -> *mut u8` |
| `fip1_paper_free` | `(ptr: *mut u8, len: usize)` |

`lang` is `0` = mixed, `1` = en, `2` = zh. `fip1_paper_render` returns a PNG
buffer and writes its length to `out_len`, or returns null on error. Every
buffer is released with `fip1_paper_free`.

The wasm module embeds the same fonts and is therefore large (~34 MB);
subsetting the fonts is required before shipping it to a browser.

## Scope

The program is responsible for presentation only:

- page size and orientation;
- Data Matrix placement;
- Base32 placement and grouping;
- typography;
- H icon grid placement;
- print output.

## Examples

- [Mixed](examples/certificate-mixed.png)
- [English](examples/certificate-en.png)
- [Chinese](examples/certificate-zh.png)

## License

Copyright 2026 Final Identity Plan contributors.

The program is licensed under the Apache License, Version 2.0. See
[LICENSE](LICENSE) and [NOTICE](NOTICE).

The embedded Noto Sans CJK SC fonts remain under SIL OFL 1.1; the DejaVu
Sans Mono font remains under the Bitstream Vera license; the H icon assets
remain under CC0 1.0.
