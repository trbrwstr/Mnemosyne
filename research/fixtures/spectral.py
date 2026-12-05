"""SYN-001 v1 harmonic mixtures and linear frequency sweeps."""

import math
from dataclasses import dataclass


@dataclass(frozen=True)
class HarmonicMixture:
    sample_rate_hz: int
    overtone_hz: int
    overtone_amplitude: float

    @property
    def fixture_id(self):
        return f"syn-001-mixture-v1-200-{self.overtone_hz}hz-{self.sample_rate_hz}hz"

    def samples(self):
        for index in range(self.sample_rate_hz):
            phase = math.tau * index / self.sample_rate_hz
            yield 0.5 * math.sin(200 * phase) + self.overtone_amplitude * math.sin(
                self.overtone_hz * phase
            )


@dataclass(frozen=True)
class LinearChirp:
    sample_rate_hz: int
    start_hz: int
    end_hz: int

    @property
    def fixture_id(self):
        return f"syn-001-chirp-v1-{self.start_hz}-{self.end_hz}hz-{self.sample_rate_hz}hz"

    def samples(self):
        # Integrate the linear frequency ramp to get continuous phase in cycles.
        slope_hz_per_second = self.end_hz - self.start_hz
        for index in range(self.sample_rate_hz):
            t = index / self.sample_rate_hz
            cycles = self.start_hz * t + 0.5 * slope_hz_per_second * t * t
            yield 0.5 * math.sin(math.tau * cycles)


HARMONIC_MIXTURES = tuple(
    HarmonicMixture(rate, overtone, amplitude)
    for rate in (8000, 16000)
    for overtone, amplitude in ((400, 0.25), (600, 0.125))
)

CHIRPS = tuple(
    LinearChirp(rate, start, end)
    for rate in (8000, 16000)
    for start, end in ((240, 1200), (1200, 240))
)
