package lld

import (
	"sync"
	"time"
)

/**
 * Design Rate Limiter
 */

/**
 * Fixed Window Counter – count requests in each time window
 * (simple, but unfair at window boundaries).
 */

type FixedWindowLimiter struct {
	limit     int
	window    time.Duration
	count     int
	windowEnd time.Time
	mu        sync.Mutex
}

func NewFixedWindowLimiter(limit int, window time.Duration) *FixedWindowLimiter {
	return &FixedWindowLimiter{
		limit:     limit,
		window:    window,
		windowEnd: time.Now().Add(window),
	}
}

func (l *FixedWindowLimiter) Allow() bool {
	l.mu.Lock()
	defer l.mu.Unlock()

	now := time.Now()
	if now.After(l.windowEnd) {
		l.count = 0
		l.windowEnd = now.Add(l.window)
	}

	if l.count < l.limit {
		l.count++
		return true
	}
	return false
}

/**
 * Token Bucket / Leaky Bucket – smoother,
 * commonly used in production.
 */
type TokenBucket struct {
	capacity       int
	tokens         float64 // keeps the part of a token earned since the last whole one
	refillRate     int     // tokens per second
	lastRefilledAt time.Time
	mu             sync.Mutex
}

func NewTokenBucket(capacity, refillRate int) *TokenBucket {
	return &TokenBucket{
		capacity:       capacity,
		tokens:         float64(capacity),
		refillRate:     refillRate,
		lastRefilledAt: time.Now(),
	}
}

func (tb *TokenBucket) Allow() bool {
	tb.mu.Lock()
	defer tb.mu.Unlock()

	now := time.Now()
	refill := now.Sub(tb.lastRefilledAt).Seconds() * float64(tb.refillRate)
	tb.tokens = min(float64(tb.capacity), tb.tokens+refill)
	tb.lastRefilledAt = now

	if tb.tokens >= 1 {
		tb.tokens--
		return true
	}
	return false
}
