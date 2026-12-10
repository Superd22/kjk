#!/bin/sh
# Serves the comparison catalog's page from ~/.claude/tools/likeness-fit-data/catalog on PORT (default 8794), in the background.
PORT=${PORT:-8794}
cd "$HOME/.claude/tools/likeness-fit-data/catalog" || exit 1
nohup python3 -m http.server "$PORT" --bind 127.0.0.1 >/dev/null 2>&1 &
echo "http://127.0.0.1:$PORT/"
