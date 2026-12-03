package netclient

import "errors"

type PathError struct{ Path string }

func (e *PathError) Error() string { return e.Path }

func extractPath(err error) string {
	var pe *PathError
	if errors.As(err, &pe) {
		return pe.Path
	}
	return ""
}
