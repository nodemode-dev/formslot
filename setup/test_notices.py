"""Tests for setup/notices.py. Run with: python3 -m unittest discover -s setup -p 'test_*.py'"""

import os
import sys
import tempfile
import unittest
from typing import List, Optional

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import notices  # noqa: E402

REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def _package(name: str, version: str, folder: Optional[str], licence: str = "MIT") -> dict:
    return {
        "id": f"{REGISTRY}#{name}@{version}",
        "name": name,
        "version": version,
        "license": licence,
        "license_file": None,
        "repository": f"https://example.org/{name}",
        "source": REGISTRY,
        "manifest_path": os.path.join(folder, "Cargo.toml") if folder else "",
    }


def _dep(pkg_id: str, kinds: List[Optional[str]]) -> dict:
    return {"pkg": pkg_id, "dep_kinds": [{"kind": kind, "target": None} for kind in kinds]}


def _crate_folder(root: str, name: str, files: dict) -> str:
    folder = os.path.join(root, name)
    os.makedirs(folder)
    for base, body in {"Cargo.toml": "", **files}.items():
        with open(os.path.join(folder, base), "w", encoding="utf-8") as handle:
            handle.write(body)
    return folder


class NoticesTest(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        root = self.tmp.name
        mit = "MIT License\n\nCopyright (c) example\n"
        self.normal = _package("alpha", "1.0.0", _crate_folder(root, "alpha", {"LICENSE-MIT": mit, "src.rs": "x"}))
        self.shared = _package("beta", "2.0.0", _crate_folder(root, "beta", {"LICENSE": mit}))
        self.bare = _package("gamma", "0.1.0", _crate_folder(root, "gamma", {}))
        self.gone = _package("delta", "3.0.0", None, "Apache-2.0")
        self.dev = _package("tester", "9.9.9", _crate_folder(root, "tester", {"LICENSE": "dev only\n"}))
        self.build = _package("builder", "1.1.1", _crate_folder(root, "builder", {"LICENSE": "build only\n"}))
        self.sqlite = _package("libsqlite3-sys", "0.39.1", _crate_folder(root, "libsqlite3-sys", {"LICENSE": mit}))
        cli = {"id": "path+file:///repo/cli#formslot-cli@0.1.0", "name": "formslot-cli", "version": "0.1.0",
               "source": None, "manifest_path": "/repo/cli/Cargo.toml"}
        packages = [cli, self.normal, self.shared, self.bare, self.gone, self.dev, self.build, self.sqlite]
        nodes = [
            {"id": cli["id"], "deps": [_dep(self.normal["id"], [None]), _dep(self.dev["id"], ["dev"]),
                                       _dep(self.build["id"], ["build"]), _dep(self.sqlite["id"], [None])]},
            {"id": self.normal["id"], "deps": [_dep(self.shared["id"], [None, "build"]), _dep(self.bare["id"], [None])]},
            {"id": self.shared["id"], "deps": [_dep(self.gone["id"], [None])]},
            {"id": self.bare["id"], "deps": []},
            {"id": self.gone["id"], "deps": []},
            {"id": self.dev["id"], "deps": []},
            {"id": self.build["id"], "deps": []},
            {"id": self.sqlite["id"], "deps": []},
        ]
        self.metadata = {"packages": packages, "resolve": {"nodes": nodes}}

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_only_normal_dependencies_ship(self) -> None:
        names = [p["name"] for p in notices.shipped_packages(self.metadata)]
        self.assertEqual(names, ["alpha", "beta", "delta", "gamma", "libsqlite3-sys"])

    def test_sections_carry_licence_files_or_say_why_not(self) -> None:
        by_name = {s.name: s for s in notices.generate(self.metadata)}
        self.assertEqual([name for name, _ in by_name["alpha"].files], ["LICENSE-MIT"])
        self.assertEqual(by_name["gamma"].files, ())
        self.assertEqual(by_name["gamma"].note, notices.CRATE_NOTES["no-files"])
        self.assertEqual(by_name["delta"].note, notices.CRATE_NOTES["missing"])
        self.assertEqual(by_name["delta"].licence, "Apache-2.0")
        self.assertEqual(by_name["sqlite"].kind, "bundled")

    def test_render_and_parse_round_trip_with_shared_texts(self) -> None:
        sections = notices.generate(self.metadata)
        text = notices.render(sections)
        self.assertIn("[[ file LICENSE: shared text T1 ]]", text)
        self.assertEqual(text.count("Copyright (c) example"), 1)
        self.assertEqual(notices.compare(sections, notices.parse(text)), [])
        self.assertEqual(notices.parse(text), sorted(sections, key=lambda s: (notices.KIND_ORDER[s.kind], s.name)))

    def test_compare_reports_missing_extra_and_changed(self) -> None:
        sections = notices.generate(self.metadata)
        listed = notices.parse(notices.render(sections))
        stale = [s for s in listed if s.name != "alpha"]
        stale += [notices.Section("crate", "old", "0.0.1", "MIT", "x")]
        stale = [notices.Section(s.kind, s.name, s.version, "BSD-3-Clause", s.source, s.files, s.note)
                 if s.name == "beta" else s for s in stale]
        stale = [notices.Section(s.kind, s.name, s.version, s.licence, s.source, (), s.note)
                 if s.name == "libsqlite3-sys" else s for s in stale]
        self.assertEqual(notices.compare(sections, stale), [
            "crate alpha 1.0.0 ships but has no notice",
            "crate old 0.0.1 has a notice but no longer ships",
            "crate beta 2.0.0 is MIT but the notice says BSD-3-Clause",
            "crate libsqlite3-sys 0.39.1 has licence files but the notice carries none",
        ])


if __name__ == "__main__":
    unittest.main()
