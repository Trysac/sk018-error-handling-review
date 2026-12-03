package service

import "log"

func process(err error) error {
	if err != nil {
		log.Printf("operation failed: %v", err)
		return err
	}
	return nil
}
