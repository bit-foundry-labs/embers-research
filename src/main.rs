#![forbid(unsafe_code)]

use embers_research::{classify, valid_budget, window, Counts, Kind, Workload, PERIOD_NS};
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

fn elapsed_ns(epoch: Instant) -> Result<u64, String> {
    u64::try_from(epoch.elapsed().as_nanos()).map_err(|_| "clock overflow".into())
}

fn wait_for(epoch: Instant, release_ns: u64) -> Result<u64, String> {
    loop {
        let now = elapsed_ns(epoch)?;
        if now >= release_ns {
            return Ok(now);
        }
        std::thread::sleep(Duration::from_nanos(release_ns - now));
    }
}

fn optional(value: Option<u64>) -> String {
    value.map_or_else(String::new, |n| n.to_string())
}

fn execute() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 5 {
        return Err("usage: embers-research register|memory JOBS WARMUP STEPS SEED".into());
    }
    let kind = Kind::parse(&args[0]).ok_or("invalid workload kind")?;
    let measured: u32 = args[1].parse().map_err(|_| "invalid JOBS")?;
    let warmup: u32 = args[2].parse().map_err(|_| "invalid WARMUP")?;
    let steps: u32 = args[3].parse().map_err(|_| "invalid STEPS")?;
    let seed: u64 = args[4].parse().map_err(|_| "invalid SEED")?;
    if !valid_budget(measured, warmup, steps) {
        return Err("execution budget outside supported bounds".into());
    }

    let total = measured + warmup;
    let mut workload = Workload::new(kind, seed);
    let mut records = Vec::with_capacity(total as usize);
    let mut counts = Counts::default();
    let mut digest = seed;
    let epoch = Instant::now();
    for index in 0..total {
        let w = window(index, PERIOD_NS, PERIOD_NS).ok_or("invalid release window")?;
        let observed = wait_for(epoch, w.release_ns)?;
        // No backlog: an expired job is recorded, never silently omitted.
        let completion = if observed >= w.deadline_ns {
            None
        } else {
            digest = workload.run(steps);
            Some(elapsed_ns(epoch)?)
        };
        let record = classify(w, observed, completion).ok_or("invalid clock observation")?;
        if index >= warmup {
            counts.add(record.outcome);
        }
        records.push((index, w, record));
    }
    if counts.total() != measured {
        return Err("measured release count mismatch".into());
    }

    // All formatting and I/O occur after the timed loop.
    let mut out = BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        "job_id,phase,release_ns,deadline_ns,observed_ns,start_ns,completion_ns,outcome,response_ns,tardiness_ns"
    )
    .map_err(|e| e.to_string())?;
    for (index, w, r) in records {
        let phase = if index < warmup { "warmup" } else { "measured" };
        writeln!(
            out,
            "{index},{phase},{},{},{},{},{},{},{},{}",
            w.release_ns,
            w.deadline_ns,
            r.observed_ns,
            optional(r.start_ns),
            optional(r.completion_ns),
            r.outcome.label(),
            optional(r.response_ns),
            optional(r.tardiness_ns)
        )
        .map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())?;
    eprintln!(
        "schema=1 kind={} period_ns={PERIOD_NS} jobs={measured} warmup={warmup} steps={steps} seed={seed} on_time={} late={} dropped={} misses={} digest={digest:016x}",
        args[0], counts.on_time, counts.late, counts.dropped, counts.misses()
    );
    Ok(())
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("embers-research: {error}");
            ExitCode::FAILURE
        }
    }
}
