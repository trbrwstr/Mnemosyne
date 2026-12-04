import math
import unittest

from research.fixtures.tones import TONES


def dominant_bin(samples):
    # Count positive-going zero crossings as a coarse independent frequency estimate.
    crossings = sum(a <= 0 < b for a, b in zip(samples, samples[1:]))
    # Check the actual one-second DFT magnitudes around that estimate.
    def power(k):
        step = math.tau * k / len(samples)
        real = math.fsum(x * math.cos(step * n) for n, x in enumerate(samples))
        imag = math.fsum(x * math.sin(step * n) for n, x in enumerate(samples))
        return real * real + imag * imag

    return max(range(crossings - 1, crossings + 2), key=power)


class SyntheticToneTests(unittest.TestCase):
    def test_versioned_grid(self):
        expected = {(f, r) for f in (110, 440, 1000) for r in (8000, 16000, 44100, 48000)}
        self.assertEqual({(t.frequency_hz, t.sample_rate_hz) for t in TONES}, expected)
        self.assertEqual(len({t.fixture_id for t in TONES}), 12)
        self.assertEqual(len(TONES), 12)

    def test_pcm_reference_values(self):
        for tone in TONES:
            with self.subTest(fixture=tone.fixture_id):
                samples = list(tone.samples())
                self.assertEqual(len(samples), tone.sample_rate_hz)
                self.assertEqual(samples, list(tone.samples()))
                self.assertEqual(samples[0], 0.0)
                self.assertLessEqual(max(map(abs, samples)), 0.5)
                rms = math.sqrt(math.fsum(x * x for x in samples) / len(samples))
                self.assertAlmostEqual(rms, 0.5 / math.sqrt(2), delta=1e-12)
                self.assertEqual(dominant_bin(samples), tone.frequency_hz)
