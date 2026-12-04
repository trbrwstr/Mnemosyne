# Research laboratory
Python 3.11+ candidate environment. Create a virtual environment and, after dependency review, install optional analysis/dev extras from pyproject.toml. Versions are not locked yet; lock and audit before real experiments. CI currently uses only the Python standard library to validate TOML and synthetic fixture structure. Do not download data, models or personal exports automatically. Register experiments with dataset manifest, split, seeds, code version and metrics; private runs stay outside Git.

## SYN-001 tone fixtures

Version 1 defines 12 original mono tones. Each combines one frequency (110, 440, or 1000 Hz) with one sample rate (8000, 16000, 44100, or 48000 Hz). Each lasts one second, starts at zero phase, and has a peak amplitude of 0.5 in normalized floating-point PCM. Each spans an integer number of cycles. There is no seed, resampling or quantization. IDs include the recipe version, frequency and sample rate. The recipe is deterministic within one runtime. Floating-point values may differ slightly across math libraries.

From the repository root, run `python -m unittest discover -s research/tests -v`. In Python, import `TONES` from `research.fixtures.tones` and iterate over a fixture's `samples()` to generate PCM in memory. The reference checks use the analytical sine RMS and check local Fourier magnitudes around the zero-crossing frequency estimate. The remaining 36 signal cases and 40 metadata cases in the [pilot plan](../docs/PILOT_DATASETS.md) are pending.
