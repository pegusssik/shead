# shead

Fast concurrent CLI scanner for HTTP security headers written in Rust (`tokio` + `reqwest`).

## Checked Headers

- `Strict-Transport-Security` (HSTS)
- `Content-Security-Policy` (CSP)
- `X-Frame-Options`
- `X-Content-Type-Options`
- `Referrer-Policy`

## Installation

```bash
git clone https://github.com
cd shead
cargo build --release
```

## Usage

Scan a single URL:
```bash
shead claude.ai
```

Scan a batch list of URLs from a file (one per line):
```bash
shead -f urls.txt
```

Output results as formatted JSON with a custom timeout (in seconds):
```bash
shead -f urls.txt -j -t 3
```

## CLI Options

| Flag | Description | Default |
| :--- | :--- | :--- |
| `<URL>` | Target URL to scan (mutually exclusive with `--file`) | — |
| `-f, --file <FILE>` | Path to a file containing target URLs | — |
| `-t, --timeout <TIMEOUT>` | Request timeout in seconds | `5` |
| `-j, --json` | Output scan report in JSON format | `false` |
| `-h, --help` | Print help information | — |
| `-V, --version` | Print version information | — |

