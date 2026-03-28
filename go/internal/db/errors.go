package db

import (
	"errors"
)

var (
	// ErrNotFound is returned when a record is not found
	ErrNotFound = errors.New("record not found")

	// ErrMultipleRows is returned when multiple rows are found but only one was expected
	ErrMultipleRows = errors.New("multiple rows returned")

	// ErrInvalidID is returned when an invalid ID is provided
	ErrInvalidID = errors.New("invalid id")

	// ErrDuplicateEntry is returned when attempting to insert a duplicate entry
	ErrDuplicateEntry = errors.New("duplicate entry")

	// ErrConstraintViolation is returned on constraint violations
	ErrConstraintViolation = errors.New("constraint violation")
)

// IsNotFound checks if an error is ErrNotFound
func IsNotFound(err error) bool {
	return errors.Is(err, ErrNotFound)
}
