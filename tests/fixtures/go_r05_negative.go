package service

import "fmt"

func process(err error) error {
	if err != nil {
		return fmt.Errorf("operation failed: %w", err)
	}
	return nil
}
