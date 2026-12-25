package lld

import (
	"fmt"
	"sync"
	"time"
)

/**
 * Design Movie Ticket Booking System
 */

type Movie struct {
	ID       string
	Title    string
	Duration time.Duration
	Genre    string
}

type Show struct {
	ID        string
	Movie     *Movie
	StartTime time.Time
	TheaterID string
	ScreenID  string
}

// Seat is a place in a screen. It holds no booked flag: the same seat is sold
// again for every show, so BookingService tracks what is booked per show.
type Seat struct {
	Row int
	Col int
}

type Screen struct {
	ID    string
	Seats [][]*Seat
}

type Theater struct {
	ID      string
	Name    string
	Screens map[string]*Screen
}

type Booking struct {
	ID        string
	ShowID    string
	Seats     []*Seat
	UserID    string
	Status    string // Pending, Confirmed, Cancelled
	CreatedAt time.Time
}

// showSeat is one seat at one show, the unit that can be booked once.
type showSeat struct {
	showID   string
	row, col int
}

type BookingService struct {
	mu       sync.Mutex
	bookings map[string]*Booking
	booked   map[showSeat]string // booking ID
	lastID   int
}

func NewBookingService() *BookingService {
	return &BookingService{
		bookings: map[string]*Booking{},
		booked:   map[showSeat]string{},
	}
}

// IsBooked reports whether seat is taken at show.
func (bs *BookingService) IsBooked(show *Show, seat *Seat) bool {
	bs.mu.Lock()
	defer bs.mu.Unlock()

	_, taken := bs.booked[showSeat{show.ID, seat.Row, seat.Col}]
	return taken
}

func (bs *BookingService) BookSeats(show *Show, seats []*Seat, userID string) (*Booking, error) {
	bs.mu.Lock()
	defer bs.mu.Unlock()

	// check availability
	for _, seat := range seats {
		if _, taken := bs.booked[showSeat{show.ID, seat.Row, seat.Col}]; taken {
			return nil, fmt.Errorf("seat already booked")
		}
	}

	bs.lastID++
	id := fmt.Sprintf("booking-%d", bs.lastID)

	// mark seats
	for _, seat := range seats {
		bs.booked[showSeat{show.ID, seat.Row, seat.Col}] = id
	}

	booking := &Booking{
		ID:        id,
		ShowID:    show.ID,
		Seats:     seats,
		UserID:    userID,
		Status:    "Confirmed",
		CreatedAt: time.Now(),
	}
	bs.bookings[booking.ID] = booking

	return booking, nil
}
