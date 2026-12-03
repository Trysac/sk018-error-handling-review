package storage

import "os"

func cleanup(p string) {
	_ = os.Remove(p)
}
