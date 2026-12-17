# finite-field-rs

A zero-dependency finite field ($\mathbb{F}_p$) and modular arithmetic library implemented in Rust.

## Features
- Basic field operations: addition, subtraction, and multiplication modulo a prime $p$.
- Fast modular exponentiation using binary exponentiation.
- Multiplicative inverse via Fermat's Little Theorem ($a^{p-2} \pmod p$).
- Division in $\mathbb{F}_p$ ($a \cdot b^{-1} \pmod p$).
- Unit tests verifying field arithmetic axioms and inverses.

## How to Run
Run the example:
```bash
cargo run
```

Run the unit tests:
```bash
cargo test
```