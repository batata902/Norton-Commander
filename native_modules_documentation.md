# Native Modules Documentation

This document describes the modules that ship with `Norton Commander`. To write your own module, see [`how_create_modules.md`](how_create_modules.md).

Every module is run through the same entry point:

```sh
cargo run -- <module_name> [arguments]
```

## Overview

| Module | Name | Location | Description | Status |
| --- | --- | --- | --- | --- |
| Mapx | `mapx` | `src/modules/mapx/` | Looks up known CVEs in the NVD, either from a target's HTTP headers or from a technology name. | Stable |
| Port Scanner | `pscan` | `src/modules/pscanner/` | Asynchronous TCP connect port scanner. | Stable |
| HTTP Fuzzer | `fuzz` | `src/modules/httpfuzzer/` | HTTP fuzzer. | In development |

---

## `mapx` – CVE lookup

Mapx identifies technologies exposed by a web server and searches the [NVD (National Vulnerability Database)](https://nvd.nist.gov/) for CVEs that match them. It can also search the NVD directly for a technology name.

### Usage

```sh
cargo run -- mapx <url>
cargo run -- mapx --search <technology>
```

### Arguments

| Argument | Description |
| --- | --- |
| `<url>` | Target URL. Include the scheme (for example `https://example.com`). |
| `--search`, `-s` `<technology>` | Searches the NVD directly. Everything after the flag is joined into a single search string, so `-s apache http server 2.4` searches for `apache http server 2.4`. |

If `--search` is used, the URL (if any) is ignored.

### How it works

**URL mode**

1. Sends a single `GET` request to the target (User-Agent `Mapx/1.0`).
2. Prints the HTTP status and protocol version.
3. Reads these response headers: `server`, `x-powered-by`, `x-generator`, `via`, `platform`, `panel`.
4. Sorts and deduplicates the header values and queries the NVD for each of the first 5 values.
5. For each query, prints up to 10 CVEs with the CVE ID, the English description and a link to its NVD page.

If none of those headers are present, Mapx prints `No technology metadata exposed.` and finishes.

**Search mode**

Skips the request to the target and queries the NVD directly with the given string (up to 10 results).

### Examples

```sh
# Discover technologies from headers and look up their CVEs
cargo run -- mapx https://example.com

# Search the NVD directly
cargo run -- mapx --search nginx 1.18.0
```

### Output

```text
[Searching NVD] nginx/1.18.0

Found 10 CVEs:

----------------------------------
CVE: CVE-XXXX-XXXXX
Description: ...
Reference: https://nvd.nist.gov/vuln/detail/CVE-XXXX-XXXXX
```

### Notes

- Searches use the NVD keyword search on the raw header value (for example `nginx/1.18.0`). Results are keyword matches, not a confirmed vulnerability assessment of the target: always verify the exact product and version.
- In URL mode, a failed NVD query is reported as a warning and the remaining values are still processed. In search mode, a failed query returns an error.
- The public NVD API is rate limited for unauthenticated requests, so repeated runs in a short time can fail.

---

## `pscan` – Port scanner

An asynchronous TCP connect scanner built on Tokio. It tries to open a TCP connection to each port and reports the ones that accept it.

### Usage

```sh
cargo run -- pscan --target <host> [--max-workers <n>] [--output <file>]
```

### Arguments

| Argument | Short | Default | Description |
| --- | --- | --- | --- |
| `--target` | `-t` | required | Host name or IPv4 address to scan. |
| `--max-workers` | `-m` | `1000` | Maximum number of simultaneous connection attempts. Must be at least `1`. |
| `--output` | `-o` | none | File where open ports are appended, one `host:port` per line. The file is created if it does not exist. |

### How it works

- Scans ports `1` to `65534` using a full TCP connect.
- Each connection attempt has a 5-second timeout.
- Concurrency is limited by a semaphore sized by `--max-workers`.
- Ports are reported as they are found, so the output order is not sorted.

### Examples

```sh
# Scan a host with the default 1000 workers
cargo run -- pscan -t 192.168.0.10

# Limit concurrency and save results to a file
cargo run -- pscan -t 192.168.0.10 -m 300 -o open_ports.txt
```

### Output

```text
[ + ] 22/tcp open
[ + ] 80/tcp open
```

With `--output`, the same results are appended to the file:

```text
192.168.0.10:22
192.168.0.10:80
```

### Notes

- The output file is opened in append mode, so repeated scans add to existing content.
- If the output file cannot be opened, or a write to it fails, the program prints an error and exits.
- Very high `--max-workers` values can exhaust file descriptors or trigger rate limiting. Lower the value if you see connection errors.
- IPv6 literals are not supported in `--target` in the current version.

---

## `fuzz` – HTTP fuzzer

> **Status: in development.** The module is registered, but it does not do anything yet.

The module lives in `src/modules/httpfuzzer/` and already has the files for its argument parsing (`args.rs`) and configuration (`config.rs`). This section will be completed when the module is implemented.

```sh
cargo run -- fuzz
```

---

## Adding your module to this document

When you contribute a new module, add a row to the [overview](#overview) table and a section with its usage, arguments, examples and notes, following the structure above.

