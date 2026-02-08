#!/bin/bash
# MUSE Claude Skill Manual Test Script
#
# This script tests the MUSE Claude skill functionality

set -e

echo "=== Testing MUSE Claude Skill ==="
echo ""

# Build first
echo "Building GIDO..."
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO
cargo build --quiet
echo "Build complete"
echo ""

# Test 1: Dashboard
echo "Test 1: Dashboard"
./target/debug/gido claude muse ""
echo ""

# Test 2: Patterns
echo "Test 2: Patterns"
./target/debug/gido claude muse patterns TDD
echo ""

# Test 3: Instincts
echo "Test 3: Instincts"
./target/debug/gido claude muse instincts testing
echo ""

# Test 4: Memory
echo "Test 4: Memory"
./target/debug/gido claude muse memory "Cargo 실행"
echo ""

# Test 5: Search
echo "Test 5: Search"
./target/debug/gido claude muse search "borrow checker"
echo ""

# Test 6: Evolution
echo "Test 6: Evolution"
./target/debug/gido claude muse evolve --domain testing
echo ""

# Test 7: Context Injection
echo "Test 7: Context Injection"
./target/debug/gido claude inject-context --query "TDD"
echo ""

echo "=== All manual tests completed ==="
echo ""
echo "Note: Some tests may show 'coming soon' or empty results"
echo "      until full MUSE integration is complete."
