#![forbid(unsafe_code)]

//! Opt-in, bounded synthetic antagonist. Not a model of AI inference.

use embers_research::{Kind, Workload, MAX_STEPS, MAX_TOTAL_STEPS};
use std::process::ExitCode;
use std::time::{Duration, Instant};

fn execute() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 4 {
        return Err("usage: interfere register|memory DURATION_MS BATCH_STEPS SEED".into());
    }
    let kind = Kind::parse(&args[0]).ok_or("invalid workload kind")?;
    let duration_ms: u64 = args[1].parse().map_err(|_| "invalid DURATION_MS")?;
    let steps: u32 = args[2].parse().map_err(|_| "invalid BATCH_STEPS")?;
    let seed: u64 = args[3].parse().map_err(|_| "invalid SEED")?;
    if duration_ms == 0 || duration_ms > 120_000 || steps == 0 || steps > MAX_STEPS {
        return Err("execution budget outside supported bounds".into());
    }
    let mut workload = Workload::new(kind, seed);
    let duration = Duration::from_millis(duration_ms);
    let start = Instant::now();
    let mut completed = 0_u64;
    let mut digest = seed;
    while start.elapsed() < duration && completed + u64::from(steps) <= MAX_TOTAL_STEPS {
        digest = workload.run(steps);
        completed += u64::from(steps);
    }
    let elapsed_ns = start.elapsed().as_nanos();
    let stop = if completed + u64::from(steps) > MAX_TOTAL_STEPS {
        "work_cap"
    } else {
        "duration"
    };
    println!(
        "schema=1 kind={} duration_ms={duration_ms} batch_steps={steps} seed={seed} completed_steps={completed} elapsed_ns={elapsed_ns} stop={stop} digest={digest:016x}",
        args[0]
    );
    Ok(())
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("interfere: {error}");
            ExitCode::FAILURE
        }
    }
}
