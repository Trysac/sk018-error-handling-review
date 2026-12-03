# Security Model

## Threat Model

`error-handling-review` analyzes untrusted source trees locally. The tool is designed to prevent resource exhaustion and output injection.

## Defended

- **Arbitrary Code Execution**: The tool strictly parses source files as text; it never invokes compilers, macros, or external build processes.
- **Resource Exhaustion**: Protection against oversized files or deep directory traversal using hard limits:
  - `MAX_SOURCE_BYTES` = 2 MiB per file.
  - `MAX_DIRECTORY_DEPTH` = 32.
  - `MAX_SCANNED_FILES` = 4096.
- **Output Injection**: All findings, file paths, and snippets are escaped for JSON or Markdown rendering to prevent injection attacks.

## Not defended

- **Malicious Source Content**: The tool does not perform malware analysis; it assumes the file content is benign code to be reviewed.
- **Symbolic Link Loops**: While directory depth is limited, symlink-based infinite recursion in filesystems is not explicitly resolved beyond the depth limit.
