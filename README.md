# Jinxxy CLI

Jinxxy CLI is a command-line tool for the [Jinxxy Creator API](https://api.creators.jinxxy.com/v1/docs).
It supports all 18 operations in [the saved schema](jinxxy-openapi-13-10-2026.json) for API version 1.2.2.

Windows and Linux are supported. macOS support is experimental and untested.

## Install

Download the [0.1.0 release](https://github.com/JotaPe/jinxxy-cli/releases/tag/v0.1.0) for Windows or Linux x86_64.
On Windows, open the MSI installer. It installs for your user account and adds `jinxxy` to `PATH`.
Open a new terminal after installation.

On Linux, install the DEB with `apt` or the RPM with `dnf`. You can also extract the tar.xz archive.
Linux release binaries require glibc and OpenSSL 3. Saved keys also need the services described below.
For macOS, build from source or use Nix. No macOS release packages are provided.

To install with Nix, enable flakes and run:

```bash
nix profile install github:JotaPe/jinxxy-cli
```

To run the tool without installing it, use `nix run github:JotaPe/jinxxy-cli -- --help`.
On macOS, the Nix package is experimental and untested.

## Build and run

Use Rust 1.88 or newer to build the tool.
On Linux, install a C compiler, `pkg-config`, and OpenSSL development headers. On Debian or Ubuntu:

```bash
sudo apt-get install build-essential pkg-config libssl-dev
```

On macOS, install the Xcode Command Line Tools before building.
Run the commands below from the project folder. Cargo installs the executable in its binary folder.
Make sure that this folder is on your `PATH`.

First, create an API key in your Jinxxy dashboard.
A scope is a permission assigned to an API key. See [API key scopes](#api-key-scopes) for examples.

```bash
cargo install --path . --locked
jinxxy --help
jinxxy auth login
jinxxy me
jinxxy products list --page 1 --limit 10
```

You can read help and test command arguments without an API key. During development, run a command with `cargo run -- <command>`.
To build without installing, run `cargo build --release --locked`.

## Use the Rust library

To call the API from another Rust project, use [`jinxxy-api`](crates/jinxxy-api/README.md).
The library uses the same client as the CLI and does not require a saved key.

## API key scopes

For read-only access, enable these scopes when you create the key in your Jinxxy dashboard:

```text
products_read
orders_read
customers_read
licenses_read
discount_codes_read
```

To create or delete activations and manage discount codes, also enable:

```text
licenses_write
discount_codes_write
```

These seven scopes cover every supported command. The `me` command works with any valid API key.

## Save your API key

Run `jinxxy auth login` and paste your key at the prompt. The prompt hides your input.
The tool saves the key in Windows Credential Manager, macOS Keychain, or Linux Secret Service.
Later commands read this key automatically, from any project folder.

On Linux, saved keys require an unlocked Secret Service, such as GNOME Keyring, and a D-Bus session.
For servers and containers without these services, set `JINXXY_API_KEY` through your shell or automation system.

```bash
jinxxy auth login
jinxxy auth status
jinxxy me
jinxxy auth logout
```

`auth status` shows `saved`, `environment`, or `none`. It never prints the key.
`auth logout` removes the saved key. It does not revoke the API key in Jinxxy.
Login saves or replaces the local key. It does not send an API request. Run `me` to test the key with Jinxxy.

If you set `JINXXY_API_KEY`, commands use that value instead of the saved key.
To use the saved key again in Bash, run `unset JINXXY_API_KEY`.
Logout does not remove an environment variable from your shell.

For automation, `auth login --stdin` reads the key from the first line of standard input.
The normal login prompt keeps the key out of your command history.

## Commands and permissions

Each command sends one API request. A list command gets one page of results. Use `<command> --help` to read the flags for that command.

| Command | Required scope |
| --- | --- |
| `auth login`, `auth status`, `auth logout` | None. These commands work on this computer |
| `me` | Any valid API key |
| `products list`, `products get <id>` | `products_read` |
| `orders list`, `orders get <id>` | `orders_read` |
| `customers list`, `customers get <id>` | `customers_read` |
| `licenses list`, `licenses get <id>` | `licenses_read` |
| `activations list <license-id>`, `activations get <license-id> <activation-id>` | `licenses_read` |
| `activations create <license-id> --description <text>`, `activations delete <license-id> <activation-id>` | `licenses_write` |
| `discount-codes list`, `discount-codes get <id>` | `discount_codes_read` |
| `discount-codes create`, `discount-codes update <id>`, `discount-codes delete <id>` | `discount_codes_write` |

List commands accept `--page`, `--limit`, `--search-query`, `--sort-field`, and `--sort-order`. Use positive whole numbers for `--page` and `--limit`.
For `--sort-order`, use `asc` for ascending order or `desc` for descending order.

For most lists, `--sort-field` accepts `created_at` or `updated_at`. For license lists, it accepts `created_at`, `key`, or `short_key`.
License lists also accept `--key` and `--short-key` to find licenses by their keys.

An activation is an entry attached to a license. To create one, provide its license ID and a description.
The following examples find a license, create an activation, create a discount code, and remove limits from a discount code.

```bash
jinxxy licenses list --short-key 'XXXX-cd071c534191'
jinxxy activations create 123 --description 'APP:FEATURE'
jinxxy discount-codes create --name 'Summer Sale' --code SUMMER --type PERCENTAGE --amount 10 --scope STORE
jinxxy discount-codes update 123 --use-limit null --expires-at null
```

## Discount codes

To create a discount code, provide `--name`, `--code`, `--type`, `--amount`, and `--scope`.
For `--type`, use `FIXED_AMOUNT` or `PERCENTAGE`. For `--scope`, use `STORE` or `PRODUCT`.

The amount must be a positive whole number. For `FIXED_AMOUNT`, the amount is in cents. For `PERCENTAGE`, the amount is in percentage points.

You can also provide these flags:

- If the scope is `PRODUCT`, use `--product-ids <ids...>` to list product IDs.
- Use `--use-limit <number|null>` to set the maximum number of uses.
- Use `--expires-at <timestamp|null>` to set the expiration date and time.

A timestamp is a date and time written together. Use RFC 3339 format, such as `2026-12-31T23:59:59Z`.
Use `null` for an unlimited use count or no expiration date.

To update a discount code, provide at least one field. The tool sends only the fields that you provide.
To remove a use limit or expiration date, set its flag to `null`.

## Output and errors

Commands print compact JSON to standard output. Use `--pretty-print` or `--pp` to add indentation and line breaks.
Pretty output uses colors in a terminal. Use `--color never` to disable colors.

```bash
jinxxy me
jinxxy me --pp
jinxxy products list --limit 10 --pp
```

JSON5 is also available with `--output json5`.

Use `--output cbor` for binary output without a trailing newline.

Errors go to standard error. The exit code is `0` for success or help.
API or configuration errors use `1`. Invalid arguments use `2`.
API errors include the HTTP status, request ID, and available headers for retry timing.
Requests time out after 30 seconds. The tool does not follow redirects or retry requests automatically.
The included API schema states a limit of 120 requests per minute for each API key.

## Agent skill

The [jinxxy-cli skill](skills/jinxxy-cli/SKILL.md) teaches agents how to use this tool.
It supports Claude Code, Codex, and other agents that load the [Agent Skills format](https://agentskills.io/specification).
Install the CLI where the agent runs. Copy `skills/jinxxy-cli` to the agent's skill folder:

| Agent | Project folder | Personal folder | Invocation |
| --- | --- | --- | --- |
| [Claude Code](https://code.claude.com/docs/en/skills) | `.claude/skills/jinxxy-cli` | `~/.claude/skills/jinxxy-cli` | `/jinxxy-cli` |
| [Codex](https://developers.openai.com/codex/skills) | `.agents/skills/jinxxy-cli` | `~/.agents/skills/jinxxy-cli` | `$jinxxy-cli` |

Choose one folder. For other agents, use their documented skill folder and invocation syntax.
The optional `agents/openai.yaml` file provides Codex metadata. Other agents use `SKILL.md`.

## Build checks and tests

Run the commands below from the project folder. They test the source format, report compiler warnings, and run the tests.
The tests use local HTTP responses. They also run the executable to test help and key status output.
The credential-store test uses a separate entry. It does not change your saved key.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

On Linux and macOS, the credential-store test is skipped by default because it requires an unlocked credential store.
To include it from a session with an unlocked store, run:

```bash
cargo test --locked --test auth -- --include-ignored
```

The tests cover every operation in `jinxxy-openapi-13-10-2026.json`. They test URL text encoding, JSON request data, omitted fields, explicit `null` values, argument rules, and API errors.
They also test output formats, colors, text escaping, numeric values, and CBOR bytes.
The tests do not send live requests to Jinxxy.

The original schema came from [Jinxxy's published schema](https://api.creators.jinxxy.com/v1/openapi.json) on 2026-10-13 UTC.
This copy uses plain English for descriptions and summaries. Its API paths, fields, examples, and rules remain the same.

## Build release packages

Use current stable Rust on Windows or Linux x86_64. Run all commands from the project folder.
On Linux, install the build dependencies listed above, plus `dpkg-dev`, `rpm`, and `xz-utils`. Install the package tools:

```bash
cargo install cargo-deb --version 3.8.0 --locked
cargo install cargo-generate-rpm --version 0.21.1 --locked
```

On Windows, install the .NET 10 SDK, then install WiX:

```bash
dotnet tool install --tool-path .tools/wix wix --version 4.0.6 --allow-roll-forward
```

On either platform, build the packages with:

```bash
cargo dist
```

The output folder is `dist/`. Windows produces an MSI. Linux produces a DEB, an RPM, and a tar.xz archive.
macOS packaging is not supported.

The `Release` action builds and tests both platforms when you push a tag such as `v0.1.0`.
The tag must match the version in `Cargo.toml`. After both jobs pass, the action publishes the packages and SHA-256 checksums.
Run the action manually to build downloadable artifacts without publishing a release.
