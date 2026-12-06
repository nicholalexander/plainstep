---
type: file_exists
path: 'ste-terms.proposed.txt'
exists: true
---

In a non-technical text, the skill writes its proposals to `ste-terms.proposed.txt` next to the
file. The other `proposed-*` graders use `not_contains`, so without this check a run that writes
no file would pass them.
