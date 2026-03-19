mod api;
mod config;

use api::Api;
use clap::{Parser, Subcommand};
use std::thread;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "mail-tm", about = "Temporary email CLI via mail.tm")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Return current address, creating an account if needed
    Address,
    /// Delete the current account and clear local credentials
    Delete,
    /// List messages in the inbox
    List,
    /// Print a message by ID
    Read { id: String },
    /// Wait for the next new message and print a summary
    Wait {
        /// Timeout in seconds (default: 60)
        #[arg(short, long, default_value_t = 60)]
        timeout: u64,
    },
}

fn random_string() -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::SystemTime;
    let mut h = DefaultHasher::new();
    SystemTime::now().hash(&mut h);
    format!("{:x}{:x}", h.finish(), h.finish().wrapping_mul(0xdead_beef))
}

fn ensure_account() -> config::Config {
    if let Some(mut cfg) = config::load() {
        let api = Api::new(Some(cfg.token.clone()));
        if api.get_account().is_ok() {
            return cfg;
        }
        // Token may have expired — try re-authenticating before giving up
        if let Ok(token_resp) = api.get_token(&cfg.address, &cfg.password) {
            cfg.token = token_resp.token;
            let api = Api::new(Some(cfg.token.clone()));
            if api.get_account().is_ok() {
                config::save(&cfg);
                return cfg;
            }
        }
        eprintln!("Cached account is no longer valid. Creating a new address...");
        config::clear();
    }

    let api = Api::new(None);

    let domains = api.get_domains().expect("failed to fetch domains");
    let domain = domains.into_iter().next().expect("no domains available");

    let username = &random_string()[..12];
    let address = format!("{username}@{}", domain.domain);
    let password = random_string();

    api.create_account(&address, &password)
        .expect("failed to create account");

    let token_resp = api
        .get_token(&address, &password)
        .expect("failed to get token");

    let cfg = config::Config {
        address,
        password,
        token: token_resp.token,
        account_id: token_resp.id,
    };
    config::save(&cfg);
    cfg
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Address => {
            let cfg = ensure_account();
            println!("{}", cfg.address);
        }

        Command::Delete => {
            let cfg = config::load().expect("no account configured");
            let api = Api::new(Some(cfg.token.clone()));
            api.delete_account(&cfg.account_id)
                .expect("failed to delete account");
            config::clear();
            println!("Account deleted.");
        }

        Command::List => {
            let cfg = ensure_account();
            let api = Api::new(Some(cfg.token));
            let messages = api.list_messages().expect("failed to fetch messages");
            println!("{}", serde_json::to_string_pretty(&messages).unwrap());
        }

        Command::Read { id } => {
            let cfg = ensure_account();
            let api = Api::new(Some(cfg.token));
            let message = api.get_message(&id).expect("failed to fetch message");
            println!("{}", serde_json::to_string_pretty(&message).unwrap());
        }

        Command::Wait { timeout } => {
            let cfg = ensure_account();
            let api = Api::new(Some(cfg.token));

            let initial: std::collections::HashSet<String> = api
                .list_messages()
                .expect("failed to fetch messages")
                .get("hydra:member")
                .and_then(|m| m.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m.get("id").and_then(|v| v.as_str()).map(String::from))
                        .collect()
                })
                .unwrap_or_default();

            eprintln!("Waiting for new message...");

            let deadline = std::time::Instant::now() + Duration::from_secs(timeout);
            let poll = Duration::from_secs(5);

            loop {
                let remaining = deadline.saturating_duration_since(std::time::Instant::now());
                if remaining.is_zero() {
                    eprintln!("Timed out waiting for a message.");
                    std::process::exit(1);
                }
                thread::sleep(poll.min(remaining));

                let messages = match api.list_messages() {
                    Ok(m) => m,
                    Err(e) => {
                        eprintln!("poll error: {e}");
                        continue;
                    }
                };

                let members = messages
                    .get("hydra:member")
                    .and_then(|m| m.as_array())
                    .cloned()
                    .unwrap_or_default();

                for msg in &members {
                    let id = msg.get("id").and_then(|v| v.as_str()).unwrap_or("");
                    if !initial.contains(id) {
                        let from = msg
                            .get("from")
                            .and_then(|f| f.get("address"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown");
                        let subject = msg
                            .get("subject")
                            .and_then(|v| v.as_str())
                            .unwrap_or("(no subject)");
                        let intro = msg
                            .get("intro")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        println!("From:    {from}");
                        println!("Subject: {subject}");
                        println!("Preview: {intro}");
                        return;
                    }
                }
            }
        }
    }
}
