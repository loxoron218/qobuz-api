//! Binary entrypoint for the Qobuz API client.

use std::process::ExitCode;

/// Runs the client entrypoint, reporting failures as an exit code.
///
/// # Returns
///
/// * `ExitCode` - Success or failure for the process.
fn main() -> ExitCode {
    run_once();
    println!("Qobuz API client ready.");
    ExitCode::SUCCESS
}

/// Performs the binary startup task.
const fn run_once() {}
