# Research laboratory
Python 3.11+ candidate environment. Create a virtual environment and, after dependency review, install optional analysis/dev extras from pyproject.toml. Versions are not locked yet; lock and audit before real experiments. CI currently uses only the Python standard library to validate TOML and synthetic fixture structure. Do not download data, models or personal exports automatically. Register experiments with dataset manifest, split, seeds, code version and metrics; private runs stay outside Git.

## SYN-001 tone fixtures

Version 1 defines 12 original mono tones. Each combines one frequency (110, 440, or 1000 Hz) with one sample rate (8000, 16000, 44100, or 48000 Hz). Each lasts one second, starts at zero phase, and has a peak amplitude of 0.5 in normalized floating-point PCM. Each spans an integer number of cycles. There is no seed, resampling or quantization. IDs include the recipe version, frequency and sample rate. The recipe is deterministic within one runtime. Floating-point values may differ slightly across math libraries.

From the repository root, run `python -m unittest discover -s research/tests -v`. In Python, import `TONES` from `research.fixtures.tones` and iterate over a fixture's `samples()` to generate PCM in memory. The reference checks use the analytical sine RMS and check local Fourier magnitudes around the zero-crossing frequency estimate.

## SYN-001 silence, DC and impulse fixtures

Import `LEVEL_SIGNALS` from `research.fixtures.levels` and iterate over each fixture's `samples()`. Version 1 uses one second of mono float PCM per case. Silence at 8 and 48 kHz provides exact zero-energy references. The two constant offsets at 8 kHz have means of +0.25 and −0.25 and identical RMS levels of 0.25.

At 8 kHz, three positive unit impulses occur at sample 0, 4000 or 7999. A negative unit impulse at sample 4000 checks polarity. Each has a sum of squared samples of exactly one. The first and last positions expose dropped boundary samples. All eight recipes generate samples in memory without randomness.

Together with the tones, these cover 20 of the 48 planned signals. The [pilot plan](../docs/PILOT_DATASETS.md) also calls for 40 fictional metadata cases.
