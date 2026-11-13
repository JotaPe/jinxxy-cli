# Jinxxy CLI

Jinxxy CLI is a command-line tool that you run in a terminal. It uses the [Jinxxy Creator HTTP API](https://api.creators.jinxxy.com/v1/docs).
An API is an interface that lets programs send requests. This tool supports all 18 operations in [the saved schema](jinxxy-openapi-13-10-2026.json), which describes API version 1.2.2.

The tool requires Rust 1.88 or newer. It uses Clap to read command arguments and ureq to send HTTP requests.
Serde and serde_json read and write JSON, a text format for structured data. serde_urlencoded prepares URL query text. Chrono reads dates and times.
Rust structures and enums represent command arguments and request data. The tool prints API responses as JSON, JSON5, or CBOR without changes to their fields.
The json5 and ciborium libraries write JSON5 and CBOR output. The json-five tokenizer removes spacing from compact JSON5.
The giallo library adds syntax colors to pretty JSON and JSON5 in the terminal.

## Build and run

Run the commands below in PowerShell from the project folder. First, create an API key in your Jinxxy dashboard.
A scope is a permission assigned to an API key. Select the scopes that your commands require from the command table below.
The tool sends the key in the `x-api-key` HTTP header.

```powershell
cargo build --release --locked
.\target\release\jinxxy.exe --help
.\target\release\jinxxy.exe auth login
.\target\release\jinxxy.exe me
.\target\release\jinxxy.exe products list --page 1 --limit 10
```

You can read help and test command arguments without an API key. During development, run a command with `cargo run -- <command>`.
To install the tool, run `cargo install --path . --locked`. Cargo installs the executable in its binary folder.
If that folder is on your `PATH`, run the tool as `jinxxy`.

## Save your API key

Run `jinxxy auth login` and paste your key at the prompt. The prompt hides your input.
The tool saves the key in Windows Credential Manager. Later commands read this key automatically, from any project folder.
On macOS, the keyring library uses Keychain. On Linux, it uses Secret Service.

```powershell
.\target\release\jinxxy.exe auth login
.\target\release\jinxxy.exe auth status
.\target\release\jinxxy.exe me
.\target\release\jinxxy.exe auth logout
```

`auth status` shows `saved`, `environment`, or `none`. It never prints the key.
`auth logout` removes the saved key. It does not revoke the API key in Jinxxy.
Login saves or replaces the local key. It does not send an API request. Run `me` to test the key with Jinxxy.

If you set `JINXXY_API_KEY`, commands use that value instead of the saved key.
To use the saved key again in PowerShell, run `Remove-Item Env:JINXXY_API_KEY`.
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

```powershell
.\target\release\jinxxy.exe licenses list --short-key 'XXXX-cd071c534191'
.\target\release\jinxxy.exe activations create 123 --description 'APP:FEATURE'
.\target\release\jinxxy.exe discount-codes create --name 'Summer Sale' --code SUMMER --type PERCENTAGE --amount 10 --scope STORE
.\target\release\jinxxy.exe discount-codes update 123 --use-limit null --expires-at null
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

On success, the tool prints compact JSON to standard output. Standard output is the stream that commands use for results.
Use `--output json`, `--output json5`, or `--output cbor` to choose the format. These flags work before or after a command.
JSON and JSON5 output is compact by default. Use `--pretty-print` or `--pp` to add indentation and line breaks.
With `--pp`, JSON and JSON5 use syntax colors when standard output is a terminal. Pipes and redirected files stay plain by default.
Use `--color auto`, `--color always`, or `--color never` to control colors. This global flag works before or after a command.
Set `NO_COLOR` to a nonempty value to disable automatic colors. The explicit `--color always` flag overrides it.
Colors apply only with `--pretty-print` or `--pp`. Compact output stays plain, including with `--color always`.
JSON5 is a text format that allows unquoted field names and trailing commas.
CBOR is a binary format for structured data. Its output contains raw bytes with no trailing newline.
The `--pretty-print` and `--pp` flags have no effect on CBOR output.

```powershell
.\target\release\jinxxy.exe me --pretty-print
.\target\release\jinxxy.exe products list --limit 10 --pp
.\target\release\jinxxy.exe me --pp --color never
.\target\release\jinxxy.exe me --output json5
.\target\release\jinxxy.exe me --output json5 --pp
.\target\release\jinxxy.exe me --output json5 --color never
```

You can pass this output to another command through a pipe. The tool sends errors to standard error, a separate stream for error messages.
For CBOR, use a shell or consumer that preserves binary output.
[PowerShell 7.4 or newer preserves bytes](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_redirection#redirecting-output-from-native-commands) with this redirection:

```powershell
.\target\release\jinxxy.exe me --output cbor > me.cbor
```

The exit code tells the calling program how the command ended:

- `0` means success or help output.
- `1` means an API or configuration error.
- `2` means invalid command arguments.

API errors include the HTTP status, request ID, and available headers for retry timing. A request ID identifies a request for support and logs.
Requests time out after 30 seconds. The tool does not follow redirects or retry requests automatically.
The included API schema states a limit of 120 requests per minute for each API key.

## Agent skill

The [jinxxy-cli skill](skills/jinxxy-cli/SKILL.md) teaches agents how to use this tool.
It covers saved keys, command selection, pagination, and errors.
Use `$jinxxy-cli` to select the installed skill in Codex.

## Build checks and tests

Run the commands below from the project folder. They test the source format, report compiler warnings, and run the tests.
The tests use local HTTP responses from httpmock. They also run the executable to test help and key status output.
On Windows, a separate test entry tests saved keys in Credential Manager. It does not change your saved key.

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

The tests cover every operation in `jinxxy-openapi-13-10-2026.json`. They test URL text encoding, JSON request data, omitted fields, explicit `null` values, argument rules, and API errors.
They also test output formats, colors, text escaping, numeric values, and CBOR bytes.
The tests do not send live requests to Jinxxy.

The original schema came from [Jinxxy's published schema](https://api.creators.jinxxy.com/v1/openapi.json) on 2026-10-13 UTC.
This copy uses plain English for descriptions and summaries. Its API paths, fields, examples, and rules remain the same.
`src/cli.rs` defines the commands. `src/api.rs` sends HTTP requests and reads responses.
`src/auth.rs` saves and reads the key through the keyring library.
