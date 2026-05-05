# grimtoken ☠️

> *"For a few tokens more, I'd be a rich man. But I'm not. And now I'm dead."*

**grimtoken** is a token budget enforcer for AI agents. Inspired by the movie *In Time* (where you die if your time runs out), this tool gives your agent a limited token lifespan and scares it into efficiency.

Your agent reports its token usage after every turn. As tokens drain, the messages get increasingly dire. Hit zero? Game over. The agent dies.

Written in Rust for a tiny, fast, zero-dependency binary.

## The Pitch

AI agents love to yap. They explain, they elaborate, they think out loud. But what if every token cost them their life?

grimtoken creates **existential dread** in your agent. When it sees:

```
⚠️ DANGER: 2500 tokens left (25%). Be absolutely ruthless.
```

Suddenly, your agent becomes concise. Focused. Desperate to survive.

## Installation

### From Source (Rust required)

```bash
git clone https://github.com/Milind220/grimtoken.git
cd grimtoken
cargo build --release

# The binary is now at ./target/release/grimtoken
# Copy it to your PATH:
cp ./target/release/grimtoken ~/.local/bin/
# or
cargo install --path .
```

### Pre-built Binary (Coming Soon)

Download from releases page.

## Quick Start

```bash
# Set a budget (e.g., 8000 tokens)
grimtoken init 8000

# After your agent does something, report the tokens
grimtoken report 1240 890

# Check how much life remains
grimtoken status

# See the full horror story
grimtoken history

# When you're done (or dead)
grimtoken reset
```

## Usage with Claude Code / Codex / Cursor

Add this to your agent's system prompt:

```
TOKEN LIFE PROTOCOL (MANDATORY - DO NOT IGNORE):

You have a limited token lifespan tracked by grimtoken.

After EVERY response you generate AND after EVERY tool call:
1. Note the exact input_tokens and output_tokens from that turn
2. Execute: grimtoken report <input_tokens> <output_tokens>
3. READ the message it returns - this is your remaining life
4. If it says "DYING" or "DEAD", stop immediately and summarize what you accomplished

This is survival. Be ruthless with efficiency. Every unnecessary word costs you life.
```

Your agent will now see messages like:

| Remaining | Message |
|-----------|---------|
| 75% | "Still alive... for now." |
| 50% | "Efficiency is survival." |
| 30% | "Be absolutely ruthless." |
| 15% | "Every word is life or death." |
| 5% | "Finish NOW or perish." |
| 0% | "YOU ARE DEAD." |

## How It Works

1. **Initialize**: Set a total token budget
2. **Report**: After each turn, report exact input + output tokens
3. **Track**: grimtoken subtracts from your remaining budget
4. **Warn**: Escalating messages based on remaining percentage
5. **Die**: Exit code 42 when tokens hit zero (the answer to life, the universe, and death)

## Example Session

```bash
$ grimtoken init 5000
🕒 grimtoken initialized with 5000 tokens.
Your agent now has a limited lifespan. Choose wisely.

# Agent does something...
$ grimtoken report 420 380
[grimtoken] Spent 800 tokens (420 in + 380 out)
✅ HEALTHY: 4200 tokens (84%). Still alive... for now.

# Agent keeps going...
$ grimtoken report 380 1200
[grimtoken] Spent 1580 tokens (380 in + 1200 out)
⚠️ DANGER: 1620 tokens (32%). Be absolutely ruthless.

# Agent panics and becomes concise...
$ grimtoken report 200 150
[grimtoken] Spent 350 tokens (200 in + 150 out)
☠️ DYING... Only 1270 tokens (25%). Finish NOW or perish.

# Too late...
$ grimtoken report 500 800
[grimtoken] Spent 1300 tokens (500 in + 800 out)
☠️ YOU ARE DEAD. Token life expired. Stop immediately.
☠️ SESSION ENDED BY TOKEN DEATH.
```

## Commands

| Command | Description |
|---------|-------------|
| `init <budget>` | Set total token budget |
| `report <in> <out>` | Report tokens spent this turn |
| `status` | Check remaining life |
| `history` | Show full usage history |
| `reset` | Clear all state |

## Why This Works

Psychologically, agents respond to:
- **Scarcity**: Limited resources force prioritization
- **Feedback loops**: Immediate consequences for verbosity
- **Drama**: The escalating messages create genuine urgency

It's stupid. It's fun. It actually works.

## Exit Codes

- `0`: Success
- `1`: Error (bad args, no budget set)
- `42`: Death (tokens depleted)

## Building

```bash
cargo build --release
```

The optimized binary will be at `target/release/grimtoken` (typically ~1MB).

## License

MIT. Use it. Modify it. Make your agents fear for their lives.

---

*"In the future, time is money. In grimtoken, tokens are life. Spend them wisely."*
