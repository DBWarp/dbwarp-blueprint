#!/usr/bin/env python3
"""Read the release compiler without overriding ordinary source builds."""

import argparse
from pathlib import Path
import tomllib


ROOT = Path(__file__).resolve().parents[1]


def release_toolchain(root: Path = ROOT) -> str:
    with (root / "release-toolchain.toml").open("rb") as source:
        return tomllib.load(source)["toolchain"]["channel"]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--github-env", type=Path)
    args = parser.parse_args()
    version = release_toolchain()
    if args.github_env:
        with args.github_env.open("a", encoding="utf-8", newline="\n") as output:
            output.write(f"RUSTUP_TOOLCHAIN={version}\n")
            output.write(f"DBWARP_BLUEPRINT_TOOLCHAIN={version}\n")
    print(version)


if __name__ == "__main__":
    main()
