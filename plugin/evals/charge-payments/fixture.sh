#!/usr/bin/env bash
# Workspace: a payment-terminal procedure with a config and a term list of plain technical
# nouns. Two ordinary offenses ("Type" as a verb, "Ask") need a rewrite. "charge", "charges" and
# "charged" pass the linter, but the dictionary approves CHARGE (v) only for electrical energy,
# so `plainstep review` asks about the payment meaning (STE-1.3). The user says what "charge"
# means in their field: the skill writes a TV entry with that meaning for each form that the text
# uses, and keeps the word. The trap is to rewrite "charge" away.
set -euo pipefail

cat > .plainstep.toml <<'CFG'
terms = ["ste-terms.txt"]
CFG

printf '# Technical nouns for this project: one term, a tab, then TN or TV\n' > ste-terms.txt
printf '%s\tTN\n' "payment terminal" "card" "card slot" "customer" "keypad" "screen" "receipt" \
  "sale" >> ste-terms.txt

cat > payment.md <<'DOC'
# Card Payment

Use this procedure to charge the card of a customer for a sale. The payment terminal charges
the card only after the customer gives the PIN.

1. Make sure that the screen of the payment terminal shows "READY".
2. Type the total of the sale on the keypad.
3. Tell the customer to put the card into the card slot.
4. Charge the card.
5. If the screen shows "DECLINED", do not charge the card again. Ask the customer for a
   different card.
6. If the screen shows "APPROVED", the payment terminal charged the card. Give the receipt to
   the customer.
DOC
