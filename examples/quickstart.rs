//! Compare the direct formula and the independent binary rank calculation.
use schubert_kernels::prelude::*;

fn main() -> Result<(), Error> {
    let u = [1, 3, 2, 5, 4, 7, 8, 9, 6];
    let w = [2, 4, 3, 6, 5, 7, 8, 9, 1];
    let value = coefficient(&u, &u, &w)?;
    assert_eq!(value, 4u32.into());

    let rank = Kernel::new().method(Method::Placement).solve(&u, &u, &w)?;
    assert_eq!(value, rank.value);
    println!(
        "Coefficient {value} from {} intermediate diagrams",
        rank.diagrams
    );
    Ok(())
}
