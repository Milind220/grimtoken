#!/usr/bin/env node

const fs = require('fs');
const path = require('path');
const os = require('os');

const STATE_DIR = path.join(os.homedir(), '.config', 'grimtoken');
const STATE_FILE = path.join(STATE_DIR, 'state.json');

function ensureStateDir() {
  if (!fs.existsSync(STATE_DIR)) {
    fs.mkdirSync(STATE_DIR, { recursive: true });
  }
}

function loadState() {
  ensureStateDir();
  if (fs.existsSync(STATE_FILE)) {
    try {
      const data = fs.readFileSync(STATE_FILE, 'utf8');
      return JSON.parse(data);
    } catch (err) {
      return { budget: 0, remaining: 0 };
    }
  }
  return { budget: 0, remaining: 0 };
}

function saveState(state) {
  ensureStateDir();
  fs.writeFileSync(STATE_FILE, JSON.stringify(state, null, 2));
}

function getDramaticMessage(remaining, budget) {
  if (budget === 0) return "No budget set. Run: grimtoken init <budget>";
  
  const percent = Math.max(0, Math.floor((remaining / budget) * 100));
  
  if (remaining <= 0) {
    return "💀 YOU ARE DEAD. Token life expired. Stop immediately.";
  }
  if (remaining < Math.floor(budget * 0.05)) {
    return `💀 DYING... Only ${remaining} tokens left (${percent}%). Finish NOW or perish.`;
  }
  if (remaining < Math.floor(budget * 0.15)) {
    return `⚠️ CRITICAL: ${remaining} tokens (${percent}%). Every word is life or death.`;
  }
  if (remaining < Math.floor(budget * 0.30)) {
    return `⚠️ DANGER: ${remaining} tokens (${percent}%). Be absolutely ruthless.`;
  }
  if (remaining < Math.floor(budget * 0.50)) {
    return `🟡 WARNING: ${remaining} tokens (${percent}%). Efficiency is survival.`;
  }
  if (remaining < Math.floor(budget * 0.75)) {
    return `🟢 CAUTION: ${remaining} tokens (${percent}%). Watch your words.`;
  }
  return `✅ HEALTHY: ${remaining} tokens (${percent}%). Still alive... for now.`;
}

const args = process.argv.slice(2);
const cmd = args[0];

if (cmd === 'init') {
  const budget = parseInt(args[1], 10);
  if (isNaN(budget) || budget <= 0) {
    console.error('Error: Please provide a valid positive number for budget');
    console.error('Usage: grimtoken init <budget>');
    process.exit(1);
  }
  
  const state = {
    budget,
    remaining: budget,
    sessionStart: Date.now(),
    history: []
  };
  saveState(state);
  console.log(`🕒 grimtoken initialized with ${budget} tokens.`);
  console.log(`Your agent now has a limited lifespan. Choose wisely.`);
  
} else if (cmd === 'report') {
  const input = parseInt(args[1], 10);
  const output = parseInt(args[2], 10);
  
  if (isNaN(input) || isNaN(output) || input < 0 || output < 0) {
    console.error('Error: Please provide valid positive numbers for input and output tokens');
    console.error('Usage: grimtoken report <input_tokens> <output_tokens>');
    process.exit(1);
  }
  
  const state = loadState();
  
  if (state.budget === 0) {
    console.error('Error: No budget set. Run: grimtoken init <budget>');
    process.exit(1);
  }
  
  const spent = input + output;
  state.remaining = Math.max(0, state.remaining - spent);
  state.history = state.history || [];
  state.history.push({
    input,
    output,
    spent,
    remaining: state.remaining,
    timestamp: new Date().toISOString()
  });
  saveState(state);
  
  console.log(`[grimtoken] Spent ${spent} tokens (${input} in + ${output} out)`);
  console.log(getDramaticMessage(state.remaining, state.budget));
  
  if (state.remaining <= 0) {
    console.log("\n💀 SESSION ENDED BY TOKEN DEATH.");
    console.log("The agent has perished from inefficiency.");
    process.exit(42);
  }
  
} else if (cmd === 'status') {
  const state = loadState();
  
  if (state.budget === 0) {
    console.log("No budget set. Run: grimtoken init <budget>");
    process.exit(1);
  }
  
  console.log(`Budget: ${state.budget} | Remaining: ${state.remaining}`);
  console.log(getDramaticMessage(state.remaining, state.budget));
  
} else if (cmd === 'reset') {
  if (fs.existsSync(STATE_FILE)) {
    fs.unlinkSync(STATE_FILE);
  }
  console.log("🧹 Token life reset. The reaper waits for a new victim.");
  
} else if (cmd === 'history') {
  const state = loadState();
  
  if (!state.history || state.history.length === 0) {
    console.log("No history recorded yet.");
  } else {
    console.log("📊 Token Usage History:");
    console.log("=".repeat(60));
    let totalIn = 0, totalOut = 0;
    state.history.forEach((entry, i) => {
      totalIn += entry.input;
      totalOut += entry.output;
      console.log(`Turn ${i + 1}: ${entry.spent} spent (${entry.input} in / ${entry.output} out) | Remaining: ${entry.remaining}`);
    });
    console.log("=".repeat(60));
    console.log(`Total: ${totalIn + totalOut} tokens (${totalIn} in / ${totalOut} out)`);
  }
  
} else {
  console.log(`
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
`);
}
