use std::{env, process};

use anyhow::Result;

fn main() -> Result<()> {
  let outcome = beancount_formatter_cli::main_with_args(env::args_os())?;

  if outcome.exit_non_zero {
    process::exit(1);
  }

  Ok(())
}
