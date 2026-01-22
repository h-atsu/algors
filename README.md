# algors

A library that implements math, optimization, and statistics algorithms in Rust and exposes them to Python.

- **algors = algorithm + rust**
- The goal is a Python-friendly API backed by Rust performance and safety.

## Status

Currently, **math** includes factorial implementations.

## Usage (Python)

```python
from algors.math import factorial, naive_factorial

print(factorial(10))      # 3628800
print(naive_factorial(10))
```

## Project layout (overview)

- `src/lib.rs` Rust implementation (PyO3 extension)
- `src/algors/` Python package
- `src/algors/math/` math module

## Roadmap

Planned algorithm groups:

- `math` (python.math like)
- `optimize` (scipy.optimize like)
- `stats` (scipy.stats like)
- `integrate` (scipy.integrate like)

## Build

This project uses PyO3 + maturin to build the Python extension.

```bash
# Example: development build
maturin develop --release
```

