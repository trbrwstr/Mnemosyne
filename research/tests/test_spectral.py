import math
import unittest

from research.fixtures.dynamics import DYNAMICS_SIGNALS
from research.fixtures.levels import LEVEL_SIGNALS
from research.fixtures.spectral import CHIRPS, HARMONIC_MIXTURES
from research.fixtures.tones import TONES


class SyntheticSpectralTests(unittest.TestCase):
    def test_catalog_and_regeneration(self):
        catalog = TONES + LEVEL_SIGNALS + DYNAMICS_SIGNALS + HARMONIC_MIXTURES + CHIRPS
        self.assertEqual(len(catalog), 36)
        self.assertEqual(len({fixture.fixture_id for fixture in catalog}), 36)
        for fixture in HARMONIC_MIXTURES + CHIRPS:
            with self.subTest(fixture=fixture.fixture_id):
                samples = list(fixture.samples())
                self.assertEqual(len(samples), fixture.sample_rate_hz)
                self.assertEqual(samples, list(fixture.samples()))
                self.assertEqual(samples[0], 0.0)

    def test_mixture_components_and_total_energy(self):
        mixtures = {f.fixture_id: f for f in HARMONIC_MIXTURES}
        for rate in (8000, 16000):
            for overtone, amplitude in ((400, 0.25), (600, 0.125)):
                key = f"syn-001-mixture-v1-200-{overtone}hz-{rate}hz"
                with self.subTest(fixture=key):
                    samples = list(mixtures[key].samples())
                    for hz, expected in ((200, 0.5), (overtone, amplitude)):
                        projection = math.fsum(
                            x * math.sin(math.tau * hz * i / rate)
                            for i, x in enumerate(samples)
                        )
                        self.assertAlmostEqual(2 * projection / rate, expected, places=11)
                    power = math.fsum(x * x for x in samples) / rate
                    self.assertAlmostEqual(power, (0.25 + amplitude**2) / 2, places=11)

    def test_sweep_phase_from_midpoint_frequencies(self):
        chirps = {f.fixture_id: f for f in CHIRPS}
        for rate in (8000, 16000):
            for start, end in ((240, 1200), (1200, 240)):
                key = f"syn-001-chirp-v1-{start}-{end}hz-{rate}hz"
                with self.subTest(fixture=key):
                    cycles = 0.0
                    for i, sample in enumerate(chirps[key].samples()):
                        self.assertAlmostEqual(sample, 0.5 * math.sin(math.tau * cycles), delta=1e-8)
                        # A linear ramp's mean frequency over one sample
                        # interval equals its instantaneous midpoint frequency.
                        midpoint_hz = start + (end - start) * ((i + 0.5) / rate)
                        cycles += midpoint_hz / rate
