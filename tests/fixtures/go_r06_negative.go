package parser

import "errors"

func parse(input string) (string, error) {
	if input == "" {
		return "", errors.New("empty input")
	}
	return input, nil
}
