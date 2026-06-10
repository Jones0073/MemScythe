use std::{
    error::Error,
    fmt,
    io::{self, Write},
    process::ExitCode,
    str::FromStr,
    sync::Mutex,
};

use clap::Parser;
use memscythe_core::{
    ScanHit,
    session::{ScanPredicate, ScanSession},
};
use memscythe_process::{Address, MemoryMapRegion, NativeProcess, Pid, ProcessMemory};

#[derive(Debug, Parser)]
#[command(name = "memscythe")]
#[command(about = "Scan process memory for exact i32 values")]
struct Args {
    /// Process id to scan.
    pid: u32,

    /// Exact i32 value to search for.
    value: i32,

    /// Stop printing after this many hits. Zero means no limit.
    #[arg(long, default_value_t = 0)]
    max_hits: usize,
}

#[derive(Debug)]
struct CliProcess(Mutex<NativeProcess>);

unsafe impl Sync for CliProcess {}

impl CliProcess {
    fn open(pid: Pid) -> memscythe_process::Result<Self> {
        Ok(Self(Mutex::new(NativeProcess::open(pid)?)))
    }
}

impl ProcessMemory for CliProcess {
    fn pid(&self) -> Pid {
        self.0.lock().expect("process mutex poisoned").pid()
    }

    fn regions(&self) -> memscythe_process::Result<Vec<MemoryMapRegion>> {
        self.0.lock().expect("process mutex poisoned").regions()
    }

    fn read_region_chunks<F>(
        &self,
        region: &MemoryMapRegion,
        chunk_size: usize,
        on_chunk: F,
    ) -> memscythe_process::Result<()>
    where
        F: FnMut(usize, &[u8]) -> memscythe_process::Result<()>,
    {
        self.0
            .lock()
            .expect("process mutex poisoned")
            .read_region_chunks(region, chunk_size, on_chunk)
    }

    fn read_exact(&self, address: usize, buf: &mut [u8]) -> memscythe_process::Result<()> {
        self.0
            .lock()
            .expect("process mutex poisoned")
            .read_exact(address, buf)
    }

    fn write(&self, address: usize, buf: &[u8]) -> memscythe_process::Result<()> {
        self.0
            .lock()
            .expect("process mutex poisoned")
            .write(address, buf)
    }
}

#[derive(Debug, Clone, Copy)]
enum PredicateArg {
    Exact(i32),
    Changed,
    Unchanged,
    Increased,
    Decreased,
    GreaterThan(i32),
    LessThan(i32),
}

#[derive(Debug, Clone, Copy)]
enum PromptAction {
    Predicate(PredicateArg),
    Write { address: Address, value: i32 },
    Quit,
}

impl PredicateArg {
    fn into_scan_predicate(self) -> ScanPredicate<i32> {
        match self {
            Self::Exact(value) => ScanPredicate::Exact(value),
            Self::Changed => ScanPredicate::Changed,
            Self::Unchanged => ScanPredicate::Unchanged,
            Self::Increased => ScanPredicate::Increased,
            Self::Decreased => ScanPredicate::Decreased,
            Self::GreaterThan(value) => ScanPredicate::GreaterThan(value),
            Self::LessThan(value) => ScanPredicate::LessThan(value),
        }
    }
}

impl FromStr for PredicateArg {
    type Err = ParsePredicateError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "changed" => return Ok(Self::Changed),
            "unchanged" => return Ok(Self::Unchanged),
            "increased" => return Ok(Self::Increased),
            "decreased" => return Ok(Self::Decreased),
            _ => {}
        }

        let Some((name, raw_value)) = input.split_once(':') else {
            return Err(ParsePredicateError::Unknown(input.to_owned()));
        };

        let value = raw_value
            .parse::<i32>()
            .map_err(|_| ParsePredicateError::InvalidValue(raw_value.to_owned()))?;

        match name {
            "exact" | "eq" => Ok(Self::Exact(value)),
            "greater-than" | "gt" => Ok(Self::GreaterThan(value)),
            "less-than" | "lt" => Ok(Self::LessThan(value)),
            _ => Err(ParsePredicateError::Unknown(input.to_owned())),
        }
    }
}

#[derive(Debug, Clone)]
enum ParsePredicateError {
    Unknown(String),
    InvalidValue(String),
}

impl fmt::Display for ParsePredicateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(value) => write!(
                f,
                "unknown predicate {value:?}; use exact:N, changed, unchanged, increased, decreased, gt:N, or lt:N"
            ),
            Self::InvalidValue(value) => write!(f, "invalid predicate value {value:?}"),
        }
    }
}

impl Error for ParsePredicateError {}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let process = CliProcess::open(Pid(args.pid))?;
    let mut session = ScanSession::<i32>::new();
    let hits = session.initial_scan_exact(&process, args.value)?;

    print_hits(hits, args.max_hits);
    eprintln!("initial scan found {} matches", hits.len());

    loop {
        match prompt_action()? {
            PromptAction::Predicate(predicate) => {
                let hits = session.rescan(&process, predicate.into_scan_predicate())?;
                print_hits(hits, args.max_hits);
                eprintln!("rescan found {} matches", hits.len());
            }
            PromptAction::Write { address, value } => {
                session.write_value(&process, address, value)?;
                eprintln!("wrote {value} to 0x{:x}", address.0);
            }
            PromptAction::Quit => break,
        }
    }

    Ok(())
}

fn prompt_action() -> Result<PromptAction, Box<dyn Error>> {
    loop {
        eprint!(
            "command [exact:N, changed, unchanged, increased, decreased, gt:N, lt:N, set ADDRESS VALUE; empty to quit]> "
        );
        io::stderr().flush()?;

        let mut input = String::new();
        let bytes_read = io::stdin().read_line(&mut input)?;
        if bytes_read == 0 {
            return Ok(PromptAction::Quit);
        }

        let input = input.trim();
        if input.is_empty() || matches!(input, "q" | "quit" | "exit") {
            return Ok(PromptAction::Quit);
        }

        match parse_prompt_action(input) {
            Ok(action) => return Ok(action),
            Err(err) => eprintln!("error: {err}"),
        }
    }
}

fn parse_prompt_action(input: &str) -> Result<PromptAction, String> {
    if let Some(write) = parse_write_action(input)? {
        return Ok(write);
    }

    input
        .parse::<PredicateArg>()
        .map(PromptAction::Predicate)
        .map_err(|err| err.to_string())
}

fn parse_write_action(input: &str) -> Result<Option<PromptAction>, String> {
    let mut parts = input.split_whitespace();
    let Some(first) = parts.next() else {
        return Ok(None);
    };

    let (raw_address, raw_value) = match first {
        "set" | "write" => {
            let raw_address = parts
                .next()
                .ok_or_else(|| "missing address; use set ADDRESS VALUE".to_owned())?;
            let raw_value = parts
                .next()
                .ok_or_else(|| "missing value; use set ADDRESS VALUE".to_owned())?;
            (raw_address, raw_value)
        }
        _ if looks_like_address(first) => {
            let raw_value = parts
                .next()
                .ok_or_else(|| "missing value; use ADDRESS VALUE".to_owned())?;
            (first, raw_value)
        }
        _ => return Ok(None),
    };

    if parts.next().is_some() {
        return Err("too many arguments; use set ADDRESS VALUE".to_owned());
    }

    let address = parse_address(raw_address)?;
    let value = raw_value
        .parse::<i32>()
        .map_err(|_| format!("invalid i32 value {raw_value:?}"))?;

    Ok(Some(PromptAction::Write {
        address: Address(address),
        value,
    }))
}

fn looks_like_address(input: &str) -> bool {
    input.starts_with("0x") || input.starts_with("0X")
}

fn parse_address(input: &str) -> Result<usize, String> {
    if let Some(hex) = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
    {
        usize::from_str_radix(hex, 16).map_err(|_| format!("invalid hex address {input:?}"))
    } else {
        input
            .parse::<usize>()
            .map_err(|_| format!("invalid address {input:?}"))
    }
}

fn print_hits(hits: &[ScanHit<i32>], max_hits: usize) {
    let limit = if max_hits == 0 {
        hits.len()
    } else {
        max_hits.min(hits.len())
    };

    for hit in hits.iter().take(limit) {
        println!("0x{:x}\t{}", hit.address.0, hit.value);
    }
}
