// Package math holds the number theory templates: fast exponentiation (real
// and modular), GCD and LCM, and the sieve of Eratosthenes. The package
// shares its name with the standard library's math, which a file here would
// have to import under another name. Lines marked SLOT change from problem
// to problem.
package math

// MyPow returns x raised to n by binary exponentiation: square the base and
// halve the exponent, multiplying the base in whenever the low bit is set.
// O(log n). A negative n inverts x first; -n is computed on int (64-bit),
// so n = MinInt32 is safe. 50.
func MyPow(x float64, n int) float64 {
	if n < 0 {
		x, n = 1/x, -n
	}
	result := 1.0
	for ; n > 0; n >>= 1 {
		if n&1 == 1 {
			result *= x
		}
		x *= x
	}
	return result
}

// ModPow returns base^exp mod m in O(log exp). Reduce after every multiply so
// products stay below m², which fits in int64 for m up to about 3·10^9.
// 372, 1922, 1969.
func ModPow(base, exp, m int) int {
	result := 1 % m
	base %= m
	for ; exp > 0; exp >>= 1 {
		if exp&1 == 1 {
			result = result * base % m
		}
		base = base * base % m
	}
	return result
}

// GCD returns the greatest common divisor (Euclid): gcd(a, b) = gcd(b, a mod b).
// O(log min(a, b)). 1071, 914, 365 (the jug amounts reachable are the multiples of the GCD).
func GCD(a, b int) int {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

// LCM returns the least common multiple. Dividing before multiplying keeps
// the intermediate value small. 2413.
func LCM(a, b int) int {
	return a / GCD(a, b) * b
}

// Sieve reports which of 0..n are prime. Cross out multiples of each prime p
// starting at p*p, since smaller multiples already have a smaller factor.
// O(n log log n). 204, 2523.
func Sieve(n int) []bool {
	isPrime := make([]bool, n+1)
	for i := 2; i <= n; i++ {
		isPrime[i] = true
	}
	for p := 2; p*p <= n; p++ {
		if isPrime[p] {
			for m := p * p; m <= n; m += p {
				isPrime[m] = false
			}
		}
	}
	return isPrime
}
