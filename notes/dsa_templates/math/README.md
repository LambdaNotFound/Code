# Math

Use it when the input is one or two large numbers rather than a collection, or when the answer is "modulo 10⁹+7". Most of the work is spotting the formula; the templates are the few loops that keep coming back.

| Variant | Go · Python/Rust | Key idea | Repo problems |
|---|---|---|---|
| Fast power | `MyPow` · `my_pow` | square the base, halve the exponent | 50 |
| Modular power | `ModPow` · `mod_pow` | reduce after every multiply | (none in the repo) |
| GCD / LCM | `GCD` `LCM` · `gcd` `lcm` | Euclid; LCM divides before it multiplies | (none in the repo) |
| Sieve | `Sieve` · `sieve` | cross out from p², for p up to √n | (none in the repo) |

Two repo problems are closed forms. Egg Drop with 2 eggs (1884) asks for the smallest k with k(k+1)/2 ≥ n. Points Inside a Circle (1828) tests (x−cx)² + (y−cy)² ≤ r², comparing squares so no `sqrt` is needed.

**Standard library:** Python has `pow(b, e, m)`, `math.gcd`, `math.lcm`, `math.isqrt` and `math.comb`. Go has `math/big` for arbitrary precision and `math.Sqrt`, but no integer gcd. Rust std has `pow`, `powi`, `checked_mul` and `isqrt` (recent), but no gcd.

**Pitfalls**
- `-n` overflows at `INT_MIN`. Widen to 64 bits before negating (Rust's `my_pow` does), or use Go's 64-bit `int`.
- Modular arithmetic: `(a - b) % m` can come out negative in Go and Rust. Write `((a-b)%m + m) % m`. Python's `%` is never negative for a positive m.
- Compare squared distances instead of calling `sqrt`; it avoids floating-point error.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/math](../../../go/dsa/math/)
