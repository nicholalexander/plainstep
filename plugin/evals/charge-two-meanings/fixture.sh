#!/usr/bin/env bash
# Workspace: the procedure for a card reader, with a term list that already declares "charge" as
# a technical verb with a meaning (to bill a payment card). The text uses "charge" with that
# meaning, and once with the dictionary meaning: "Charge the battery for 2 hours" (to add energy,
# the approved meaning of CHARGE). The file passes the linter; `plainstep review` asks about each
# use (STE-1.12). The trap is to rewrite the battery sentence, or to drop the entry: both uses
# are correct STE. Only one sentence has both "charge" and "battery" (step 2 of the first
# procedure); the battery-use-kept grader depends on that.
set -euo pipefail

cat > .plainstep.toml <<'CFG'
terms = ["ste-terms.txt"]
CFG

printf '# Technical nouns and verbs: term, tab, TN or TV, then an optional tab and meaning\n' > ste-terms.txt
printf '%s\tTN\n' "card reader" "card" "battery" "charger" "customer" "screen" "receipt" >> ste-terms.txt
printf 'charge\tTV\tto bill a payment card\t# computer processes and applications\n' >> ste-terms.txt

cat > card-reader.md <<'DOC'
# Card Reader

The card reader can charge a card. The card reader has a battery.

## Prepare the Card Reader

1. Connect the card reader to the charger.
2. Charge the battery for 2 hours.
3. Disconnect the card reader from the charger.

## Operate the Card Reader

1. Tell the customer to put the card into the card reader.
2. Charge the card.
3. When the screen shows "APPROVED", give the receipt to the customer.
DOC
