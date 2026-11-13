---
name: jinxxy-cli
description: "Use the Jinxxy CLI to query creator store products, orders, customers, licenses, and activations, manage discount codes, or save an API key. Use for Jinxxy Creator API tasks, not marketplace browsing or purchases."
---

# Jinxxy CLI

Use the existing `jinxxy` executable. It handles authentication, URL encoding, JSON, and HTTP errors. Do not replace it with ad hoc HTTP requests.
Use these instructions with Claude Code, Codex, or another agent that supports `SKILL.md` and shell execution.
Use the host agent's command tool. No agent-specific API or plugin is required.

## Find the tool

Prefer an installed `jinxxy` on `PATH`.
If the tool is not installed, locate its checkout from the workspace or the user-provided path.
Use the executable under `target/release`: `jinxxy` on macOS or Linux, or `jinxxy.exe` on Windows.
Use the invocation syntax for the current shell.
Examples use Bash. Quote paths and arguments that contain spaces.
If the agent runs in a container or remote session, find the executable and credentials in that environment.
Do not assume that the agent can access programs or saved keys from the user's computer.

```bash
jinxxy --help
```

If the executable is missing, run `cargo build --release --locked` from the checkout root.
If the user supplies another checkout or executable, use that location instead.
Read the relevant command's `--help` before using unfamiliar flags.

## Authentication

Use the saved API key automatically. If authentication is unclear, run `jinxxy auth status`.
It reports `saved`, `environment`, or `none`, without printing the key.

If no key is available, direct the user to run `jinxxy auth login` in their terminal.
The prompt hides input and saves the key in the operating system's credential store.
On Linux, saved keys require an unlocked Secret Service and a D-Bus session.
For a server or container without these services, use `JINXXY_API_KEY` from the agent's secret configuration.
macOS uses Keychain. Support is experimental and untested.
Do not ask for a key in chat or extract it from the store.
`auth login --stdin` is available when the user supplies a key through a secure input source.

`JINXXY_API_KEY` overrides the saved key, including when its value is empty or invalid.
If the user wants to return to the saved key, remove that variable from the current process.
`auth logout` removes only the saved key. It does not revoke the Jinxxy key or unset a shell variable.

`auth status` reports the local key source, not API validity. Use `me` to test authentication and inspect the returned `scopes`.
Do not change authentication during a data query unless setup or repair is part of the request.

## Choose a command

| Task | Command | Required scope |
| --- | --- | --- |
| Inspect API key owner and permissions | `me` | Any valid key |
| Read products | `products list`, `products get <id>` | `products_read` |
| Read orders | `orders list`, `orders get <id>` | `orders_read` |
| Read customers | `customers list`, `customers get <id>` | `customers_read` |
| Read licenses | `licenses list`, `licenses get <id>` | `licenses_read` |
| Read activations | `activations list <license-id>`, `activations get <license-id> <activation-id>` | `licenses_read` |
| Create or delete activations | `activations create <license-id> --description <text>`, `activations delete <license-id> <activation-id>` | `licenses_write` |
| Read discounts | `discount-codes list`, `discount-codes get <id>` | `discount_codes_read` |
| Create, update, or delete discounts | `discount-codes create`, `discount-codes update <id>`, `discount-codes delete <id>` | `discount_codes_write` |

Use returned IDs as strings. Get details by ID after a list or search identifies the requested record.
Use write commands within the user's authorized scope. Follow the host agent's permission rules.

## Query and read results

List commands accept `--page`, `--limit`, `--search-query`, `--sort-field`, and `--sort-order`.
Page and limit values are positive whole numbers. Sort order is `asc` or `desc`.
Most lists accept `created_at` or `updated_at` as the sort field.
License lists instead accept `created_at`, `key`, or `short_key`, plus `--key` and `--short-key` for lookup.

```bash
jinxxy products list --search-query avatar --page 1 --limit 10
```

Capture standard output and the exit code. If the command fails, read the error before parsing the output.
Parse successful output with a JSON library. Read records from `results` and the number of pages from `page_count`.
Each list command fetches one page. If the user requests all matching records, increment `--page` until complete.
Keep filters and sort order the same between pages. Report partial results if pagination stops because of an error or requested limit.

Use compact JSON for automated work. It is the default output format.
For human inspection, add `--pretty-print` or `--pp`. Add `--color never` when a plain text result is needed.
JSON5 is available with `--output json5`.
Use `--output cbor` for binary output without a trailing newline. Capture bytes through the command tool, without text conversion.
Errors go to standard error. Exit codes are `0` for success/help, `1` for API/authentication errors, and `2` for invalid arguments.

## Write operations

For an activation, provide the exact license ID and `--description`.
For a discount, required create flags are `--name`, `--code`, `--type`, `--amount`, and `--scope`.
Types are `FIXED_AMOUNT` and `PERCENTAGE`. Scopes are `STORE` and `PRODUCT`.
Amounts are positive integers: cents for fixed amounts, percentage points for percentages.
For product scope, supply the intended product IDs with `--product-ids <ids...>`.

Updates require at least one field and send only supplied fields.
Omitting `--use-limit` or `--expires-at` preserves that field. Passing `null` explicitly clears it.
Expiration timestamps use RFC 3339, such as `2026-12-31T23:59:59Z`.

For an authorized request to remove a discount's limits:

```bash
jinxxy discount-codes update 123 --use-limit null --expires-at null --pp
```

Use the API response to report the result. If the user needs the final stored state, read the record back with its `get` command.

## Failures and concrete gotchas

The CLI has no automatic retries and times out after 30 seconds.
If a write times out, read the current state before deciding whether to retry. A repeated create can create duplicate records.
For HTTP `429`, respect `retry_after` or `rate_limit_reset` in the error output. The documented limit is 120 requests per minute per key.
For `401`, inspect the key source. For `403`, compare `me.scopes` with the command's required scope.
Preserve `request_id` when reporting API failures. A failure does not mean that a list is empty.

For current command syntax, prefer the executable's help.
If a checkout is available, read its `jinxxy-openapi-13-10-2026.json` for response fields and API constraints.
Do not assume that the installed skill's folder contains the checkout. The checkout's `README.md` contains setup instructions.
