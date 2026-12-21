"""Packaging must retain notices and refuse a collision."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from package_desktop import archive


class Package(unittest.TestCase):
    def test_unsigned_binary_keeps_its_licenses_and_build_identity(self):
        with TemporaryDirectory() as folder:
            binary = Path(folder, "sitterlight")
            binary.write_bytes(b"program")
            destination = Path(folder, "studio.zip")
            archive(binary, destination, b"Crate notices", "revision-1", "aarch64-unknown-linux-gnu")
            with ZipFile(destination) as built:
                self.assertIsNone(built.testzip())
                self.assertEqual(built.read("sitterlight"), b"program")
                self.assertEqual(built.read("NOTICES.txt"), b"Crate notices")
                self.assertIn(b"SIL OPEN FONT LICENSE", built.read("Adwaita-OFL.txt"))
                self.assertIn(b"MIT License", built.read("LICENSE"))
                self.assertIn(b"revision-1", built.read("BUILD.txt"))
                self.assertIn(b"aarch64-unknown-linux-gnu", built.read("BUILD.txt"))
                self.assertIn(b"GLB", built.read("DESKTOP.md"))
                self.assertTrue((built.getinfo("sitterlight").external_attr >> 16) & 0o111)
            original = destination.read_bytes()
            with self.assertRaises(FileExistsError):
                archive(binary, destination, b"second", "revision-2", "other")
            self.assertEqual(original, destination.read_bytes())

    def test_no_incomplete_archive_after_a_missing_input(self):
        with TemporaryDirectory() as folder:
            destination = Path(folder, "studio.zip")
            with self.assertRaises(FileNotFoundError):
                archive(Path(folder, "missing"), destination, b"notices", "revision", "target")
            self.assertFalse(destination.exists())

    def test_an_empty_executable_or_missing_notice_cannot_be_distributed(self):
        with TemporaryDirectory() as folder:
            binary = Path(folder, "sitterlight.exe")
            destination = Path(folder, "windows.zip")
            for contents, notices in [(b"", b"Notices"), (b"program", b"  \n")]:
                binary.write_bytes(contents)
                with self.assertRaises(ValueError):
                    archive(binary, destination, notices, "revision", "x86_64-pc-windows-msvc")
                self.assertFalse(destination.exists())
