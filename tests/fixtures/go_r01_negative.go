package storage

import (
	"fmt"
	"os"
)

func cleanup(p string) error {
	if err := os.Remove(p); err != nil {
		return fmt.Errorf("remove %s: %w", p, err)
	}
	return nil
}
