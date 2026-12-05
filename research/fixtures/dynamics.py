"""SYN-001 v1 gain and hard-clipping references derived from the 1 kHz tones."""

from dataclasses import dataclass

from research.fixtures.tones import Tone


@dataclass(frozen=True)
class DynamicsSignal:
    name: str
    tone: Tone
    gain: float

    @property
    def fixture_id(self):
        return f"syn-001-{self.name}-v1-{self.tone.sample_rate_hz}hz"

    def samples(self):
        """Apply gain and limit normalized PCM to the interval [-1, 1]."""
        for sample in self.tone.samples():
            yield min(1.0, max(-1.0, self.gain * sample))


DYNAMICS_SIGNALS = (
    DynamicsSignal("gain-eighth", Tone(1000, 8000), 0.125),
    DynamicsSignal("gain-half", Tone(1000, 8000), 0.5),
    DynamicsSignal("gain-one-and-half", Tone(1000, 8000), 1.5),
    DynamicsSignal("full-scale", Tone(1000, 8000), 2.0),
    DynamicsSignal("clip-mild", Tone(1000, 8000), 2.5),
    DynamicsSignal("clip-heavy", Tone(1000, 8000), 4.0),
    DynamicsSignal("clip-mild", Tone(1000, 16000), 2.5),
    DynamicsSignal("clip-heavy", Tone(1000, 16000), 4.0),
)
