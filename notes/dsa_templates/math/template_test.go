package math

import "fmt"

func ExampleMyPow() {
	fmt.Printf("%.5f %.5f %.5f\n", MyPow(2, 10), MyPow(2.1, 3), MyPow(2, -2))
	fmt.Println(MyPow(1, -2147483648))
	// Output:
	// 1024.00000 9.26100 0.25000
	// 1
}

func ExampleModPow() {
	fmt.Println(ModPow(2, 10, 1000), ModPow(3, 200, 1_000_000_007), ModPow(5, 0, 1))
	// Output: 24 136318165 0
}

func ExampleGCD() {
	fmt.Println(GCD(12, 18), GCD(7, 0), LCM(4, 6))
	// Output: 6 7 12
}

func ExampleSieve() {
	var primes []int
	for i, p := range Sieve(30) {
		if p {
			primes = append(primes, i)
		}
	}
	fmt.Println(primes)
	// Output: [2 3 5 7 11 13 17 19 23 29]
}
