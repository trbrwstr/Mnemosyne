import math
import unittest

from research.fixtures.dynamics import DYNAMICS_SIGNALS
from research.fixtures.tones import TONES


class SyntheticDynamicsTests(unittest.TestCase):
    def test_fixture_inventory(self):
        self.assertEqual(len(DYNAMICS_SIGNALS), 8)
        self.assertEqual(len({f.fixture_id for f in TONES + DYNAMICS_SIGNALS}), 20)

    def test_unclipped_gain(self):
        expected_peaks = {
            "gain-eighth": 0.0625,
            "gain-half": 0.25,
            "gain-one-and-half": 0.75,
            "full-scale": 1.0,
        }
        by_id = {f.fixture_id: f for f in DYNAMICS_SIGNALS}
        for name, peak in expected_peaks.items():
            with self.subTest(signal=name):
                samples = list(by_id[f"syn-001-{name}-v1-8000hz"].samples())
                self.assertEqual(len(samples), 8000)
                self.assertEqual(samples[0], 0.0)
                self.assertAlmostEqual(samples[2], peak)
                self.assertAlmostEqual(samples[6], -peak)
                self.assertAlmostEqual(samples[1], peak / math.sqrt(2))
                rms = math.sqrt(math.fsum(x * x for x in samples) / len(samples))
                self.assertAlmostEqual(rms, peak / math.sqrt(2), delta=1e-12)

    def test_clipped_plateaus_and_preserved_low_samples(self):
        # Counts are per polarity over 1000 cycles. At 8 kHz each cycle
        # samples multiples of pi/4, and at 16 kHz multiples of pi/8.
        expected = {
            ("mild", 8000): (1000, 1.25 / math.sqrt(2)),
            ("heavy", 8000): (3000, 1.0),
            ("mild", 16000): (3000, 1.25 * math.sin(math.pi / 8)),
            ("heavy", 16000): (5000, 2 * math.sin(math.pi / 8)),
        }
        by_id = {f.fixture_id: f for f in DYNAMICS_SIGNALS}
        for (name, rate), (plateau_count, first_positive) in expected.items():
            with self.subTest(signal=name, sample_rate=rate):
                fixture = by_id[f"syn-001-clip-{name}-v1-{rate}hz"]
                samples = list(fixture.samples())
                self.assertEqual(len(samples), rate)
                self.assertEqual(samples, list(fixture.samples()))
                self.assertEqual(samples.count(1.0), plateau_count)
                self.assertEqual(samples.count(-1.0), plateau_count)
                self.assertLessEqual(max(map(abs, samples)), 1.0)
                self.assertAlmostEqual(samples[1], first_positive)
                self.assertAlmostEqual(samples[1 + rate // 2000], -first_positive)
