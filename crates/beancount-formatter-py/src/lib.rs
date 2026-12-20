use beancount_formatter::configuration::{NewLineKind, PartialConfiguration};
use beancount_formatter::format;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;

#[pyfunction(name = "format_text")]
#[pyo3(signature = (
  text,
  *,
  line_width = None,
  indent_width = None,
  new_line = None,
  compact_balance_spacing = None
))]
fn format_text_py(
  text: &str,
  line_width: Option<u32>,
  indent_width: Option<u8>,
  new_line: Option<&str>,
  compact_balance_spacing: Option<bool>,
) -> PyResult<String> {
  let new_line_opt: Option<NewLineKind> = match new_line {
    Some(value) => Some(NewLineKind::parse(value).map_err(PyValueError::new_err)?),
    None => None,
  };

  let config = PartialConfiguration {
    line_width,
    indent_width,
    new_line: new_line_opt,
    compact_balance_spacing,
  }
  .resolve();

  let formatted =
    format(text, &config).map_err(|err| PyRuntimeError::new_err(err.to_string()))?;
  Ok(formatted)
}

#[pyfunction(name = "main")]
fn main_py(args: Vec<String>) -> PyResult<bool> {
  let outcome = beancount_formatter_cli::main_with_args(args)
    .map_err(|err| PyRuntimeError::new_err(err.to_string()))?;

  Ok(outcome.exit_non_zero)
}

#[pymodule]
fn beancount_format(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
  m.add_function(wrap_pyfunction!(format_text_py, m)?)?;
  m.add_function(wrap_pyfunction!(main_py, m)?)?;
  Ok(())
}
