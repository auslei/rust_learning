#!/usr/bin/env bash
# Put a lesson back to its blank state. Your old code moves to attempts/.
# Usage: ./reset.sh 01_foundations
set -euo pipefail
cd "$(dirname "$0")"

topic="${1:-}"
found=""
for dir in templates/*/; do
  [ "$(basename "$dir")" = "$topic" ] && found=1
done
if [ -z "$found" ]; then
  echo "Usage: ./reset.sh <topic>" >&2
  [ -n "$topic" ] && echo "Unknown topic: $topic" >&2
  echo "Topics:" >&2
  for dir in templates/*/; do echo "  $(basename "$dir")" >&2; done
  exit 1
fi

backup="attempts/$topic-$(date +%Y%m%d-%H%M%S)"
echo "This resets $topic to a blank lesson."
echo "Your current code will move to $backup"
answer=""
read -r -p "Type yes to continue: " answer || true
if [ "$answer" != "yes" ]; then
  echo "Cancelled. Nothing changed."
  exit 1
fi

if [ -e "$topic" ]; then
  if [ -e "$backup" ]; then echo "$backup already exists. Try again." >&2; exit 1; fi
  mkdir -p attempts
  mv "$topic" "$backup"
fi
cp -R "templates/$topic" "$topic"
echo "Done. $topic is blank again."
