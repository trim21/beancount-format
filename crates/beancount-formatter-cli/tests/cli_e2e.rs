use anyhow::Result;
use assert_cmd::{Command, cargo::cargo_bin_cmd};
use assert_fs::prelude::*;
use predicates::{ord::eq, prelude::*};
use std::path::Path;

const UNFORMATTED: &str = "2010-01-01 open\tAssets:Cash   \n";
const FORMATTED: &str = "2010-01-01 open Assets:Cash\n";
const BALANCE_WITH_BLANKS: &str = "2000-01-01 open Assets:Cash\n\n2000-01-02 balance Assets:Cash 1 CNY\n\n\n2000-01-03 balance Assets:Cash 2 CNY\n";

fn to_posix_path(path: &Path) -> String {
  path.to_string_lossy().replace('\\', "/")
}

#[test]
fn exits_zero_when_already_formatted() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  let file = temp.child("already.bean");
  file.write_str(FORMATTED)?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.arg(file.path());

  cmd
    .assert()
    .success()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::is_empty());

  file.assert(eq(FORMATTED));
  Ok(())
}

#[test]
fn rewrites_and_exits_zero_when_changes() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  let file = temp.child("needs-format.beancount");
  file.write_str(UNFORMATTED)?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.arg(file.path());

  cmd
    .assert()
    .success()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::contains(format!(
      "formatting: {}",
      to_posix_path(file.path())
    )));

  file.assert(eq(FORMATTED));
  Ok(())
}

#[test]
fn rewrites_and_nonzero_with_exit_code_when_changes() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  let file = temp.child("needs-format.beancount");
  file.write_str(UNFORMATTED)?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.arg("--exit-code").arg(file.path());

  cmd
    .assert()
    .failure()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::contains(format!(
      "formatting: {}",
      to_posix_path(file.path())
    )));

  file.assert(eq(FORMATTED));
  Ok(())
}

#[test]
fn exits_zero_with_exit_code_when_already_formatted() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  let file = temp.child("already.bean");
  file.write_str(FORMATTED)?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.arg("--exit-code").arg(file.path());

  cmd
    .assert()
    .success()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::is_empty());

  file.assert(eq(FORMATTED));
  Ok(())
}

#[test]
fn check_mode_reports_formatted_files() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  let file = temp.child("already.bean");
  file.write_str(FORMATTED)?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.arg("--check").arg(file.path());

  cmd
    .assert()
    .success()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::is_empty());

  file.assert(eq(FORMATTED));
  Ok(())
}

#[test]
fn check_mode_reports_without_writing() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  let file = temp.child("rewrite.beancount");
  file.write_str(UNFORMATTED)?;
  let path_display = to_posix_path(file.path());

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.arg("--check").arg(file.path());

  cmd
    .assert()
    .failure()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::contains(format!(
      "checking failed: {}",
      path_display
    )));

  file.assert(eq(UNFORMATTED));
  Ok(())
}

#[test]
fn check_mode_with_exit_code_reports_without_writing() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  let file = temp.child("rewrite.beancount");
  file.write_str(UNFORMATTED)?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.arg("--check").arg("--exit-code").arg(file.path());

  cmd
    .assert()
    .failure()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::contains(format!(
      "checking failed: {}",
      to_posix_path(file.path())
    )));

  file.assert(eq(UNFORMATTED));
  Ok(())
}

#[test]
fn check_mode_reports_all_unformatted_files() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  let first = temp.child("first.bean");
  let second = temp.child("second.beancount");
  first.write_str(UNFORMATTED)?;
  second.write_str(UNFORMATTED)?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.arg("--check").arg(temp.path());

  cmd
    .assert()
    .failure()
    .stdout(predicate::str::is_empty())
    .stderr(
      predicate::str::contains(format!(
        "checking failed: {}",
        to_posix_path(first.path())
      ))
      .and(predicate::str::contains(format!(
        "checking failed: {}",
        to_posix_path(second.path())
      ))),
    );

  first.assert(eq(UNFORMATTED));
  second.assert(eq(UNFORMATTED));
  Ok(())
}

#[test]
fn respects_pyproject_configuration() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  temp.child("pyproject.toml").write_str(
    r#"
[tool.beancount-format]
new-line-kind = "crlf"
"#,
  )?;

  let file = temp.child("configurable.beancount");
  file.write_str("2010-01-01 open Assets:Cash\n")?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.current_dir(temp.path());
  cmd.arg(file.path());

  cmd
    .assert()
    .success()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::contains(format!(
      "formatting: {}",
      to_posix_path(file.path())
    )));

  file.assert(eq("2010-01-01 open Assets:Cash\r\n"));
  Ok(())
}

#[test]
fn respects_pyproject_compact_balance_spacing() -> Result<()> {
  let temp = assert_fs::TempDir::new()?;
  temp.child("pyproject.toml").write_str(
    r#"
[tool.beancount-format]
compact-balance-spacing = true
"#,
  )?;

  let file = temp.child("balances.beancount");
  file.write_str(BALANCE_WITH_BLANKS)?;

  let mut cmd: Command = cargo_bin_cmd!("beancount-format");
  cmd.current_dir(temp.path());
  cmd.arg(file.path());

  cmd
    .assert()
    .success()
    .stdout(predicate::str::is_empty())
    .stderr(predicate::str::contains(format!(
      "formatting: {}",
      to_posix_path(file.path())
    )));

  let formatted = std::fs::read_to_string(file.path())?;
  let normalized = formatted.replace("\r\n", "\n");
  let lines: Vec<&str> = normalized.lines().collect();
  let first_balance = lines
    .iter()
    .position(|line| line.starts_with("2000-01-02 balance Assets:Cash"))
    .expect("first balance line missing");
  let second_balance = lines
    .iter()
    .position(|line| line.starts_with("2000-01-03 balance Assets:Cash"))
    .expect("second balance line missing");
  assert_eq!(second_balance, first_balance + 1);

  Ok(())
}
