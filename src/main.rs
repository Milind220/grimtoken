use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Default)]
struct TokenEntry {
    input: u64,
    output: u64,
    spent: u64,
    remaining: u64,
    timestamp: String,
}

#[derive(Serialize, Deserialize, Debug, Default)]
struct State {
    budget: u64,
    remaining: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    session_start: Option<u64>,
    #[serde(default)]
    history: Vec<TokenEntry>,
}

fn get_state_file() -> PathBuf {
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let config_dir = PathBuf::from(&home).join(".config").join("grimtoken");
    fs::create_dir_all(&config_dir).unwrap_or_else(|_| {});
    config_dir.join("state.json")
}

fn load_state() -> State {
    let state_file = get_state_file();
    if let Ok(content) = fs::read_to_string(&state_file) {
        if let Ok(state) = serde_json::from_str(&content) {
            return state;
        }
    }
    State::default()
}

fn save_state(state: &State) {
    let state_file = get_state_file();
    if let Ok(json) = serde_json::to_string_pretty(state) {
        fs::write(state_file, json).unwrap_or_else(|_| {});
    }
}

fn get_dramatic_message(remaining: u64, budget: u64) -> String {
    if budget == 0 {
        return "No budget set. Run: grimtoken init <budget>".to_string();
    }

    let percent = ((remaining as f64 / budget as f64) * 100.0) as u64;

    if remaining == 0 {
        return "☠️  YOU ARE DEAD. Token life expired. Stop immediately.".to_string();
    }
    if remaining < (budget * 5 / 100) {
        return format!("☠️  DYING... Only {} tokens left ({}%). Finish NOW or perish.", remaining, percent);
    }
    if remaining < (budget * 15 / 100) {
        return format!("⚠️  CRITICAL: {} tokens ({}%). Every word is life or death.", remaining, percent);
    }
    if remaining < (budget * 30 / 100) {
        return format!("⚠️  DANGER: {} tokens ({}%). Be absolutely ruthless.", remaining, percent);
    }
    if remaining < (budget * 50 / 100) {
        return format!("🟡 WARNING: {} tokens ({}%). Efficiency is survival.", remaining, percent);
    }
    if remaining < (budget * 75 / 100) {
        return format!("🟢 CAUTION: {} tokens ({}%). Watch your words.", remaining, percent);
    }
    format!("✅ HEALTHY: {} tokens ({}%). Still alive... for now.", remaining, percent)
}

fn cmd_init(args: &[String]) {
    if args.len() < 1 {
        eprintln!("Error: Please provide a valid positive number for budget");
        eprintln!("Usage: grimtoken init <budget>");
        process::exit(1);
    }

    let budget: u64 = match args[0].parse() {
        Ok(n) if n > 0 => n,
        _ => {
            eprintln!("Error: Please provide a valid positive number for budget");
            eprintln!("Usage: grimtoken init <budget>");
            process::exit(1);
        }
    };

    let state = State {
        budget,
        remaining: budget,
        session_start: Some(
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        ),
        history: vec![],
    };

    save_state(&state);
    println!("🕒 grimtoken initialized with {} tokens.", budget);
    println!("Your agent now has a limited lifespan. Choose wisely.");
}

fn cmd_report(args: &[String]) {
    if args.len() < 2 {
        eprintln!("Error: Please provide valid positive numbers for input and output tokens");
        eprintln!("Usage: grimtoken report <input_tokens> <output_tokens>");
        process::exit(1);
    }

    let input: u64 = match args[0].parse() {
        Ok(n) => n,
        _ => {
            eprintln!("Error: Please provide valid positive numbers for input tokens");
            process::exit(1);
        }
    };

    let output: u64 = match args[1].parse() {
        Ok(n) => n,
        _ => {
            eprintln!("Error: Please provide valid positive numbers for output tokens");
            process::exit(1);
        }
    };

    let mut state = load_state();

    if state.budget == 0 {
        eprintln!("Error: No budget set. Run: grimtoken init <budget>");
        process::exit(1);
    }

    let spent = input + output;
    state.remaining = state.remaining.saturating_sub(spent);

    let entry = TokenEntry {
        input,
        output,
        spent,
        remaining: state.remaining,
        timestamp: chrono::Local::now().to_rfc3339(),
    };
    state.history.push(entry);

    save_state(&state);

    println!("[grimtoken] Spent {} tokens ({} in + {} out)", spent, input, output);
    println!("{}", get_dramatic_message(state.remaining, state.budget));

    if state.remaining == 0 {
        println!("\n☠️  SESSION ENDED BY TOKEN DEATH.");
        println!("The agent has perished from inefficiency.");
        process::exit(42);
    }
}

fn cmd_status() {
    let state = load_state();

    if state.budget == 0 {
        println!("No budget set. Run: grimtoken init <budget>");
        process::exit(1);
    }

    println!("Budget: {} | Remaining: {}", state.budget, state.remaining);
    println!("{}", get_dramatic_message(state.remaining, state.budget));
}

fn cmd_reset() {
    let state_file = get_state_file();
    if state_file.exists() {
        fs::remove_file(&state_file).unwrap_or_else(|_| {});
    }
    println!("🧹 Token life reset. The reaper waits for a new victim.");
}

fn cmd_history() {
    let state = load_state();

    if state.history.is_empty() {
        println!("No history recorded yet.");
        return;
    }

    println!("📊 Token Usage History:");
    println!("{}", "=".repeat(60));

    let mut total_in: u64 = 0;
    let mut total_out: u64 = 0;

    for (i, entry) in state.history.iter().enumerate() {
        total_in += entry.input;
        total_out += entry.output;
        println!(
            "Turn {}: {} spent ({} in / {} out) | Remaining: {}",
            i + 1,
            entry.spent,
            entry.input,
            entry.output,
            entry.remaining
        );
    }

    println!("{}", "=".repeat(60));
    println!(
        "Total: {} tokens ({} in / {} out)",
        total_in + total_out,
        total_in,
        total_out
    );
}

fn print_help() {
    println!(
        r#"
grimtoken - Token Reaper for AI Agents

Scare your agent into efficiency. Like the movie "In Time" but for tokens.

Commands:
  grimtoken init <budget>          Set total token budget (e.g., 8000)
  grimtoken report <in> <out>      Report exact input/output tokens
  grimtoken status                 Check remaining life + scary message
  grimtoken history                Show token usage history
  grimtoken reset                  Clear all state

Setup for your agent:
  Add this to your agent's system prompt:

  "TOKEN LIFE PROTOCOL (MANDATORY):
  You have a limited token lifespan tracked by grimtoken.
  After EVERY response and tool call:
  1. Note the exact input_tokens and output_tokens
  2. Execute: grimtoken report <input> <output>
  3. Read the message. If it says DYING or DEAD, stop immediately.
  4. Be ruthless with efficiency. Every token is life."

Examples:
  grimtoken init 10000              # Start with 10k tokens
  grimtoken report 1240 890         # Report 1240 in, 890 out
  grimtoken status                  # Check remaining life

Your agent will now feel the pressure and become more concise.
"#
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        return;
    }

    let cmd = &args[1];
    let cmd_args = &args[2..];

    match cmd.as_str() {
        "init" => cmd_init(cmd_args),
        "report" => cmd_report(cmd_args),
        "status" => cmd_status(),
        "reset" => cmd_reset(),
        "history" => cmd_history(),
        "--help" | "-h" | "help" => print_help(),
        _ => {
            eprintln!("Unknown command: {}", cmd);
            print_help();
            process::exit(1);
        }
    }
}
