#!/bin/bash
# Demo script showing grimtoken in action
# Run: ./demo.sh

echo "💀 grimtoken demo - Watching an agent die from inefficiency"
echo "==========================================================="
echo ""

# Reset any existing state
echo "Resetting any existing token life..."
grimtoken reset

echo ""
echo "Step 1: Initialize with 5000 tokens"
grimtoken init 5000

echo ""
echo "Step 2: Agent makes a normal response (500 in, 400 out)"
grimtoken report 500 400

echo ""
echo "Step 3: Agent gets chatty (600 in, 1200 out)"
grimtoken report 600 1200

echo ""
echo "Step 4: Agent panics and checks status"
grimtoken status

echo ""
echo "Step 5: Agent is now in danger zone (400 in, 1500 out)"
grimtoken report 400 1500

echo ""
echo "Step 6: Agent is dying but tries one more thing (300 in, 800 out)"
grimtoken report 300 800 || echo "Exit code: $? (42 = death)"

echo ""
echo "Final status:"
grimtoken history

echo ""
echo "==========================================================="
echo "Demo complete. The agent perished from token exhaustion."
echo "Run 'grimtoken reset' to start a new life." 