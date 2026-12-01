use std::{
    env,
    error::Error,
    fs::{self, OpenOptions},
    io::{self, IsTerminal, Write},
    path::Path,
    process::{Command, ExitCode, Stdio},
};

fn main() -> ExitCode {
    match add_day() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn add_day() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let day = args
        .next()
        .and_then(|arg| arg.parse::<u8>().ok())
        .filter(|day| (1..=25).contains(day))
        .filter(|_| args.next().is_none())
        .ok_or("Usage: cargo add-day <day> (1 through 25)")?;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let solutions = root.join("src/solutions");
    fs::create_dir_all(&solutions)?;
    for part in ['a', 'b'] {
        let name = format!("day{day:02}_{part}");
        let path = solutions.join(format!("{name}.rs"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                write!(
                    file,
                    r#"use std::fs;

pub fn run() {{
    let _input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day{day:02}.txt"))
        .expect("Missing or unreadable input. Run cargo add-day {day} to download it.");
    println!("{name}");
}}
"#
                )?;
                println!("Created {}", path.strip_prefix(root)?.display());
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }

    let inputs = root.join("src/inputs");
    let input = inputs.join(format!("day{day:02}.txt"));
    if input.try_exists()? {
        println!("Using cached {}", input.strip_prefix(root)?.display());
        return Ok(());
    }

    let body = get_input(day).map_err(|error| {
        format!("Could not download day {day}: {error}. Rerun cargo add-day {day} to retry")
    })?;
    let Some(body) = body else {
        return Ok(());
    };
    fs::create_dir_all(&inputs)?;
    let temporary = inputs.join(format!(".day{day:02}.{}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let saved = file
        .write_all(&body)
        .and_then(|()| fs::hard_link(&temporary, &input));
    fs::remove_file(&temporary)?;
    match saved {
        Ok(()) => println!("Downloaded {}", input.strip_prefix(root)?.display()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            println!("Using cached {}", input.strip_prefix(root)?.display());
        }
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

fn get_input(day: u8) -> Result<Option<Vec<u8>>, Box<dyn Error>> {
    if let Ok(session) = env::var("AOC_SESSION") {
        let session = session.trim();
        if !session.is_empty() {
            if let Some(body) = download_input(day, session)? {
                return Ok(Some(body));
            }
            eprintln!(
                "AOC_SESSION was rejected. Copy the current session cookie from your browser."
            );
        }
    }

    if !io::stdin().is_terminal() {
        eprintln!("Set AOC_SESSION and rerun cargo add-day {day}, or run it in a terminal to enter your cookie.");
        return Ok(None);
    }

    let terminal = Command::new("stty")
        .arg("-g")
        .stdin(Stdio::inherit())
        .output()?;
    if !terminal.status.success() {
        return Err("Could not read terminal settings for hidden cookie entry".into());
    }
    let settings = std::str::from_utf8(&terminal.stdout)?.trim();
    // Keep Ctrl-C from terminating the process before terminal settings are restored.
    if !Command::new("stty")
        .args(["-echo", "-isig"])
        .status()?
        .success()
    {
        return Err("Could not enable hidden cookie entry".into());
    }
    eprint!("Paste your Advent of Code session cookie (Enter to skip): ");
    let mut session = String::new();
    let read = io::stdin().read_line(&mut session);
    let restored = Command::new("stty").arg(settings).status();
    eprintln!();
    if !restored?.success() {
        return Err("Could not restore terminal settings".into());
    }
    read?;
    let session = session.trim();
    if session.is_empty() || session.contains('\u{3}') {
        return Ok(None);
    }

    download_input(day, session)?
        .map(Some)
        .ok_or_else(|| "Session cookie was rejected. Copy only the current cookie value".into())
}

fn download_input(day: u8, session: &str) -> Result<Option<Vec<u8>>, Box<dyn Error>> {
    if !session.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Ok(None);
    }

    // Pass the cookie via stdin so it doesn't appear in the curl command line.
    let mut curl = Command::new("curl")
        .args([
            "--disable",
            "--silent",
            "--max-time",
            "30",
            "--user-agent",
            "advent-of-code-2026 input downloader (https://github.com/nathanspecht/advent-of-code)",
            "--write-out",
            "\n%{http_code} %{content_type}",
            "--config",
            "-",
        ])
        .arg(format!("https://adventofcode.com/2026/day/{day}/input"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let write_result = writeln!(curl.stdin.take().unwrap(), "cookie = \"session={session}\"");
    let mut output = curl.wait_with_output()?;
    write_result?;
    if !output.status.success() {
        return Err(format!("curl exited with {}", output.status).into());
    }

    let separator = output
        .stdout
        .iter()
        .rposition(|byte| *byte == b'\n')
        .ok_or("missing HTTP response status")?;
    let metadata = std::str::from_utf8(&output.stdout[separator + 1..])?;
    let (status, content_type) = metadata
        .split_once(' ')
        .ok_or("invalid HTTP response status")?;
    let body = &output.stdout[..separator];
    if matches!(status, "401" | "403")
        || (status == "400" && body.windows(b"log in".len()).any(|text| text == b"log in"))
        || matches!(status, "302" | "303")
    {
        return Ok(None);
    }
    if status != "200" {
        return Err(format!(
            "Advent of Code returned HTTP {status}. Check that the day has unlocked"
        )
        .into());
    }
    if !content_type.starts_with("text/plain") || separator == 0 {
        return Err("Advent of Code did not return a plain-text puzzle input".into());
    }
    output.stdout.truncate(separator);
    Ok(Some(output.stdout))
}
