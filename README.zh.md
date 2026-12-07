# 最终身份计划 v1：Shell 转纸生成器

官网：[finalidentityplan.org](https://finalidentityplan.org)

仓库：https://github.com/finalidentityplan/v1-shell-paper-generator

本仓库包含把 shell 数据渲染到纸张上的程序。它消费：

- 由 https://github.com/finalidentityplan/v1-shell-cert-spec 定义的证书编码；
- 由 https://github.com/finalidentityplan/v1-shell-icons-spec 定义的 H 图标映射。

本仓库不定义证书格式、分片格式、Base32、Data Matrix 或 H 字节映射；
这些由两个 shell 规范仓库定义。

## 实现

语言：Rust。

CLI：

```bash
v1-shell-paper-generator --lang <mixed|en|zh> <certificate> <output.png>
```

固定输出：A4 纵向，300 DPI，2480 × 3508 PNG。

字体：正文使用 Noto Sans CJK SC Regular/Bold，SIL OFL 1.1；Base32 使用
DejaVu Sans Mono，Bitstream Vera 许可证。所有字体原样打包，并附许可证和声明。

## 构建与运行

```bash
cargo test
cargo build --release
./target/release/v1-shell-paper-generator --lang mixed cert.bin letter.png
```

`--lang` 只接受 `mixed`、`en`、`zh`，没有其他选项。

嵌入字体为 Noto Sans CJK SC Regular，SIL OFL 1.1。见
[`fonts/FONT-NOTICE.md`](fonts/FONT-NOTICE.md) 和
[`fonts/OFL.txt`](fonts/OFL.txt)。

## 范围

程序只负责呈现：

- 页面尺寸与方向；
- Data Matrix 摆放；
- Base32 摆放与分组；
- 字体；
- H 图标阵列摆放；
- 打印输出。

## 许可证

Copyright 2026 Final Identity Plan contributors。

程序采用 Apache License 2.0。见 [LICENSE](LICENSE) 和 [NOTICE](NOTICE)。

嵌入的 Noto Sans CJK SC 字体仍为 SIL OFL 1.1；DejaVu Sans Mono 仍为
Bitstream Vera 许可证；H 图标资产仍为 CC0 1.0。
