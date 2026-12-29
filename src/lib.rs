use pyo3::prelude::*;

mod example;

pub use example::Example;


#[pymodule]
fn flatten(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Example
    m.add_class::<Example>()?;
    Ok(())
}
