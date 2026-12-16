package dp

import "fmt"

func ExampleMaxProfitCooldown() {
	fmt.Println(MaxProfitCooldown([]int{1, 2, 3, 0, 2}), MaxProfitCooldown([]int{1}))
	// Output: 3 0
}

func ExampleMaxProfitFee() {
	fmt.Println(MaxProfitFee([]int{1, 3, 2, 8, 4, 9}, 2), MaxProfitFee([]int{1, 3, 7, 5, 10, 3}, 3))
	// Output: 8 6
}

func ExampleMaxProfitK() {
	fmt.Println(MaxProfitK(2, []int{2, 4, 1}), MaxProfitK(2, []int{3, 2, 6, 5, 0, 3}), MaxProfitK(1, []int{7, 6, 4, 3, 1}))
	// Output: 2 7 0
}
