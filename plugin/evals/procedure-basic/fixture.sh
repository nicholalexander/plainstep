#!/usr/bin/env bash
# Workspace: one maintenance procedure. There is no .plainstep.toml and no term list.
set -euo pipefail

cat > coolant-pump.md <<'DOC'
# Replacing the Coolant Pump

The coolant pump (P/N 4471-A) is located on the left side of the engine. It's driven by the accessory belt; a worn pump can lead to overheating.

WARNING: Make sure the engine is cold before you open the cooling system. Hot coolant can cause severe burns.

1. Disconnect the battery and ensure that the ignition switch is in the OFF position.
2. Prior to removing the pump, the coolant must be drained into a clean container by the technician.
3. Remove the four bolts and take off the pump, then check the mating surface for corrosion and clean it if necessary using a lint-free cloth and the approved solvent so that the new gasket will seal properly.
4. Install the new pump with a new gasket and tighten the bolts to 25 N·m in a diagonal sequence.
5. Refill the system with 6.5 liters of coolant, then run the engine for 10 minutes and check for leaks.

NOTE: The placard "DO NOT OPERATE" should be removed once the work has been completed.
DOC
