"""Python bindings for the beancount formatter."""

import sys

from .beancount_format import (
    format_text,
    main as _main,
)

__all__ = ["format_text", "main"]


def main(argv: list[str] | None = None) -> None:
    """Run the CLI via the Rust backend.

    Runs the formatter and exits with the resulting process exit code.
    """

    sys.exit(_main(list(argv or sys.argv)))
