#!/bin/sh
# Lite POSIX scanner for SK018-R01, SK018-R03, SK018-R07, and SK018-R12.
set -eu

if [ "$#" -eq 0 ]; then
    echo "usage: scan.sh <path...>" >&2
    exit 2
fi

found=0

scan_one_file() {
    file="$1"
    case "$file" in
        *.go)
            awk -v file="$file" '
            {
                line = $0
                sub(/\/\/.*/, "", line)
                if (line ~ /^[[:space:]]*_[[:space:]]*=[[:space:]]*[A-Za-z0-9_.]+\(.*\)/) {
                    printf "%s:%d: SK018-R01 Error return value discarded with blank identifier `_`.\n", file, NR
                }
                if (line ~ /err[[:space:]]*(==|!=)[[:space:]]*[A-Za-z0-9_.]+/ && line !~ /err[[:space:]]*(==|!=)[[:space:]]*nil/) {
                    printf "%s:%d: SK018-R03 Direct comparison `err == ErrX` instead of `errors.Is`.\n", file, NR
                }
            }' "$file"
            ;;
        *.rs)
            case "$file" in
                tests/*|*/tests/*|*_test.rs) return 0 ;;
            esac
            awk -v file="$file" '
            BEGIN { in_test = 0 }
            /^[[:space:]]*#\[cfg\(test\)\]/ { in_test = 1 }
            {
                line = $0
                sub(/\/\/.*/, "", line)
                if (in_test == 0 && (line ~ /\.unwrap\(\)/ || line ~ /\.expect\(/)) {
                    printf "%s:%d: SK018-R07 `unwrap` or `expect` used outside test code.\n", file, NR
                }
            }' "$file"
            ;;
        *.kt)
            awk -v file="$file" '
            {
                line = $0
                sub(/\/\/.*/, "", line)
                if (line ~ /catch[[:space:]]*\([^)]*\)[[:space:]]*\{[[:space:]]*\}/) {
                    printf "%s:%d: SK018-R12 Empty `catch` block swallows exception.\n", file, NR
                }
            }' "$file"
            ;;
    esac
}

for target in "$@"; do
    if [ ! -e "$target" ]; then
        echo "error: path does not exist: $target" >&2
        exit 2
    fi
    if [ -d "$target" ]; then
        list=$(find "$target" -type f \( -name '*.go' -o -name '*.rs' -o -name '*.kt' \) | sort)
        for item in $list; do
            out=$(scan_one_file "$item")
            if [ -n "$out" ]; then
                printf "%s\n" "$out"
                found=1
            fi
        done
    else
        out=$(scan_one_file "$target")
        if [ -n "$out" ]; then
            printf "%s\n" "$out"
            found=1
        fi
    fi
done

if [ "$found" -ne 0 ]; then
    exit 1
fi
exit 0
