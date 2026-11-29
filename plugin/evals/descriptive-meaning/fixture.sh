#!/usr/bin/env bash
# Workspace: a descriptive text about a message queue. Config and term list exist.
set -euo pipefail

cat > .plainstep.toml <<'CFG'
terms = ["ste-terms.txt"]
CFG

printf '%s\tTN\n' "retry queue" "queue" "message" "worker" "retry count" "scheduler" "dead-letter queue" "operator" > ste-terms.txt

cat > retry-queue.md <<'DOC'
# Retry Queue

The retry queue holds messages that the worker could not deliver. When the worker gets a message from the queue, it increases its retry count. The scheduler reads the retry count and, if it is more than `retry_limit = 5`, it moves it to the dead-letter queue.

The dead-letter store is not processed automatically. An operator must examine the dead-letter queue each day.
DOC
