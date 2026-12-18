//! The six Grassmannian classes in a 2-by-2 rectangle. Compare each
//! single-box transition with the independently computed Lean table.
use schubert_kernels::prelude::*;

fn main() -> Result<(), Error> {
    // Shapes (), (1), (2), (1,1), (2,1), (2,2).
    let classes = [
        [1, 2, 3, 4],
        [1, 3, 2, 4],
        [1, 4, 2, 3],
        [2, 3, 1, 4],
        [2, 4, 1, 3],
        [3, 4, 1, 2],
    ];
    let mut table = Vec::new();
    for u in &classes {
        let mut row = Vec::new();
        for w in &classes {
            let value = coefficient(u, &classes[1], w)?;
            for method in [Method::Recurrence, Method::Placement] {
                assert_eq!(
                    value,
                    Kernel::new().method(method).solve(u, &classes[1], w)?.value
                );
            }
            row.push(value);
        }
        println!(
            "{}",
            row.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        );
        table.push(row);
    }
    let mut weights = vec![BigUint::default(); classes.len()];
    weights[0] = 1u32.into();
    for _ in 0..4 {
        weights = (0..classes.len())
            .map(|j| weights.iter().zip(&table).map(|(x, row)| x * &row[j]).sum())
            .collect();
    }
    assert_eq!(weights[5], 2u32.into());
    println!("Top coefficient after four conditions = {}", weights[5]);
    Ok(())
}
