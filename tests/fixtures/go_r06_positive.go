package parser

func mustParse(input string) string {
	if input == "" {
		panic("empty input in library")
	}
	return input
}
