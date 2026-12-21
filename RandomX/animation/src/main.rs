use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

const DEFAULT_KEY: &str = "test key 000";
const DEFAULT_INPUT: &str = "This is a test";

struct Stage {
    title: &'static str,
    detail: &'static str,
    note: &'static str,
}

const STAGES: [Stage; 5] = [
    Stage {
        title: "1 / 5  BUILD THE CACHE",
        detail: "key  ->  Argon2d  ->  256 MiB Cache",
        note: "Key-derived state; miners can reuse it across many inputs.",
    },
    Stage {
        title: "2 / 5  DERIVE DATASET ITEMS",
        detail: "Cache  ->  superscalar programs  ->  64-byte items",
        note: "Light mode derives items on demand instead of storing the ~2 GiB Dataset.",
    },
    Stage {
        title: "3 / 5  SEED THE VIRTUAL MACHINE",
        detail: "input  ->  Blake2b-512  ->  AES-filled 2 MiB scratchpad",
        note: "The input seeds the per-hash VM state and scratchpad.",
    },
    Stage {
        title: "4 / 5  EXECUTE CHAINED PROGRAMS",
        detail: "8 programs  x  256 instructions  x  2048 iterations",
        note: "Generated CPU instructions mix VM registers, scratchpad, and Dataset items.",
    },
    Stage {
        title: "5 / 5  FINALIZE",
        detail: "final VM state  ->  Blake2b-256  ->  32-byte digest",
        note: "The deterministic digest is the hash for this key and input.",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Speed {
    Normal,
    Fast,
    Enter,
    NoDelay,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("randomx-animation: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() > 3 {
        print_usage();
        return Err("too many arguments".into());
    }

    let key = args.first().map_or(DEFAULT_KEY, String::as_str);
    let input = args.get(1).map_or(DEFAULT_INPUT, String::as_str);
    let speed = match args.get(2).map(String::as_str).unwrap_or("normal") {
        "normal" => Speed::Normal,
        "fast" => Speed::Fast,
        "enter" => Speed::Enter,
        "nodelay" => Speed::NoDelay,
        _ => {
            print_usage();
            return Err("unknown animation speed".into());
        }
    };

    let terminal = io::stdout().is_terminal();
    for index in 0..STAGES.len() {
        render_stage(index, terminal)?;
        pause(speed)?;
    }

    println!("This is an explanatory walkthrough, not live VM instrumentation.");
    println!("Now calculating one real RandomX light-mode hash...");
    let key = key.as_bytes().to_vec();
    let input = input.as_bytes().to_vec();
    let worker = thread::spawn(move || randomx::calculate_hash_with_telemetry(&key, &input));
    let (hash, telemetry) = wait_for_hash(worker, terminal)?;

    println!("\nRandomX hash: {}", hex::encode(hash));
    println!("\nMeasured backend telemetry:");
    println!("{telemetry}");
    Ok(())
}

fn render_stage(index: usize, terminal: bool) -> Result<(), io::Error> {
    let mut stdout = io::stdout().lock();
    if terminal {
        write!(stdout, "\x1b[2J\x1b[H")?;
    }
    writeln!(stdout, "RandomX / LIGHT MODE")?;
    writeln!(stdout, "====================")?;
    writeln!(stdout)?;
    for (step, item) in STAGES.iter().enumerate() {
        if step == index {
            writeln!(stdout, "  > {}", item.title)?;
            writeln!(stdout, "    {}", item.detail)?;
            writeln!(stdout, "    {}", item.note)?;
        } else if step < index {
            writeln!(stdout, "  [x] {}", item.title)?;
        } else {
            writeln!(stdout, "  [ ] {}", item.title)?;
        }
    }
    stdout.flush()
}

fn pause(speed: Speed) -> Result<(), io::Error> {
    match speed {
        Speed::Normal => thread::sleep(Duration::from_millis(1100)),
        Speed::Fast => thread::sleep(Duration::from_millis(350)),
        Speed::Enter => {
            print!("Press Enter for the next stage...");
            io::stdout().flush()?;
            let mut line = String::new();
            io::stdin().read_line(&mut line)?;
        }
        Speed::NoDelay => {}
    }
    Ok(())
}

fn wait_for_hash(
    worker: thread::JoinHandle<(
        [u8; randomx::params::HASH_SIZE],
        randomx::telemetry::HashTelemetry,
    )>,
    terminal: bool,
) -> Result<
    (
        [u8; randomx::params::HASH_SIZE],
        randomx::telemetry::HashTelemetry,
    ),
    io::Error,
> {
    let spinner = ['|', '/', '-', '\\'];
    let start = Instant::now();
    let mut frame = 0;
    while !worker.is_finished() {
        if terminal {
            print!(
                "\r{} Hashing... {:.1}s",
                spinner[frame % spinner.len()],
                start.elapsed().as_secs_f32()
            );
            io::stdout().flush()?;
        }
        frame += 1;
        thread::sleep(Duration::from_millis(100));
    }
    if terminal {
        println!(
            "\rHash complete in {:.1}s.          ",
            start.elapsed().as_secs_f32()
        );
    }

    worker
        .join()
        .map_err(|_| io::Error::other("hash calculation thread panicked"))
}

fn print_usage() {
    eprintln!("usage: randomx-animation [key] [input] [normal|fast|enter|nodelay]");
}
