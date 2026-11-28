use pyo3::prelude::*;
use std::path::Path;

mod command;
mod error;
mod object;
mod repo;

use crate::repo::Repository as CoreRepo;

#[pyclass]
struct Repository {
    inner: CoreRepo,
}

#[pymethods]
impl Repository {
    #[staticmethod]
    fn init(path: &str) -> PyResult<Self> {
        let core = repo::init::init(Path::new(path))?;
        Ok(Self { inner: core })
    }

    #[staticmethod]
    fn discover(path: &str) -> PyResult<Self> {
        let core = CoreRepo::discover(Path::new(path))?;
        Ok(Self { inner: core })
    }

    #[getter]
    fn root(&self) -> String {
        self.inner.root.to_string_lossy().to_string()
    }

    fn track(&self, paths: Vec<String>) -> PyResult<()> {
        let mut tracked = repo::refs::read_tracked(&self.inner.root)?;

        for p in paths {
            if !self.inner.root.join(&p).exists() {
                return Err(error::VcoError::User(format!("path does not exist: {p}")).into());
            }
            if !tracked.contains(&p) {
                tracked.push(p);
            }
        }

        repo::refs::write_tracked(&self.inner.root, &tracked)?;
        Ok(())
    }
}

#[pymodule]
fn _vco(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Repository>()?;
    Ok(())
}
