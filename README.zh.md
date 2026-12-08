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

## 跨仓库引用

H 图标资产**不在本仓库复制**，而是直接引用 `v1-shell-icons-spec`，
以 git submodule 固定版本：

```text
spec/icons-spec  ->  https://github.com/finalidentityplan/v1-shell-icons-spec
```

记录在本仓库的 submodule 提交决定构建使用哪一套图标，因此资产不会与规范
产生偏移。

## 构建与运行

```bash
git clone --recursive https://github.com/finalidentityplan/v1-shell-paper-generator
# 已有克隆：
git submodule update --init

cargo test
cargo build --release
./target/release/v1-shell-paper-generator --lang mixed cert.bin letter.png
```

`--lang` 只接受 `mixed`、`en`、`zh`，没有其他选项。

嵌入字体为 Noto Sans CJK SC Regular，SIL OFL 1.1。见
[`fonts/FONT-NOTICE.md`](fonts/FONT-NOTICE.md) 和
[`fonts/OFL.txt`](fonts/OFL.txt)。

### WebAssembly

同一份代码可以编译到 `wasm32-unknown-unknown`，不使用 wasm-bindgen：

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --lib
```

模块导出一个小型 C ABI（[`src/wasm.rs`](src/wasm.rs)）：

| 导出 | 签名 |
|---|---|
| `fip1_paper_alloc` | `(len: usize) -> *mut u8` |
| `fip1_paper_render` | `(cert: *const u8, len: usize, lang: u32, out_len: *mut usize) -> *mut u8` |
| `fip1_paper_free` | `(ptr: *mut u8, len: usize)` |

`lang` 取 `0` = mixed、`1` = en、`2` = zh。`fip1_paper_render` 成功时返回
PNG 缓冲区并把长度写入 `out_len`，失败返回 null。所有缓冲区用
`fip1_paper_free` 释放。

wasm 模块内嵌同样的字体，体积较大（约 34 MB）；投入浏览器前需要做字体子集化。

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
