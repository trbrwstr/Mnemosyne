import math
import unittest

from research.fixtures.levels import LEVEL_SIGNALS
from research.fixtures.tones import TONES


class SyntheticLevelTests(unittest.TestCase):
    def test_fixture_inventory(self):
        fixtures = TONES + LEVEL_SIGNALS
        self.assertEqual(len(fixtures), 20)
        self.assertEqual(len({f.fixture_id for f in fixtures}), 20)

    def test_constant_levels(self):
        expected = {
            "syn-001-silence-v1-8000hz": (8000, 0.0),
            "syn-001-silence-v1-48000hz": (48000, 0.0),
            "syn-001-dc-positive-v1-8000hz": (8000, 0.25),
            "syn-001-dc-negative-v1-8000hz": (8000, -0.25),
        }
        by_id = {f.fixture_id: f for f in LEVEL_SIGNALS}
        for fixture_id, (count, level) in expected.items():
            with self.subTest(fixture=fixture_id):
                samples = list(by_id[fixture_id].samples())
                self.assertEqual(len(samples), count)
                self.assertEqual(set(samples), {level})

    def test_impulse_positions_and_energy(self):
        expected = {
            "first": (0, 1.0),
            "middle": (4000, 1.0),
            "last": (7999, 1.0),
            "negative": (4000, -1.0),
        }
        by_id = {f.fixture_id: f for f in LEVEL_SIGNALS}
        for name, (position, amplitude) in expected.items():
            with self.subTest(impulse=name):
                fixture = by_id[f"syn-001-impulse-{name}-v1-8000hz"]
                samples = list(fixture.samples())
                self.assertEqual(len(samples), 8000)
                self.assertEqual(samples[position], amplitude)
                self.assertEqual(samples.count(0.0), 7999)
                self.assertEqual(math.fsum(x * x for x in samples), 1.0)
