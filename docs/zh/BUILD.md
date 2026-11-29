# 从源代码构建 dbwarp-blueprint

> 本文档由机器辅助翻译，尚待中文技术专家审校。请参阅[规范英文原文](../../BUILD.md)。本译文不应被视为合同级文本。

**语言：** [English](../../BUILD.md) | [Deutsch](../de/BUILD.md) | [Français](../fr/BUILD.md) | [Español](../es/BUILD.md) | [Polski](../pl/BUILD.md) | [日本語](../ja/BUILD.md) | **简体中文**

如果您希望在工具连接数据库之前自行构建该工具，请使用本指南。

## 快速构建

```bash
git clone https://github.com/DBWarp/dbwarp-blueprint
cd dbwarp-blueprint
./build.sh
```

二进制文件将写入：

```text
target/release/dbwarp-blueprint
```

其他示例均使用 `./dbwarp-blueprint`。从源代码构建后，请直接运行
`target/release/dbwarp-blueprint`，或先将该文件复制为 `./dbwarp-blueprint`。

使用已安装的 Rust 编译器，版本须等于或高于 `Cargo.toml` 中 `rust-version` 指定的最低版本（当前为 1.94.0）。使用较新的编译器无需下载发布构建所用的编译器。如果没有安装合适的编译器且允许网络访问，请明确授权安装发布构建所用的编译器：

```bash
ALLOW_NETWORK=1 ./build.sh
```

## 构建脚本的作用

`build.sh` 被刻意设计得较为保守：

- 读取 `Cargo.toml` 中支持的最低 Rust 版本。
- 使用您已安装的 `rustc` 软件，版本为该版本或更高版本，以及其现有的 Cargo 缓存。
- 除非设置 `ALLOW_NETWORK=1`，否则拒绝下载 Rust
- 固定 rustup 引导程序版本，并在使用前验证其官方 SHA-256
- 保留所有已下载的工具链状态，存储在 `./build/` 目录下。
- 使用 Cargo.lock 实现可重现的依赖版本
- 默认使用 `cargo build --release --locked` 构建
- 从带依赖源代码的源代码包运行时，自动切换到 `--frozen --offline --locked`
- 如果不存在 `vendor-crates/`，则拒绝 `DBWARP_BLUEPRINT_OFFLINE=1`
- 打印生成的二进制文件的 SHA256
- 记录了源版本的修订信息以及 Git 工作区的脏状态到审计日志中。一个解压的归档文件携带其原始版本信息，并报告其脏状态为 `unknown`。

它不使用 `sudo`，也不会修改系统的 Rust 安装。

## 可下载的二进制文件

为确保运行可重现，请固定确切的发布标签并验证其 SHA-256；不要使用可变的下载 URL。

Releases 页面提供预构建二进制文件：

<https://github.com/DBWarp/dbwarp-blueprint/releases>

提供这些文件是为了方便。如果您的策略要求审查源代码，请在本地从同一标签构建。

平台二进制归档是供操作人员使用的包，而不是源代码树，无法在其中直接重新构建。
归档中附带的本指南和 `verify.sh` 描述了使用匹配源代码进行验证的路径。如果需要
`build.sh`、Cargo 源代码或本地对比构建，请使用确切发布标签的检出，或该发布版本的
带依赖源代码归档。

发布文件：

| 平台 | 文件 |
|---|---|
| Linux x86_64 | `dbwarp-blueprint-linux-x86_64.tar.gz` |
| Linux ARM64 | `dbwarp-blueprint-linux-arm64.tar.gz` |
| macOS Apple Silicon | `dbwarp-blueprint-macos-arm64.tar.gz` |
| Windows x86_64 | `dbwarp-blueprint-windows-x86_64.zip` |

## 验证下载的归档文件

Linux：

```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```

macOS：

```bash
shasum -a 256 dbwarp-blueprint-macos-arm64.tar.gz
```

将输出值与 `SHA256SUMS.txt` 中对应的行比较。

Windows PowerShell：

```powershell
Get-FileHash .\dbwarp-blueprint-windows-x86_64.zip -Algorithm SHA256
```

每个版本还会为已解压的可执行文件发布
`dbwarp-blueprint-<platform>.binary.sha256` 文件。验证命令请参见
[下载二进制文件](BINARIES.md)。

## 身份验证专用构建

默认构建支持密码、令牌文件、令牌环境变量和 TLS 流程；PostgreSQL 和 MySQL 可使用客户端证书 mTLS。

SQL Server 集成身份验证具有特定于平台的支持：

| 平台 | 构建命令 | 用途 |
|---|---|---|
| Linux | GitHub 发布的 Linux 二进制文件，或 `DBWARP_BLUEPRINT_FEATURES=integrated-auth-gssapi ./build.sh` | 密码、令牌和 TLS 身份验证，以及选择时使用的 Kerberos / GSSAPI |
| Windows | GitHub 发布的 Windows 二进制文件，或 `cargo build --release --locked --features winauth` | Windows Integrated Auth / SSPI |

Linux 发布版二进制文件启动时不需要 Kerberos 库。它们只在选择
`--auth-mode integrated` 时才加载平台 GSSAPI 运行时。如果 `kinit` 正常工作，
则通常已经存在所需的运行时组件。源代码构建通过上面所示的
`integrated-auth-gssapi` 启用 Kerberos/GSSAPI。

## 不使用脚本构建

如果您的策略倾向于直接使用 Cargo 命令：

```bash
cargo build --release --locked
```

Windows SSPI 构建：

```powershell
cargo build --release --locked --features winauth
```

Linux Kerberos 构建：

```bash
cargo build --release --locked --features integrated-auth-gssapi
```

## 复现发布二进制文件

`./build.sh` 证明了经过审查的源文件可以成功构建；字节身份验证还需要完整的原生构建输入。请查看 `PROVENANCE.json` 中记录的精确源文件版本，该版本随每个版本发布。使用其目标和功能列表、固定的 Rust 工具链、记录的原生 compiler/linker、提交时间戳 `SOURCE_DATE_EPOCH`，以及发布工作流程的路径重映射和链接器标志。Windows 版本还使用 `clang-cl` 和 `/Brepro`。

`release-toolchain.toml` 用于锁定发布版本的编译器；它不用于选择普通源代码构建的编译器。 要使用 `rustup` 显式选择记录的编译器，请使用 `RUSTUP_TOOLCHAIN=<recorded version> ./build.sh` 或 `cargo +<recorded version> build --release --locked`，并结合其他记录的构建输入。

复现这些输入后，将解压的发布二进制文件与本地结果比较：

```bash
SOURCE_BIN=target/release/dbwarp-blueprint \
  ./verify.sh /path/to/extracted/dbwarp-blueprint
```

如果哈希值不同，则不要将二进制文件视为等效的。 每个版本都会构建两次，并且一个字节的差异会导致版本失败。`PROVENANCE.json` 记录了源版本、目标、功能、工具链、源日期时间戳、本机编译器、二进制文件大小以及用于评估本地重现所需的哈希值。

## 带依赖源代码的依赖项

仓库在 `vendor/` 下包含已打补丁的依赖项。它们为 MySQL 和 SQL Server 保留 `--tls-ca` 的严格信任规则。Linux 集成身份验证仅在请求时加载 GSSAPI。Windows 集成身份验证使用持续维护的随机数生成依赖项。所有其他依赖项版本均由 `Cargo.lock` 固定。

每个 GitHub Release 都会单独发布 `dbwarp-blueprint-source-vendored.tar.gz` 包，供希望离线检查每个依赖项源文件并进行构建的安全团队使用。

```bash
tar -xzf dbwarp-blueprint-source-vendored.tar.gz
cd dbwarp-blueprint-source-vendored
DBWARP_BLUEPRINT_OFFLINE=1 ./build.sh
```

该包包含 `vendor/` 下已打补丁的依赖项、包含所有其他依赖项的已生成 `vendor-crates/` 树，以及将 crates.io 重定向到本地依赖树的已生成 `.cargo/config.toml`。在该模式下，`build.sh` 使用 `cargo build --release --frozen --offline --locked`。
