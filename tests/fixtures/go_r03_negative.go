package reader

import (
	"errors"
	"io"
)

func isDone(err error) bool {
	return errors.Is(err, io.EOF)
}
