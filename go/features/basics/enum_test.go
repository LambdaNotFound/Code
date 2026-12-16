package basics

import (
	"fmt"
	"sync"
	"testing"

	"github.com/stretchr/testify/assert"
)

type Color int

const (
	Red Color = iota // iota represents the zero-indexed integer ordinal number of the current
	Blue
	White
	Green
	Yellow
)

func (c Color) String() string {
	return []string{"R", "B", "W", "G", "Y"}[c]
}

type Card struct {
	color Color
	cost  map[Color]int
}

func NewCard(color Color, cost map[Color]int) Card {
	return Card{color: color, cost: cost}
}

type Player struct {
	gems  map[Color]int
	cards []Card
	// Task 3
	discount map[Color]int
	// Task 4
	mutex sync.Mutex
}

func NewPlayer(gems map[Color]int) *Player {
	return &Player{gems: gems, cards: []Card{}, discount: make(map[Color]int)}
}

// Task 1
func (p *Player) canPurchase(card Card) bool {
	for color, cost := range card.cost {
		actualCost := max(0, cost-p.discount[color])
		if p.gems[color]-actualCost < 0 {
			return false
		}
	}
	return true
}

// Task 2
func (p *Player) Purchase(card Card) bool {
	p.mutex.Lock()
	defer p.mutex.Unlock()

	if !p.canPurchase(card) {
		return false
	}

	for color, cost := range card.cost {
		actualCost := max(0, cost-p.discount[color])
		p.gems[color] -= actualCost
	}
	p.cards = append(p.cards, card)
	p.discount[card.color]++ // Task 3, O(1) incremental update
	return true
}

func Test_Color_String(t *testing.T) {
	for color, want := range map[Color]string{Red: "R", Blue: "B", White: "W", Green: "G", Yellow: "Y"} {
		assert.Equal(t, want, color.String())
	}
	assert.Equal(t, "G", fmt.Sprint(Green), "fmt uses the Stringer")
	assert.Equal(t, Color(4), Yellow, "iota counts from 0")
}

func Test_Player_Purchase(t *testing.T) {
	t.Run("enough gems: pays the cost and keeps the card", func(t *testing.T) {
		p := NewPlayer(map[Color]int{Red: 3, Blue: 1})
		card := NewCard(Green, map[Color]int{Red: 2, Blue: 1})
		assert.True(t, p.Purchase(card))
		assert.Equal(t, map[Color]int{Red: 1, Blue: 0}, p.gems)
		assert.Equal(t, []Card{card}, p.cards)
		assert.Equal(t, 1, p.discount[Green])
	})

	t.Run("short of one color: refused, nothing changes", func(t *testing.T) {
		p := NewPlayer(map[Color]int{Red: 3, Blue: 0})
		assert.False(t, p.Purchase(NewCard(Green, map[Color]int{Red: 2, Blue: 1})))
		assert.Equal(t, map[Color]int{Red: 3, Blue: 0}, p.gems)
		assert.Empty(t, p.cards)
		assert.Empty(t, p.discount)
	})

	t.Run("each owned card discounts its color by one", func(t *testing.T) {
		p := NewPlayer(map[Color]int{Red: 2, White: 1})
		assert.True(t, p.Purchase(NewCard(White, map[Color]int{Red: 2})))   // discount[White] = 1
		assert.True(t, p.Purchase(NewCard(White, map[Color]int{White: 2}))) // costs 1 White
		assert.Equal(t, 0, p.gems[White])
		assert.Equal(t, 2, p.discount[White])
	})

	t.Run("a discount above the cost makes it free, not a refund", func(t *testing.T) {
		p := NewPlayer(map[Color]int{Blue: 0})
		p.discount[Blue] = 3
		assert.True(t, p.Purchase(NewCard(Red, map[Color]int{Blue: 1})))
		assert.Equal(t, 0, p.gems[Blue])
	})
}

// Task 4: the mutex makes check-then-pay atomic. Fifty buyers race for ten
// affordable cards; exactly ten win, and -race reports no data race.
func Test_Player_Purchase_concurrent(t *testing.T) {
	p := NewPlayer(map[Color]int{Blue: 10})
	card := NewCard(White, map[Color]int{Blue: 1}) // White discounts nothing it costs

	var wg sync.WaitGroup
	var won sync.Map
	for i := range 50 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			if p.Purchase(card) {
				won.Store(i, true)
			}
		}()
	}
	wg.Wait()

	wins := 0
	won.Range(func(_, _ any) bool { wins++; return true })
	assert.Equal(t, 10, wins)
	assert.Equal(t, 0, p.gems[Blue])
	assert.Len(t, p.cards, 10)
	assert.Equal(t, 10, p.discount[White])
}
