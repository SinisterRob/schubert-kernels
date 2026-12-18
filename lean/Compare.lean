import Schubert.FourLines

open Schubert.FourLines

/-- Emit the single-box rule for all 36 input/output pairs. -/
def main : IO Unit := do
  for p in shapes do
    IO.println (String.intercalate " " (shapes.map fun q => toString ((successors p).count q)))
  IO.println s!"Top coefficient after four conditions = {(chains 4).count (2,2)}"
