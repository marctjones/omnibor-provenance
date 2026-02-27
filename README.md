# omnibor-provenance

Software Heritage provenance verification for source files.

**Status:** 🚧 Under development - extracted from ebomf v0.2.0

## Overview

`omnibor-provenance` checks if source files match known open source versions using the [Software Heritage](https://www.softwareheritage.org/) archive. It can detect exact matches and modified files using fuzzy matching. This tool was extracted from [ebomf](https://github.com/marctjones/ebomf) v0.2.0 as part of a simplification effort.

## Current Status

This repository is being actively developed. For now, please use ebomf v0.2.0-full for provenance checking:

```bash
cargo install --git https://github.com/marctjones/ebomf --tag v0.2.0-full
```

## Planned Features

Once complete, omnibor-provenance will provide:

### Origin Checking
```bash
# Check a single file
omnibor-provenance origin-check ./src/main.c

# Check directory recursively
omnibor-provenance origin-check ./src/ --summary-only

# JSON output for CI/CD
omnibor-provenance origin-check ./src/ --json
```

### Fuzzy Matching
```bash
# Enable fuzzy matching for modified files
omnibor-provenance origin-check modified_file.c --fuzzy

# Adjust similarity threshold (0.0-1.0)
omnibor-provenance origin-check modified_file.c --similarity-threshold 0.7

# Show unified diff of changes
omnibor-provenance origin-check modified_file.c --diff
```

### Software Heritage API
```bash
# Direct SWH query
omnibor-provenance swh <git-sha1-hash>

# Use live API (rate limited)
omnibor-provenance origin-check ./src/ --live
```

## How It Works

1. Compute SHA-1 git hash of the target file
2. Query Software Heritage archive for exact match
3. If no exact match → fuzzy search for similar files
4. Filter candidates by filename and size
5. Compute line-based similarity (LCS algorithm)
6. Return best match with modification details

## Output Format

```json
{
  "status": "modified",
  "similarity": 0.92,
  "closest_version": "1.0.1g",
  "provenance": {
    "origin": "https://github.com/openssl/openssl",
    "version": "1.0.1g",
    "path": "ssl/t1_lib.c"
  },
  "modifications": {
    "lines_added": 3,
    "lines_removed": 8
  }
}
```

## Performance

- **Exact match**: ~5 microseconds (O(1) hash lookup)
- **Fuzzy match**: ~100ms-10s depending on candidates
  - Filename filtering reduces search space
  - 1000-100,000× faster than naive fuzzy hashing

## Extraction Progress

- [ ] Extract Software Heritage API client
- [ ] Extract fuzzy matching logic
- [ ] Extract origin checking logic
- [ ] Create standalone CLI
- [ ] Add tests
- [ ] Documentation
- [ ] Release v0.1.0

## Development

```bash
git clone https://github.com/marctjones/omnibor-provenance.git
cd omnibor-provenance
cargo build
cargo test
```

## Relationship to ebomf

- **ebomf** (v0.3.0+): eBPF build tracing, generates file hashes
- **omnibor-provenance** (this project): Verifies file origins via Software Heritage
- **omnibor-vuln**: Vulnerability detection

## License

Apache-2.0 (same as ebomf)

## Credits

Code extracted from [ebomf](https://github.com/marctjones/ebomf) by Marc Jones.
