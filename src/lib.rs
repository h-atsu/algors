use num_bigint::BigUint;
use pyo3::prelude::*;

/* factorial */

fn naive_factorial_impl(n: u64) -> BigUint {
    let mut result = BigUint::from(1u64);
    for i in 2..=n {
        result *= i;
    }
    result
}

#[pyfunction]
fn naive_factorial(n: u64) -> PyResult<BigUint> {
    Ok(naive_factorial_impl(n))
}

fn factorial_odd_part(n: u64) -> BigUint {
    if n <= 1 {
        BigUint::from(1u64)
    } else {
        BigUint::from(n) * factorial_odd_part(n - 2)
    }
}

fn factorial_impl(n: u64) -> BigUint {
    let odd_part = factorial_odd_part(n);
    let two_valuation = (n - n.count_ones() as u64) as usize;
    odd_part << two_valuation
}

#[pyfunction]
fn factorial(n: u64) -> PyResult<BigUint> {
    Ok(factorial_impl(n))
}

/// A Python module implemented in Rust. The name of this function must match
/// the `lib.name` setting in the `Cargo.toml`, else Python will not be able to
/// import the module.
#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(naive_factorial, m)?)?;
    m.add_function(wrap_pyfunction!(factorial, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_small_factorial() {
        for n in 0..=100 {
            println!("{n}! = {}", factorial_impl(n));
        }
    }
}
