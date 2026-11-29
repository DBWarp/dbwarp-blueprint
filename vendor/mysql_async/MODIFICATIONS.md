# Modifications to mysql_async 0.34.2

This directory is based on the `mysql_async` 0.34.2 crate published by the
upstream project. DBWarp Blueprint modifies the following files:

- `src/io/tls/rustls_io.rs`: when callers supply explicit root certificates,
  the TLS root store contains only those certificates instead of appending the
  public WebPKI root set. This implements the restrictive `--tls-ca` contract.
  PEM certificates are decoded through `rustls-pki-types` instead of the
  unmaintained `rustls-pemfile` crate. `verify-ca` recognizes rustls's typed
  certificate-name errors instead of depending on their rendered text. One
  leading UTF-8 byte-order mark is stripped from each root certificate source
  before PEM parsing, so a bundle saved by a Windows editor keeps its first
  certificate; SQL Server and PostgreSQL CA loading do the same.
- `src/opts/rustls_opts.rs`: PEM certificate chains and RSA private keys are
  decoded through `rustls-pki-types`, preserving the accepted key format while
  removing the unmaintained parser dependency.
- `src/opts/mod.rs`: the return type of `PathOrBuf::read` names the elided
  `Cow<'_, [u8]>` lifetime explicitly for current Rust compiler compatibility;
  runtime behaviour is unchanged.
- `Cargo.toml` updates the `lru` dependency metadata from the 0.12 series to
  the compatible 0.18 series, which contains the maintained iterator and
  cache-removal safety fixes, and removes `rustls-pemfile`. The
  prepared-statement cache API and TLS identity formats used by this crate are
  unchanged.

The upstream project is available at <https://github.com/blackbeam/mysql_async>.
Its Apache-2.0 and MIT licence texts remain alongside this notice.
