package lld

import (
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"github.com/stretchr/testify/assert"
)

func Test_BookingService(t *testing.T) {
	show := &Show{
		ID:        "show1",
		Movie:     &Movie{ID: "m1", Title: "Inception", Duration: 2 * time.Hour, Genre: "Sci-Fi"},
		StartTime: time.Now(),
		TheaterID: "t1",
		ScreenID:  "s1",
	}

	t.Run("successful_booking", func(t *testing.T) {
		bs := NewBookingService()
		seats := []*Seat{{Row: 1, Col: 1}, {Row: 1, Col: 2}}

		booking, err := bs.BookSeats(show, seats, "user1")
		assert.NoError(t, err)
		assert.NotNil(t, booking)
		assert.Equal(t, "show1", booking.ShowID)
		assert.Equal(t, "user1", booking.UserID)
		assert.Equal(t, "Confirmed", booking.Status)
		assert.True(t, bs.IsBooked(show, seats[0]))
		assert.True(t, bs.IsBooked(show, seats[1]))
	})

	t.Run("double_booking_returns_error", func(t *testing.T) {
		bs := NewBookingService()
		_, err := bs.BookSeats(show, []*Seat{{Row: 2, Col: 3}}, "user1")
		assert.NoError(t, err)

		_, err = bs.BookSeats(show, []*Seat{{Row: 2, Col: 3}}, "user2")
		assert.Error(t, err)
		assert.Contains(t, err.Error(), "already booked")
	})

	t.Run("partial_conflict_rejects_all", func(t *testing.T) {
		bs := NewBookingService()
		free := &Seat{Row: 3, Col: 1}
		taken := &Seat{Row: 3, Col: 2}
		_, err := bs.BookSeats(show, []*Seat{taken}, "user1")
		assert.NoError(t, err)

		_, err = bs.BookSeats(show, []*Seat{free, taken}, "user3")
		assert.Error(t, err)
		assert.False(t, bs.IsBooked(show, free)) // not marked because error returned early
	})

	t.Run("every_booking_is_kept_under_its_own_id", func(t *testing.T) {
		bs := NewBookingService()
		first, err := bs.BookSeats(show, []*Seat{{Row: 1, Col: 1}}, "user1")
		assert.NoError(t, err)
		second, err := bs.BookSeats(show, []*Seat{{Row: 1, Col: 2}}, "user2")
		assert.NoError(t, err)

		assert.NotEqual(t, first.ID, second.ID)
		assert.Same(t, first, bs.bookings[first.ID])
		assert.Same(t, second, bs.bookings[second.ID])
	})

	t.Run("same_seat_is_free_at_another_show", func(t *testing.T) {
		bs := NewBookingService()
		seat := &Seat{Row: 1, Col: 1}
		late := &Show{ID: "show2", Movie: show.Movie, TheaterID: "t1", ScreenID: "s1"}

		_, err := bs.BookSeats(show, []*Seat{seat}, "user1")
		assert.NoError(t, err)
		assert.False(t, bs.IsBooked(late, seat))
		_, err = bs.BookSeats(late, []*Seat{seat}, "user2")
		assert.NoError(t, err)
	})

	t.Run("concurrent_requests_for_one_seat_book_it_once", func(t *testing.T) {
		bs := NewBookingService()
		var wg sync.WaitGroup
		var booked atomic.Int64
		for range 50 {
			wg.Add(1)
			go func() {
				defer wg.Done()
				if _, err := bs.BookSeats(show, []*Seat{{Row: 1, Col: 1}}, "user"); err == nil {
					booked.Add(1)
				}
			}()
		}
		wg.Wait()
		assert.Equal(t, int64(1), booked.Load())
		assert.Len(t, bs.bookings, 1)
	})
}
