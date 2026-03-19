# mail-tm

A minimal CLI for [mail.tm](https://mail.tm) — disposable email addresses from the command line.

## Installation

Requires [Rust](https://rustup.rs).

```sh
cargo build --release
cp target/release/mail-tm ~/.local/bin/
```

## Usage

```sh
mail-tm address       # Print your address (creates one if needed)
mail-tm list          # List messages in your inbox
mail-tm read <id>     # Print a message by ID
mail-tm wait          # Block until a new message arrives, then print a summary
mail-tm delete        # Delete the account and clear local credentials
```

`list` and `read` output raw JSON from the API.

Credentials are cached using the [`dirs`](https://crates.io/crates/dirs) crate (`config_dir()`):

| OS | Path |
|----|------|
| macOS | `~/Library/Application Support/mail-tm/config.json` |
| Linux | `~/.config/mail-tm/config.json` |
| Windows | `%APPDATA%\mail-tm\config.json` |

The account persists until you run `delete`.
