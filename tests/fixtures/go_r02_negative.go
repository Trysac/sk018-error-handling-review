package storage

import "fmt"

func wrapGood(err error) error {
	return fmt.Errorf("x: %w", err)
}
