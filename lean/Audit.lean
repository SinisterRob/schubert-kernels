import Schubert
import Lean.Util.CollectAxioms

open Lean

-- Check transitive dependencies, including those reached through imported lemmas.
run_cmd do
  let env ← getEnv
  let mut checked : Nat := 0
  for (name, info) in env.constants do
    unless (`Schubert).isPrefixOf name do continue
    if info.isAxiom then throwError "Unexpected axiom {name}"
    unless info.isTheorem do continue
    for ax in ← collectAxioms name do
      unless #[`propext, `Classical.choice, `Quot.sound].contains ax do
        throwError "{name} depends on disallowed axiom {ax}"
    checked := checked + 1
  if checked == 0 then throwError "No Schubert theorems found"
  logInfo m!"Checked {checked} Schubert theorem declarations."
