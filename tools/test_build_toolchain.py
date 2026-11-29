#!/usr/bin/env python3
"""Exercise source compiler selection and release pin propagation."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

import release_toolchain


ROOT = Path(__file__).resolve().parents[1]


class ReleaseToolchainTests(unittest.TestCase):
    def test_github_environment_uses_the_release_pin(self):
        with tempfile.TemporaryDirectory(dir=ROOT / "tmp") as folder:
            output = Path(folder) / "env"
            result = subprocess.run(
                [os.sys.executable, str(ROOT / "tools/release_toolchain.py"),
                 "--github-env", str(output)], check=True, text=True, capture_output=True,
            )
            version = release_toolchain.release_toolchain()
            self.assertEqual(result.stdout.strip(), version)
            self.assertEqual(output.read_text().splitlines(), [
                f"RUSTUP_TOOLCHAIN={version}", f"DBWARP_BLUEPRINT_TOOLCHAIN={version}",
            ])

    def test_release_workflow_reads_the_pin_instead_of_repeating_a_version(self):
        text = (ROOT / ".github/workflows/release-build.yml").read_text()
        self.assertEqual(text.count("- name: Read release toolchain"),
                         text.count("rustup toolchain install"))
        self.assertNotRegex(text, r"rustup (?:toolchain install|default) \d+\.\d+")
        self.assertNotRegex(text, r"rust_toolchain[\"']?\s*[:=]\s*[\"']\d+\.\d+")
        self.assertFalse((ROOT / "rust-toolchain.toml").exists())


@unittest.skipIf(os.name == "nt", "build.sh is a Unix source-build entry point")
class SourceCompilerTests(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory(dir=ROOT / "tmp")
        self.addCleanup(self.scratch.cleanup)
        self.root = Path(self.scratch.name)
        shutil.copy2(ROOT / "build.sh", self.root)
        shutil.copy2(ROOT / "release-toolchain.toml", self.root)
        (self.root / "Cargo.toml").write_text('[package]\nrust-version = "1.94.0"\n')
        self.bin = self.root / "bin"
        self.bin.mkdir()
        self.environment = dict(os.environ, PATH=str(self.bin) + os.pathsep + os.environ["PATH"],
                                ALLOW_NETWORK="0", CARGO_HOME=str(self.root / "cached cargo"),
                                TMPDIR=str(self.root), DBWARP_BLUEPRINT_BUILD_DIRTY="false",
                                DBWARP_BLUEPRINT_BUILD_REVISION="a" * 40)
        for key in ("TARGET", "CARGO_TARGET_DIR", "RUSTUP_TOOLCHAIN", "DBWARP_BLUEPRINT_FEATURES",
                    "DBWARP_BLUEPRINT_OFFLINE"):
            self.environment.pop(key, None)
        self.command("cargo", '''#!/usr/bin/env python3
import json, os, pathlib, sys
pathlib.Path("invocation.json").write_text(json.dumps({
    "args": sys.argv[1:], "compiler": os.environ["DBWARP_BLUEPRINT_TOOLCHAIN"],
    "cargo_home": os.environ.get("CARGO_HOME"),
}))
binary = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "release/dbwarp-blueprint"
binary.parent.mkdir(parents=True, exist_ok=True)
binary.write_bytes(b"compiled test binary\\n")
''')
        self.command("curl", '#!/bin/sh\necho "unexpected network access" >&2\nexit 99\n')

    def command(self, name, source):
        path = self.bin / name
        path.write_text(source)
        path.chmod(0o755)

    def build(self, version):
        self.command("rustc", f'#!/bin/sh\necho "rustc {version} (test)"\n')
        return subprocess.run(["bash", "build.sh"], cwd=self.root, env=self.environment,
                              text=True, capture_output=True)

    def test_minimum_and_newer_installed_compilers_work_without_network(self):
        for version in ("1.94.0", "1.99.1", "1.100.0"):
            with self.subTest(version=version):
                result = self.build(version)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                call = json.loads((self.root / "invocation.json").read_text())
                self.assertEqual(call["compiler"], version)
                self.assertEqual(call["cargo_home"], self.environment["CARGO_HOME"])
                self.assertEqual(call["args"], ["build", "--release", "--locked"])

    def test_modified_archive_preserves_revision_without_claiming_clean(self):
        self.environment.pop("DBWARP_BLUEPRINT_BUILD_DIRTY")
        self.environment.pop("DBWARP_BLUEPRINT_BUILD_REVISION")
        (self.root / ".dbwarp-source-revision").write_text("b" * 40 + "\n")
        (self.root / "src").mkdir()
        (self.root / "src/main.rs").write_text("// local change\n")
        result = self.build("1.99.1")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("source dirty    = unknown", result.stdout)
        self.assertIn("source revision = " + "b" * 40, result.stdout)

    def test_below_minimum_explains_requirement_without_downloading(self):
        result = self.build("1.93.0")
        self.assertEqual(result.returncode, 2)
        self.assertIn("1.94.0 or newer", result.stderr)
        self.assertFalse((self.root / "invocation.json").exists())

    def test_offline_bundle_keeps_frozen_build_and_custom_target_directory(self):
        (self.root / "vendor-crates").mkdir()
        self.environment["CARGO_TARGET_DIR"] = str(self.root / "build output")
        self.environment["DBWARP_BLUEPRINT_OFFLINE"] = "1"
        result = self.build("1.100.0")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        call = json.loads((self.root / "invocation.json").read_text())
        self.assertEqual(call["args"], ["build", "--release", "--frozen", "--offline", "--locked"])


if __name__ == "__main__":
    (ROOT / "tmp").mkdir(exist_ok=True)
    unittest.main()
