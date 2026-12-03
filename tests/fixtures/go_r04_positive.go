package netclient

type PathError struct{ Path string }

func (e *PathError) Error() string { return e.Path }

func extractPath(err error) string {
	if pe, ok := err.(*PathError); ok {
		return pe.Path
	}
	return ""
}
