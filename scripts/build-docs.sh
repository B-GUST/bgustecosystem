#!/usr/bin/env bash
set -euo pipefail

# Build the bilingual mdBook documentation for bgustecosystem.
# Generates two HTML books under docs/book-{en,es}/book/.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "📚 Building English edition..."
mdbook build docs/book-en

echo "📚 Building Spanish edition..."
mdbook build docs/book-es

echo "✅ Documentation built:"
echo "   EN → docs/book-en/book/en/index.html"
echo "   ES → docs/book-es/book/es/index.html"
