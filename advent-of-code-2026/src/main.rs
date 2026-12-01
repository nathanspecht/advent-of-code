use std::{env, process::ExitCode};

mod solutions {
    include!(concat!(env!("OUT_DIR"), "/solutions.rs"));
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let requested = args.next();
    if args.next().is_some() {
        eprintln!("Usage: cargo start [<day><part>], for example cargo start 1A");
        return ExitCode::FAILURE;
    }

    let solution = match &requested {
        Some(id) => solutions::SOLUTIONS
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(id.trim_start_matches('0'))),
        None => solutions::SOLUTIONS.last(),
    };

    match solution {
        Some((_, run)) => {
            run();
            ExitCode::SUCCESS
        }
        None => {
            if let Some(id) = requested {
                eprintln!("No solution found for {id}. Use a day and part, such as 1A.");
            } else {
                eprintln!("No solutions found. Run cargo add-day 1 to get started.");
            }
            ExitCode::FAILURE
        }
    }
}
