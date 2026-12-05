"""SYN-001 v1 silence, DC and impulse references. One second of mono float PCM."""

from dataclasses import dataclass


@dataclass(frozen=True)
class LevelSignal:
    name: str
    sample_rate_hz: int
    amplitude: float
    impulse_index: int | None = None

    @property
    def fixture_id(self):
        return f"syn-001-{self.name}-v1-{self.sample_rate_hz}hz"

    def samples(self):
        """A constant level, or one nonzero sample at the given zero-based index."""
        for index in range(self.sample_rate_hz):
            if self.impulse_index is None or index == self.impulse_index:
                yield self.amplitude
            else:
                yield 0.0


LEVEL_SIGNALS = (
    LevelSignal("silence", 8000, 0.0),
    LevelSignal("silence", 48000, 0.0),
    LevelSignal("dc-positive", 8000, 0.25),
    LevelSignal("dc-negative", 8000, -0.25),
    LevelSignal("impulse-first", 8000, 1.0, 0),
    LevelSignal("impulse-middle", 8000, 1.0, 4000),
    LevelSignal("impulse-last", 8000, 1.0, 7999),
    LevelSignal("impulse-negative", 8000, -1.0, 4000),
)
