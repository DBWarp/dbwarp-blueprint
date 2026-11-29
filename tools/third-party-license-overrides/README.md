# Third-party licence-file overrides

Some crates in the locked graph declare a licence in `Cargo.toml` but omit the
standalone text from the published crate, or ship only a file that points to a
licence text it does not include. The notice builder adds the supplemental
licence texts identified below for those package versions, alongside any licence
files found in the package. An override may not replace a file the package
ships.

| Package | Source |
|---|---|
| `alloc-stdlib 0.3.0` | `dropbox/rust-alloc-no-stdlib`, `LICENSE` at the exact source revision recorded in the published crate |
| `keyed_priority_queue 0.4.2` | `AngelicosPhosphoros/keyed_priority_queue`, `LICENSE.md` at the published crate’s source revision `2656a970a1ff174010bb8ebfb676f922d2d59599`, with normalised line endings |
| `libgssapi 0.11.0` | `estokes/libgssapi`, `LICENSE` at the exact source revision recorded in the published crate |
| `quad-rand 0.2.3` | canonical MIT text with the package author's published name; the crate and its exact upstream source revision declare MIT but include no standalone licence file |
| `siphasher 1.0.2` | `jedisct1/rust-siphash`, `LICENSE-MIT` from the 1.0.4 tag, the first upstream release that includes it; the 1.0.2 crate and tag ship only `COPYING`, which names that file and carries the copyright lines |

Other packages without a bundled standalone file either select the complete
Apache-2.0 text already shipped at the repository root, or are represented by
a package-metadata notice. The current locked graph has no package represented
only by a package-metadata notice.
