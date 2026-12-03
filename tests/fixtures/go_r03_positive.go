package reader

import "io"

func isDone(err error) bool {
	if err == io.EOF {
		return true
	}
	return false
}
