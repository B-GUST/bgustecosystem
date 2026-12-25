#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# Synchronizes the bilingual mdBook sources (docs/book-es & docs/book-en) into
# bgust-platform/content/docs/{es,en} so the Next.js /docs portal stays in lockstep
# with mdBook as the single source of truth.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DEST_ES="${ROOT_DIR}/bgust-platform/content/docs/es"
DEST_EN="${ROOT_DIR}/bgust-platform/content/docs/en"

mkdir -p "$DEST_ES" "$DEST_EN"
rm -f "${DEST_ES}"/*.md "${DEST_EN}"/*.md
cp "${ROOT_DIR}/docs/book-es/src/es/"*.md "$DEST_ES/"
cp "${ROOT_DIR}/docs/book-en/src/en/"*.md "$DEST_EN/"

echo "Synced mdBook docs -> bgust-platform/content/docs/{es,en}"
ls -1 "$DEST_ES" | wc -l | xargs -I{} echo "  ES files: {}"
ls -1 "$DEST_EN" | wc -l | xargs -I{} echo "  EN files: {}"
