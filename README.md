# Jinxxy CLI

Jinxxy CLI is a command-line tool that you run in a terminal. It uses the [Jinxxy Creator HTTP API](https://api.creators.jinxxy.com/v1/docs).
An API is an interface that lets programs send requests. This tool supports all 18 operations in [openapi.json](openapi.json), which describes API version 1.2.2.

The tool requires Rust 1.88 or newer. It uses Clap to read command arguments and Reqwest to send HTTP requests.
Serde and serde_json read and write JSON, a text format for structured data. serde_urlencoded prepares URL query text. Chrono reads dates and times.
Rust structures and enums represent command arguments and request data. The tool prints API responses as JSON without changes to their fields.

## Build and run

Run the commands below in PowerShell from the project folder. First, create an API key in your Jinxxy dashboard.
A scope is a permission assigned to an API key. Select the scopes that your commands require from the command table below.
Replace `your-api-key` with your key before you set `JINXXY_API_KEY`. The tool sends the key in the `x-api-key` HTTP header.

```powershell
cargo build --release --locked
$env:JINXXY_API_KEY = 'your-api-key'
.\target\release\jinxxy.exe --help
.\target\release\jinxxy.exe me
.\target\release\jinxxy.exe products list --page 1 --limit 10
```

You can read help and test command arguments without an API key. During development, run a command with `cargo run -- <command>`.
To install the tool, run `cargo install --path . --locked`. Cargo installs the executable in its binary folder.
If that folder is on your `PATH`, run the tool as `jinxxy`.

## Commands and permissions

Each command sends one API request. A list command gets one page of results. Use `<command> --help` to read the flags for that command.

| Command | Required scope |
| --- | --- |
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

On success, the tool prints JSON with indentation to standard output. Standard output is the stream that commands use for results.
You can pass this output to another command through a pipe. The tool sends errors to standard error, a separate stream for error messages.

The exit code tells the calling program how the command ended:

- `0` means success or help output.
- `1` means an API or configuration error.
- `2` means invalid command arguments.

API errors include the HTTP status, request ID, and available headers for retry timing. A request ID identifies a request for support and logs.
Requests time out after 30 seconds. The tool does not follow redirects or retry requests automatically.
The included API schema states a limit of 120 requests per minute for each API key.

## Build checks and tests

Run the commands below from the project folder. They test the source format, report compiler warnings, and run the tests.
The tests use local HTTP responses from httpmock. They also run the executable to test help output and errors for a missing API key.

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

The tests cover every operation in `openapi.json`. They test URL text encoding, JSON request data, omitted fields, explicit `null` values, argument rules, and API errors.
The tests do not send live requests to Jinxxy.

The original schema came from [Jinxxy's published schema](https://api.creators.jinxxy.com/v1/openapi.json) on 2026-10-13 UTC.
This copy uses plain English for descriptions and summaries. Its API paths, fields, examples, and rules remain the same.
`src/cli.rs` defines the commands. `src/api.rs` sends HTTP requests and reads responses.
