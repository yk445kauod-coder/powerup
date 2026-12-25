use std::io::{self, Write};

/// Writes to stdout without panicking when the reader has gone away.
pub fn write_stdout(arguments: std::fmt::Arguments<'_>) {
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_fmt(arguments);
    let _ = stdout.flush();
}

/// Writes to stderr without panicking when the reader has gone away.
pub fn write_stderr(arguments: std::fmt::Arguments<'_>) {
    let mut stderr = io::stderr().lock();
    let _ = stderr.write_fmt(arguments);
    let _ = stderr.flush();
}

#[macro_export]
macro_rules! out {
    ($fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::output::write_stdout(format_args!($fmt $(, $arg)*))
    };
}

#[macro_export]
macro_rules! outln {
    () => {
        $crate::output::write_stdout(format_args!("\n"))
    };
    ($fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::output::write_stdout(format_args!(
            "{}\n",
            format_args!($fmt $(, $arg)*)
        ))
    };
}

#[macro_export]
macro_rules! errln {
    () => {
        $crate::output::write_stderr(format_args!("\n"))
    };
    ($fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::output::write_stderr(format_args!(
            "{}\n",
            format_args!($fmt $(, $arg)*)
        ))
    };
}
