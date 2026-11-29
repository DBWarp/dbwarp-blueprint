# 更新日志

> 本文档由机器辅助翻译，尚待中文技术专家审校。请参阅[规范英文原文](../../CHANGELOG.md)。本译文不应被视为合同级文本。

**语言：** [English](../../CHANGELOG.md) | [Deutsch](../de/CHANGELOG.md) | [Français](../fr/CHANGELOG.md) | [Español](../es/CHANGELOG.md) | [Polski](../pl/CHANGELOG.md) | [日本語](../ja/CHANGELOG.md) | **简体中文**

发布版本标识采集器。Blueprint 模式版本和压缩样本编码是各自独立的兼容性契约；
请参阅 [FORMAT.md](FORMAT.md) 和[压缩测量](COMPRESSION_MEASUREMENT.md)。

## 1.6.1

### 捕获和操作人员修复

- 演示文稿生成过程会检查 PowerPoint 路径是否与输入或输出 Blueprint 路径不同，然后再写入任何一个文件。
- MySQL 和 SQL Server 的备用捕获会针对未测量的长度输出 `len_avg = 0`。 声明的列宽度不再显示为观察到的平均值。
- PostgreSQL 授予权限的脚本如果收集器密码为空或仍为占位符，就会以错误状态退出。
- PostgreSQL 移除操作默认使用与配置相同的 schema 范围。对于选定的范围，将每个层级的逗号分隔的 schema 列表复制到撤销脚本中。额外的权限，例如 UPDATE，会阻止移除并导致事务回滚。
- 从解压后的源代码包构建的版本会报告原始版本信息，以及一个未知的 working-tree 状态。
- 审计记录会记录提供的编译器版本，或者当构建过程中未提供任何编译器版本时，会记录 `rustc-unspecified`。

### 从源代码构建

- 使用 Rust 1.99.1 构建发布版二进制文件，并在发布来源记录中注明确切的编译器。普通源代码构建可使用已安装的、版本等于或高于 `Cargo.toml` 所规定最低版本的编译器，无需下载发布构建所用的编译器。

### PostgreSQL 类型证据

- 将 PostgreSQL `timestamp(n) with time zone` 列的可移植 `type` 从 `timestamp` 更正为 `timestamptz`，与普通 `timestamptz` 声明的现有映射保持一致。与 1.6.0 Blueprint 比较时会显示此类型变化。
- 请保留站点自定义的 PostgreSQL 类型名称的私有性，即使该类型是在 `pg_catalog` 中创建的；原生声明需要提供其内置来源的证据。
- 保留适用于安全清理功能的 PostgreSQL 目录声明，包括内置的基础类型、范围类型和多范围类型，以及经过批准的 `citext`、`vector`、`halfvec`、`sparsevec`、`hstore`、`geometry` 和 `geography` 扩展类型。在声明被写入之前，会移除模式前缀。包含引号标识符的规范声明，包括 PostgreSQL 的内置 `"char"`，仍然会被省略。
- 请将站点自定义的域类型、枚举类型、组合类型、其他扩展以及其他用户自定义的类型名称，排除在 Blueprint 之外。如果可选的类型来源查询无法完成，受影响的新声明将被省略，但不会撤回表的或列的清单。如果某行可选数据无法读取，则仅省略该行的具体信息，而其他可读的信息仍然可用。强制性的列目录仍然提供内置的时间和时间戳声明。
- 添加 PostgreSQL 时间和时间戳声明，保留声明的精度和时区信息，但不保留源标识符。
- 记录 PostgreSQL 列的结构信息：`type_kind` 用于数组、域、复合、范围和枚举类型的列，
  `member_count` 用于精确的枚举成员数，`domain_has_check` 包括从基础域继承的 CHECK
  约束。绝不写入类型名称或枚举标签。如果该可选查询无法完成，则仅省略这些信息。

### 安全性和依赖关系

- 更新 Arrow、Parquet、TLS、异步运行时和压缩依赖项栈，升级到当前兼容的版本，并包含相应的第三方声明和许可文件。移除未维护的
  `rustls-pemfile` 依赖项，使用 `rustls-pki-types` 中维护的 PEM
  支持；安全检查仅保留已记录的例外情况，对于没有补丁版本的依赖项。
- MySQL `verify-ca` 根据类型化错误对 rustls 的证书名称失败进行分类。该模式无需匹配主机名即可验证提供的 CA
  链，而其他所有证书失败仍是致命错误。

- 接受包含 PEM 证书捆绑包或单个 DER 证书的 SQL Server CA 文件。对于由较旧的 Windows PowerShell 版本写入的文件，会忽略开头的 UTF-8 字节顺序标记。
- 接受以 UTF-8 字节序标记开头的 PostgreSQL 和 MySQL CA 文件，就像 SQL Server 已经做的那样。

### 共享 Blueprint 核心

- 共享的 Blueprint 核心库，该库用于读取和验证 Blueprint 文件，已进行内部修正。Blueprint 输出结果，来自 CLI，未受到这些修正的影响。

### Oracle 预览数据采集包

- 本版本中，Oracle Basic DBA 的采集脚本发生了变化，因此其记录的脚本摘要也发生了变化。请使用随 1.6.1 提供的采集包。使用早期版本采集包生成的假脱机文件 将被 `DBP1505E` 拒绝，必须重新采集。

### 演示文稿

- 更新标题页，使用DBWarp Blueprint的标识、Blueprint Sky的配色方案，并在右下角放置DBWarp的标志。其他页面的配色方案保持不变。
- 在每个内容幻灯片的页脚中显示 DBWarp Blueprint 标识，大小与之前的文字标识相同。

### 终端

- 终端标识现在是根据宽度选择的 DBWarp Blueprint 组合标识：从 90 列起显示为一行，从 48 列起将 DBWarp 置于 Blueprint 上方，在更窄的终端中则显示纯文本名称。宽度从 Windows、Linux 和 macOS 的控制台读取。
- `--help` 和 `--version` 仅在输出到终端时显示标识，因此通过管道传输或捕获的输出仅包含文本。`--banner` 始终显示该标识。
- DBWarp 标志的 `half`、`blocks` 和 `braille` 采样渲染已停用。`--banner-mode` 仍接受这些值，并且每个值都会显示 DBWarp Blueprint 组合标识。

### SQL Server 源环境

- 针对除 `none` 之外的每种对象详情模式（`summary`、`graph` 和
  `analyzed`），请求可选的 SQL Server 操作系统容量信息。使用 `--artifact-detail none` 时不会请求容量。DMV
  不可用时，只会降低源环境补充信息的完整性。

### 操作员和演示文稿的措辞

- Oracle 预览失败时，使用稳定且不含标识符的原因标记，而不是特定于实现的诊断名称。简化 Oracle 警告、CLI
  帮助、演示文稿元数据和信任幻灯片，使其描述操作员可见的行为，而不是内部实现类型或方法。


- 无法写入可选的 PowerPoint 演示文稿时，保留已完成的 Blueprint。该命令会报告
  `DBP1506W` 并成功退出。
- 所需目录数据导致一个或多个选定的 Oracle 所有者被省略时，保留所有可读取的
  所有者并报告 `DBP1431W`。

## 1.6.0

### Blueprint schema v7

- 输出 schema v7，其中包含明确的表分类、存储组织、分区、段状态、列序号，
  以及更丰富的类型、可空性、生成值和标识语义。
- 为每个表和整个采集添加有关结构、行数、已分配字节、统计信息和源环境观测的
  证据。缺失、被拒绝、格式错误或受选择范围限制的证据会明确保留，而不会表示成
  已测量的零或完整清单。
- 在对象清单中添加基于目录的逐对象要求状态和有界复杂性证据。当无法证明所需
  目录或所选评估对象完整时，汇总完整性仍为 false。
- 保留对 schema-v1 到 schema-v6 格式的输入兼容性。较早的版本可能无法读取 schema-v7 格式的文件。
### 采集保真度与安全性

- 在 PostgreSQL、MySQL 和 SQL Server 中区分完整的有界读取、部分样本和目录
  估算，包括行级安全和继承边界、自适应 MySQL 范围窗口以及 SQL Server
  内存优化表。
- 加强基数、NULL 计数、分区、关系和汇总的一致性，防止舍入或不完整的证据变成
  精确断言。
- 未安装 PolyBase 时，将 SQL Server 外部表的覆盖范围明确报告为一项限制。
- 采集受行数、字节数、值和截止时间限制。非致命降级仍会通过稳定消息代码显示在
  Blueprint 和审计记录中。

### Oracle 范围边界

- 添加 Oracle Basic 目录采集功能，用于 Oracle 12c、19c、21c 和
  23ai/26ai，作为预览版本：该功能仅采集目录信息，不读取任何表数据，且需要确认后
  才能启用。详情请参见 `sql/grants/ORACLE_PREVIEW.md`，了解其限制。

### 发布产物与身份验证

- Linux 发布归档包含 SQL Server Kerberos/GSSAPI 身份验证。只有在选择集成身份验证时，
  才会加载平台 Kerberos 运行时，因此采集器无需 Kerberos 库即可启动；只有在使用
  集成身份验证时，缺少运行时才会报告 `DBP1604E`。Windows 发布二进制文件继续包含
  SQL Server SSPI 身份验证。
- 两种集成模式都使用操作系统凭据，并且在服务器主体与预期主体不匹配时拒绝连接。

### 运维与兼容性

- SQL Server 的 Enhanced 授权脚本会在单独的批次中添加一个服务器级权限：SQL Server
  2019 使用 `VIEW SERVER STATE`，2022 和 2025 使用
  `VIEW SERVER PERFORMANCE STATE`。这样，使用 `--artifact-detail graph` 或
  `analyzed` 的 Enhanced 采集便可报告自管理服务器的大致 CPU 和内存区间。Basic 和
  Standard 不授予此权限，并将这些区间报告为未知；DBA 可以移除该批次，以便在没有
  此权限的情况下保留 Enhanced。
- 将 SQL Server、PostgreSQL、Parquet 和 Windows 身份验证依赖项更新到修复已发布
  安全公告的版本。SQL Server 驱动程序升级到 0.13；`--tls-ca` 保持其限制性含义，
  仅信任提供的 CA。`--max-wall-secs` 仍是整个采集的唯一截止时间。
- SQL Server 仅在请求分析非表对象时读取操作系统容量（`--artifact-detail graph` 或
  `analyzed`）。其他采集将容量区间记录为未请求，而不是读取失败。
- 英文文档仍为权威版本。翻译后的 Markdown 仅作补充，并在英文措辞和运行时消息
补充信息，并附有自己的翻译声明。

### 演示文稿

- 在演示文稿中添加非表对象幻灯片和单独的构件复杂度幻灯片。复杂度幻灯片仅在已采集
  复杂度时显示，并在每个等级旁显示覆盖率，因此不完整的证据绝不会显示为低复杂度。

## 1.5.1

### 采集与保真度

- 保持 Blueprint 模式 v6，区分目录估算、采样观测以及无法获取的统计信息新鲜度证据。
- 改进二进制负载测量、已压缩负载的特征分析和有界压缩探针。
有限制的压缩探测。来自不同 `sample_encoding` 值的比例不可互换；在比较比例之前，请检查编码。
- 限制 MySQL 和 SQL Server 自适应采样重试的规模，包括过大值及字符集转换引起的扩张。
  记录仍然存在的前缀偏差，同时保留原始采样值的长度元数据。
- 修正连接字符集改变返回字节长度时的 MySQL 截断检测。

### 运维与审查

比较构建验证以及支持的数据库版本。
- 更新机器翻译文档和运行时措辞，继续以英文为准，译文作为补充材料。
- 在源码和二进制分发包中加入发布历史、支持和贡献指南。
### 兼容性。

现有的蓝图仍然可以被新的采集器读取。反之则不保证：1.5.0版本读取器会拒绝新的可选`sample_layout`字段，而旧版本可能无法识别新的压缩样本编码。使用相同的版本来生成文件，并从中构建演示文稿。

固定确切的发布版本和校验和。来自不同版本的成果不保证一致。

## 1.5.0

上一版本提供 PostgreSQL、MySQL 和 SQL Server 的模式 v6 采集、结构化文件检查、
本地 Blueprint 和演示文稿输出，以及针对不同版本的权限授予脚本。
其确切源码和成果物请参阅
[发布标签](https://github.com/DBWarp/dbwarp-blueprint/releases/tag/v1.5.0)。

问题报告请参阅 [SUPPORT.md](SUPPORT.md)。贡献指南请参阅 [CONTRIBUTING.md](CONTRIBUTING.md)。
