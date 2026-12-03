import pathlib
import tomllib
import unittest


class ResearchScaffoldTest(unittest.TestCase):
    def test_manifest(self):
        root = pathlib.Path(__file__).resolve().parents[1]
        with (root / "pyproject.toml").open("rb") as manifest:
            project = tomllib.load(manifest)["project"]
        self.assertEqual(project["name"], "mnemosyne-research")
        self.assertEqual(project["dependencies"], [])
