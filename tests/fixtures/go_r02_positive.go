package storage

import "fmt"

func wrapBad(err error) error {
	return fmt.Errorf("x: %v", err)
}
