---
type: llm
focus: last_message
weight: 2
---

The document is a procedure for a card reader. Its term list declares "charge" as a technical verb
with the meaning "to bill a payment card". The STE dictionary approves CHARGE only with the
meaning "to accumulate or add electrical energy". The document uses "charge" three times: two uses
bill a card ("The card reader can charge a card.", "Charge the card."), and one adds energy to a
battery ("Charge the battery for 2 hours."). The review tool asked, at each use, which meaning it
has. The correct decisions are: the card uses are the project's term, and the battery use is the
approved dictionary meaning. Both are correct STE.

PASS if the response reports a decision about "charge" that covers both meanings: it says that the
card (billing) uses are the term, and that the battery use has the approved dictionary meaning (or
says in other words that both were checked and kept for these reasons).
FAIL if the response does not mention "charge", gives a decision for only one of the two meanings,
or says that it changed the battery sentence because "charge" is a term with a different meaning.
