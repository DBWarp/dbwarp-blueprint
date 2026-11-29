# Support and problem reports

Use the [issue tracker](https://github.com/DBWarp/dbwarp-blueprint/issues) for
non-sensitive installation questions, reproducible defects and feature
requests. This channel does not promise a response time or a support service
level.

Report suspected vulnerabilities privately using the route in
[SECURITY.md](SECURITY.md), not a public issue.

## Information that helps

- Exact release tag, binary checksum, operating system and architecture.
- Database engine and version, or structured-file format, and whether the
  source is self-managed or managed.
- Command options with credentials, endpoints, paths and identifying selectors
  removed or replaced by clearly marked examples.
- The `DBP` diagnostic code, expected behaviour and actual behavior.
- A small synthetic reproduction when possible.

Do not upload production data, credentials or an unreviewed audit, bundle,
Blueprint or deck. Audits can contain identities and endpoints; anonymous
Blueprints can still reveal distinctive workload structure. Start with the
minimum safe description, and review each attachment before sharing it.

## Supported configurations

[STATUS.md](STATUS.md) describes capabilities and the supported database versions.
[BUILD.md](BUILD.md) describes platform and authentication-specific build
requirements. Source builds accept an installed Rust compiler at or above
`rust-version` in `Cargo.toml`. Release builds use the exact compiler in
`release-toolchain.toml` and record it in `PROVENANCE.json`.

Managed-service permission guidance is not a claim that every service or
configuration has been tested. Use the matching
[permission requirements](sql/grants/DATABASE_PERMISSIONS.md) and test the exact
configuration before production use.

For changes between collector versions, see [CHANGELOG.md](CHANGELOG.md).
