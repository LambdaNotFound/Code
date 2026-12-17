# Bit manipulation

Use it when a problem asks for O(1) space over integers, says "every element appears twice except one", counts bits, or forbids arithmetic operators. For subsets encoded as integers, see [bitmask](../bitmask/).

| Trick | Go · Python/Rust | Identity | Repo problems |
|---|---|---|---|
| Clear the lowest set bit | `HammingWeight` · `hamming_weight` | `x & (x-1)` | 191 (the repo shifts one bit at a time instead) |
| DP on bits | `CountBits` · `count_bits` | `bits(i) = bits(i>>1) + (i&1)` | 338 |
| XOR cancellation | `MissingNumber` · `missing_number` | `a^a = 0`, `a^0 = a` | 268 |
| Reverse bits | `ReverseBits` · `reverse_bits` | shift out of one end, into the other | 190 |
| Add without `+` | `GetSum` · `get_sum` | sum = `a^b`, carry = `(a&b)<<1` | 371 |
| Isolate the lowest bit | `LowestSetBit` · `lowest_set_bit` | `x & -x` | (Fenwick tree; none in the repo) |

**Other identities worth knowing:** `x & 1` is the parity. `x >> k & 1` reads bit k. `x | 1<<k` sets it, `x &^ (1<<k)` in Go or `x & !(1<<k)` in Rust clears it, and `x ^ 1<<k` toggles it. `x > 0 && x&(x-1) == 0` tests for a power of two.

**Standard library:** Go has `math/bits` (`OnesCount`, `Reverse32`, `TrailingZeros`, `Len`). Python has `int.bit_count()` (3.10+) and `int.bit_length()`. Rust has `count_ones`, `reverse_bits`, `trailing_zeros` and `leading_zeros` on every integer type.

**Pitfalls**
- Python ints are unbounded, so a negative number never runs out of 1 bits. Mask with `0xFFFFFFFF` and convert back to signed at the end (`get_sum`), or the carry loop never ends.
- Go: `&` binds tighter than `+`, the reverse of C. Write `res[i>>1] + (i & 1)` with parentheses anyway, for readers.
- Rust: `-x` on `i32::MIN` overflows and panics in debug builds, so use `wrapping_neg()`. A shift by 32 or more on a `u32` panics too; use `checked_shl` when the amount comes from input.

[template.go](template.go) · [template.py](template.py) · [template.rs](template.rs) · solutions: [go/dsa/bit_manipulation](../../../go/dsa/bit_manipulation/)
