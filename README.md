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

## Build and run

```bash
cargo test
cargo build --release
./target/release/v1-shell-paper-generator --lang mixed cert.bin letter.png
```

`--lang` accepts `mixed`, `en`, or `zh`. There are no other options.

The embedded font is Noto Sans CJK SC Regular, SIL OFL 1.1. See
[`fonts/FONT-NOTICE.md`](fonts/FONT-NOTICE.md) and
[`fonts/OFL.txt`](fonts/OFL.txt).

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
