# Changelog

Release versions identify the collector. The Blueprint schema version and the
compression sample encoding are separate compatibility contracts; see
[FORMAT.md](FORMAT.md) and [compression measurement](docs/COMPRESSION_MEASUREMENT.md).

## 1.6.1

### Capture and operator fixes

- Deck generation checks that the PowerPoint path differs from the input or output Blueprint path before writing either file.
- MySQL and SQL Server fallback captures emit `len_avg = 0` for unmeasured lengths. Declared column widths no longer appear as observed averages.
- PostgreSQL grant scripts exit with an error if the collector password is empty or still set to the placeholder.
- PostgreSQL removal defaults to the same schema scope as provisioning. For a selected scope, copy each tier’s comma-separated schema list into the revoke script. Additional privileges such as UPDATE block removal and roll back the transaction.
- Builds from unpacked source archives report the origin revision and an unknown working-tree state.
- The audit records the supplied compiler version or `rustc-unspecified` when the build supplied none.

### Building from source

- Build release binaries with Rust 1.99.1 and record the exact compiler in
  release provenance. Ordinary source builds accept an installed compiler at
  or above the `Cargo.toml` minimum, without downloading the release compiler.

### PostgreSQL type evidence

- Correct the portable `type` for PostgreSQL `timestamp(n) with time zone`
  columns from `timestamp` to `timestamptz`, matching the existing mapping
  for plain `timestamptz` declarations. Comparisons with 1.6.0 Blueprints
  will show this type change.
- Keep site-defined PostgreSQL type names private even when a type was created
  in `pg_catalog`; native declarations require evidence of built-in origin.
- Preserve sanitizer-safe PostgreSQL catalogue declarations for built-in base,
  range and multirange types, and for approved `citext`, `vector`, `halfvec`,
  `sparsevec`, `hstore`, `geometry` and `geography` extension types. Schema
  prefixes are removed
  before the declaration is written. Canonical declarations containing quoted
  identifiers, including PostgreSQL's built-in `"char"`, remain omitted.
- Keep site-defined domains, enums, composites, other extensions and other
  user-defined type names out of the Blueprint. If the optional type-origin
  query cannot complete, the affected new declarations are omitted without
  withdrawing the table or column inventory. One unreadable optional row omits
  only that row's fact and leaves other readable facts available. The mandatory
  column catalogue still supplies built-in time and timestamp declarations.
- Add PostgreSQL time and timestamp declarations, preserving declared
  precision and time-zone identity without retaining source identifiers.
- Record PostgreSQL structural column facts: `type_kind` for array, domain,
  composite, range and enum columns, the exact enum `member_count`, and
  `domain_has_check`, which includes CHECK constraints inherited from base
  domains. Type names and enum labels are never written. If this optional
  query cannot complete, only these facts are omitted.

### SQL Server source environment

- Request the optional SQL Server operating-system capacity evidence for every
  artifact-detail mode other than `none`: `summary`, `graph`, and `analyzed`.
  With `--artifact-detail none`, capacity remains not requested. An unavailable
  DMV still degrades only the source-environment refinement.

### Operator and deck wording

- Use stable, identifier-free reason tokens for Oracle preview failures instead
  of implementation-specific diagnostic names. Simplify Oracle warnings, CLI
  help, deck metadata and the trust slide so they describe operator-visible
  behaviour rather than internal implementation types or methods.
- Keep a completed Blueprint when its optional PowerPoint deck cannot be
  written. The command reports `DBP1506W` and exits successfully.
- Warn with `DBP1431W` when required catalogue data omits one or more selected
  Oracle owners while retaining every readable owner.

### Security and dependencies

- Refresh the Arrow, Parquet, TLS, asynchronous runtime and compression
  dependency stacks to current compatible releases, with matching
  third-party notices and licence files. Remove the unmaintained
  `rustls-pemfile` dependency by using the maintained PEM support in
  `rustls-pki-types`; advisory checks retain only documented exceptions for
  dependencies that have no patched release.
- Make MySQL `verify-ca` classify rustls certificate-name failures by their
  typed error. It verifies the supplied CA chain without requiring a matching
  hostname, while every other certificate failure remains fatal.
- Accept SQL Server CA files containing a PEM certificate bundle or one DER
  certificate. A leading UTF-8 byte-order mark is ignored for files written by
  older Windows PowerShell versions.
- Accept PostgreSQL and MySQL CA files that start with a UTF-8 byte-order
  mark, as SQL Server already did.

### Shared Blueprint core

- The shared Blueprint core library, which reads and validates Blueprint
  files, received internal corrections. Blueprint output from the CLI is
  unchanged by them.

### Oracle preview capture pack

- The Oracle Basic DBA capture scripts changed in this release, so their
  recorded script digest changed. Use the capture pack shipped with 1.6.1. A
  spool captured with an earlier pack is refused with `DBP1505E` and must be
  captured again.

### Deck

- Refresh the title slide with the DBWarp Blueprint lockup, the Blueprint Sky
  accent and the DBWarp logo at the lower right. Other slides retain the
  existing company palette.
- Carry the DBWarp Blueprint footer lockup in every content-slide footer, at
  the size of the previous wordmark.

### Terminal

- The terminal logo is now the DBWarp Blueprint lockup, chosen by width: one
  line from 90 columns, DBWarp over Blueprint from 48 columns, and the name as
  plain text in narrower terminals. The width is read from the console on
  Windows as well as on Linux and macOS.
- `--help` and `--version` print the logo only when their output goes to a
  terminal, so piped or captured output is text only. `--banner` always draws
  it.
- The sampled `half`, `blocks` and `braille` renderings of the DBWarp logo are
  retired. `--banner-mode` still accepts those values, and every value draws
  the DBWarp Blueprint lockup.

## 1.6.0

### Blueprint schema v7

- Emit schema v7 with explicit table classification, storage organization,
  partitioning, segment state, column ordinals and richer type, nullability,
  generated-value and identity semantics.
- Add per-table and capture-wide evidence for structure, row counts, allocated
  bytes, statistics and source-environment observations. Missing, denied,
  malformed and selection-limited evidence remains explicit instead of being
  represented as a measured zero or a complete inventory.
- Add catalog-backed per-object requirement status and bounded complexity
  evidence to the artifact inventory. Aggregate completeness remains false
  when a required catalog or the selected assessment population cannot be
  proved complete.
- Preserve schema-v1 through schema-v6 input compatibility. Earlier releases
  may not read schema-v7 files.

### Capture fidelity and safety

- Keep complete bounded reads, partial samples and catalog estimates distinct
  across PostgreSQL, MySQL and SQL Server, including row-security and
  inheritance boundaries, adaptive MySQL range windows and SQL Server
  memory-optimized tables.
- Tighten cardinality, null-count, partition, relationship and aggregate
  consistency so rounded or incomplete evidence cannot become an exact claim.
- Report SQL Server external-table coverage as an explicit limitation when
  PolyBase is not installed.
- Keep collection bounded by row, byte, value and deadline limits. Non-fatal
  degradation remains visible in the Blueprint and audit with stable message
  codes.

### Oracle scope boundary

- Add Oracle Basic catalogue capture for Oracle 12c, 19c, 21c and 23ai/26ai as
  a preview: acknowledgement-gated, catalogue only, and it reads no table rows.
  See `sql/grants/ORACLE_PREVIEW.md` for limitations.

### Release artifacts and authentication

- Linux release archives include SQL Server Kerberos/GSSAPI authentication.
  They load the platform Kerberos runtime only when integrated authentication
  is selected, so the collector starts without Kerberos libraries; a missing
  runtime is reported with `DBP1604E` only for integrated authentication.
  Windows release binaries continue to include SQL Server SSPI authentication.
- Both integrated modes use the operating-system credential and fail closed
  when the server principal does not match the expected one.

### Operation and compatibility

- The SQL Server enhanced grant scripts add one server-level permission in a
  separate batch: `VIEW SERVER STATE` on SQL Server 2019, `VIEW SERVER
  PERFORMANCE STATE` on 2022 and 2025. It lets an enhanced capture with
  `--artifact-detail graph` or `analyzed` report coarse CPU and memory bands for
  a self-managed server. Basic and standard do not grant it and report those
  bands as unknown; a DBA can remove the batch to keep enhanced without it.
- Update the SQL Server, PostgreSQL, Parquet and Windows authentication
  dependency stack to releases that fix published security advisories. The SQL
  Server driver moves to 0.13; `--tls-ca` keeps its restrictive meaning and
  trusts only the supplied CA. `--max-wall-secs` remains the single deadline
  for the whole capture.
- SQL Server reads operating-system capacity only when non-table object
  analysis is requested (`--artifact-detail graph` or `analyzed`). Other
  captures record the capacity bands as not requested instead of a failed
  read.
- English documentation remains authoritative. Translated Markdown is
  supplemental and carries its own translation notice.

### Deck

- Add a non-table objects slide and a separate artifact complexity slide to
  the deck. The complexity slide appears only when complexity was captured and
  shows coverage beside every band, so incomplete evidence is never shown as
  low complexity.

## 1.5.1

### Capture and fidelity

- Preserve Blueprint schema v6 and distinguish catalog estimates, sampled
  observations and unavailable statistics-freshness evidence.
- Improve binary payload measurement, precompressed-payload profiling and
  bounded compression probes. Ratios from different `sample_encoding` values
  are not interchangeable; check the encoding before comparing ratios.
- Bound adaptive MySQL and SQL Server sampling retries, including oversized
  values and character-set expansion. Record remaining prefix bias while
  retaining original sampled-value length metadata.
- Correct MySQL truncation detection when the connection character set changes
  the returned byte length.

### Operation and review

- Clarify dedicated least-privilege account setup, source-build instructions,
  comparison-build verification and the supported database versions.
- Refresh machine-translated documentation and runtime wording, retaining
  English as authoritative and translations as supplemental.
- Add release history, support and contribution guidance to source and binary
  distributions.

### Compatibility

Existing Blueprints remain readable by the new collector. The reverse is not
guaranteed: the 1.5.0 reader rejects the new optional `sample_layout` field,
and older releases may reject the new compression sample encodings. Use the
same release to produce a file and to build a deck from it.

Pin the exact release artifact and checksum. Results from one release are not
guaranteed to match another.

## 1.5.0

The preceding release provides schema-v6 capture for PostgreSQL, MySQL and SQL
Server, structured-file inspection, local Blueprint and deck output, and
version-aware grant scripts. See the
[release tag](https://github.com/DBWarp/dbwarp-blueprint/releases/tag/v1.5.0)
for its exact source and artifacts.

For problem reports, see [SUPPORT.md](SUPPORT.md). For contribution guidance,
see [CONTRIBUTING.md](CONTRIBUTING.md).
