"""SYN-001 tone fixtures, version 1. Generate one second of mono float PCM."""

import math
from dataclasses import dataclass


@dataclass(frozen=True)
class Tone:
    frequency_hz: int
    sample_rate_hz: int

    @property
    def fixture_id(self):
        return f"syn-001-tone-v1-{self.frequency_hz}hz-{self.sample_rate_hz}hz"

    def samples(self):
        """Yield one sample per index with zero initial phase and 0.5 peak amplitude."""
        for index in range(self.sample_rate_hz):
            yield 0.5 * math.sin(math.tau * self.frequency_hz * index / self.sample_rate_hz)


TONES = tuple(
    Tone(frequency, rate)
    for frequency in (110, 440, 1000)
    for rate in (8000, 16000, 44100, 48000)
)
