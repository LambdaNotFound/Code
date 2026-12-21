package interview

import (
	"sort"
	"strconv"
)

type Account struct {
	id      string
	balance int
	// level 2
	outgoing int
	// level 4
	history []BalanceSnapshot // ordered by timestamp
}

// level 3
type Payment struct {
	id        string
	accountId string
	amount    int
	executeAt int
	canceled  bool
	executed  bool
}

/**
 * BankingSystem — CodeSignal "Banking System" progressive mock interview,
 * levels 1-4 built up in a single type:
 *   level 1: CreateAccount, Deposit, Transfer
 *   level 2: outgoing-amount tracking + TopSpenders ranking
 *   level 3: delayed/scheduled Payments, lazily applied via processPending
 *            (called at the top of every operation) instead of a timer
 *   level 4: per-account balance history (BalanceSnapshot) for point-in-time
 *            GetBalance, and MergeAccounts combining two accounts' state,
 *            where the merged history is the sum of both balances over time
 *
 * Storage: accounts map[id]*Account for O(1) lookup; payments kept in a
 * single slice ordered by creation time and scanned+filtered on each
 * processPending call rather than removed, so canceled/executed payments
 * are just flagged in place.
 *
 * Complexity: CreateAccount/Deposit/Transfer/GetBalance are O(1) plus the
 * O(p + d log d) cost of processPending (p = total payments ever scheduled,
 * d = those now due) and, for GetBalance, O(h) to scan an account's history
 * (h = snapshot count).
 * TopSpenders is O(a log a) (a = number of accounts) for the sort.
 * MergeAccounts is O(h1+h2) to merge the two histories.
 */
type BankingSystem struct {
	accounts map[string]*Account
	// level 3
	payments       []*Payment // ordered by creation
	paymentCounter int
}

// level 4
type BalanceSnapshot struct {
	timestamp int
	balance   int
}

func NewBankingSystem() *BankingSystem {
	return &BankingSystem{
		accounts: make(map[string]*Account),
	}
}

// level 3 Call this at the start of every operation
func (b *BankingSystem) processPending(timestamp int) {
	var due []*Payment
	for _, p := range b.payments {
		if !p.canceled && !p.executed && p.executeAt <= timestamp {
			due = append(due, p)
		}
	}
	// Execute by due time, then in creation order (a stable sort keeps it).
	// Out of order, a payment could be refused for a balance spent later, and
	// the history would no longer be ordered by timestamp.
	sort.SliceStable(due, func(i, j int) bool { return due[i].executeAt < due[j].executeAt })

	for _, p := range due {
		acc, ok := b.accounts[p.accountId]
		if !ok || acc.balance < p.amount {
			p.executed = true // skip but mark done
			continue
		}
		acc.balance -= p.amount
		acc.outgoing += p.amount
		acc.recordSnapshot(p.executeAt) // level 4
		p.executed = true
	}
}

// level 4 helper — call after every balance change
func (a *Account) recordSnapshot(timestamp int) {
	a.history = append(a.history, BalanceSnapshot{timestamp: timestamp, balance: a.balance})
}

func (b *BankingSystem) CreateAccount(timestamp int, accountId string) bool {
	if _, exists := b.accounts[accountId]; exists {
		return false
	}
	acc := &Account{id: accountId, balance: 0}
	acc.recordSnapshot(timestamp) // level 4
	b.accounts[accountId] = acc
	return true
}

func (b *BankingSystem) Deposit(timestamp int, accountId string, amount int) *int {
	b.processPending(timestamp) // level 3

	acc, ok := b.accounts[accountId]
	if !ok {
		return nil
	}
	acc.balance += amount
	acc.recordSnapshot(timestamp) // level 4
	balance := acc.balance        // a copy, so later operations can't change it
	return &balance
}

func (b *BankingSystem) Transfer(timestamp int, sourceId, targetId string, amount int) *int {
	b.processPending(timestamp) // level 3

	if sourceId == targetId {
		return nil
	}
	source, ok := b.accounts[sourceId]
	if !ok {
		return nil
	}
	target, ok := b.accounts[targetId]
	if !ok {
		return nil
	}
	if source.balance < amount {
		return nil
	}
	source.balance -= amount
	source.outgoing += amount        // level 2
	source.recordSnapshot(timestamp) // level 4

	target.balance += amount
	target.recordSnapshot(timestamp) // level 4
	balance := source.balance
	return &balance
}

// level 2
func (b *BankingSystem) TopSpenders(timestamp int, n int) []string {
	b.processPending(timestamp) // level 3

	accounts := make([]*Account, 0, len(b.accounts))
	for _, acc := range b.accounts {
		accounts = append(accounts, acc)
	}

	sort.Slice(accounts, func(i, j int) bool {
		if accounts[i].outgoing != accounts[j].outgoing {
			return accounts[i].outgoing > accounts[j].outgoing // desc
		}
		return accounts[i].id < accounts[j].id // asc alphabetical tie-break
	})

	if n > len(accounts) {
		n = len(accounts)
	}
	result := make([]string, n)
	for i := 0; i < n; i++ {
		result[i] = accounts[i].id + "(" + strconv.Itoa(accounts[i].outgoing) + ")"
	}
	return result
}

// level 3
func (b *BankingSystem) SchedulePayment(timestamp int, accountId string, amount int, delay int) *string {
	b.processPending(timestamp)
	if _, ok := b.accounts[accountId]; !ok {
		return nil
	}
	b.paymentCounter++
	id := "payment" + strconv.Itoa(b.paymentCounter)
	p := &Payment{
		id:        id,
		accountId: accountId,
		amount:    amount,
		executeAt: timestamp + delay,
	}
	b.payments = append(b.payments, p)
	return &id
}

func (b *BankingSystem) CancelPayment(timestamp int, accountId string, paymentId string) bool {
	b.processPending(timestamp)
	for _, p := range b.payments {
		if p.id != paymentId {
			continue
		}
		if p.accountId != accountId {
			return false
		}
		if p.canceled || p.executed {
			return false
		}
		p.canceled = true
		return true
	}
	return false
}

// level 4
func (b *BankingSystem) MergeAccounts(timestamp int, accountId1, accountId2 string) bool {
	b.processPending(timestamp)
	if accountId1 == accountId2 {
		return false
	}
	acc1, ok1 := b.accounts[accountId1]
	acc2, ok2 := b.accounts[accountId2]
	if !ok1 || !ok2 {
		return false
	}

	// Merge history, then balance
	acc1.history = mergeHistories(acc1.history, acc2.history)
	acc1.balance += acc2.balance
	acc1.recordSnapshot(timestamp)

	// Merge outgoing
	acc1.outgoing += acc2.outgoing

	// Move pending payments from acc2 to acc1
	for _, p := range b.payments {
		if !p.canceled && !p.executed && p.accountId == accountId2 {
			p.accountId = accountId1
		}
	}

	delete(b.accounts, accountId2)
	return true
}

// mergeHistories adds two balance histories: at every timestamp in either one,
// the result holds the sum of both balances (0 before an account existed).
func mergeHistories(h1, h2 []BalanceSnapshot) []BalanceSnapshot {
	merged := make([]BalanceSnapshot, 0, len(h1)+len(h2))
	balance1, balance2 := 0, 0
	for i, j := 0, 0; i < len(h1) || j < len(h2); {
		var timestamp int
		if j == len(h2) || i < len(h1) && h1[i].timestamp <= h2[j].timestamp {
			timestamp, balance1 = h1[i].timestamp, h1[i].balance
			i++
		} else {
			timestamp, balance2 = h2[j].timestamp, h2[j].balance
			j++
		}
		merged = append(merged, BalanceSnapshot{timestamp: timestamp, balance: balance1 + balance2})
	}
	return merged
}

func (b *BankingSystem) GetBalance(timestamp int, accountId string, timeAt int) *int {
	b.processPending(timestamp)
	acc, ok := b.accounts[accountId]
	if !ok {
		return nil
	}

	// Find latest snapshot at or before timeAt
	var result *int
	for _, snap := range acc.history {
		if snap.timestamp <= timeAt {
			val := snap.balance
			result = &val
		}
	}
	return result
}
