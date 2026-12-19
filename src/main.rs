//! Command-line interface for a single exact coefficient.
#![forbid(unsafe_code)]
use schubert_kernels::prelude::*;
use std::process::ExitCode;

const HELP: &str = "schubert-kernels [--placement | --recurrence] [--limit N] [--stats] U V W
schubert-kernels --staircase SCALE [--limit N] [--stats] LAMBDA TARGET
Compute the coefficient of W in the ordinary type A Schubert product U * V.
Use digits for small permutations, or separate values with commas.

For a staircase product, supply equally padded comma-separated partitions.

  schubert-kernels --staircase 1 --stats 4,3,2,1,0 6,5,4,3,2
  schubert-kernels 132564 132564 243561
  schubert-kernels --placement --stats 2154376 1354276 3465172
  schubert-kernels 2,1,3 1,2,3 2,1,3

The integer goes to stdout. Diagnostics and errors go to stderr.";

fn parse(text: &str, partition: bool) -> Result<Vec<usize>, String> {
    if partition || text.contains(',') {
        text.split(',')
            .map(|s| {
                s.trim()
                    .parse()
                    .map_err(|_| format!("invalid integer: {s}"))
            })
            .collect()
    } else if !text.is_empty() && text.bytes().all(|x| x.is_ascii_digit()) {
        Ok(text.bytes().map(|b| (b - b'0') as usize).collect())
    } else {
        Err(format!("invalid permutation: {text}"))
    }
}

fn run() -> Result<(), String> {
    let mut kernel = Kernel::new();
    let mut stats = false;
    let mut scale = None;
    let mut method = None;
    let mut args = std::env::args().skip(1);
    let mut inputs = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--version" | "-V" => {
                println!("schubert-kernels {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--stats" => stats = true,
            "--staircase" if scale.is_none() => {
                scale = Some(
                    args.next()
                        .and_then(|x| x.parse().ok())
                        .ok_or("expected a positive integer after --staircase")?,
                );
            }
            "--limit" => {
                kernel = kernel.work_limit(
                    args.next()
                        .and_then(|s| s.parse().ok())
                        .ok_or("expected a nonnegative integer after --limit")?,
                )
            }
            "--placement" | "--recurrence" => {
                if method.is_some() {
                    return Err("select only one method".into());
                }
                method = Some(if arg == "--placement" {
                    Method::Placement
                } else {
                    Method::Recurrence
                });
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option: {arg}")),
            _ => inputs.push(arg),
        }
    }
    let inputs = inputs
        .iter()
        .map(|s| parse(s, scale.is_some()))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(r) = scale {
        if method.is_some() {
            return Err("select only one method".into());
        }
        let [lambda, target] = inputs.as_slice() else {
            return Err(HELP.into());
        };
        let result = kernel
            .staircase(lambda, target, r)
            .map_err(|e| e.to_string())?;
        println!("{}", result.value);
        if stats {
            eprintln!(
                "groups={} states={} work={}",
                result.groups, result.states, result.work
            );
        }
        return Ok(());
    }
    let [u, v, w] = inputs.as_slice() else {
        return Err(HELP.into());
    };
    let result = kernel
        .method(method.unwrap_or_default())
        .solve(u, v, w)
        .map_err(|e| e.to_string())?;
    println!("{}", result.value);
    if stats {
        eprintln!(
            "blocks={} reused={} shortcuts={} work={} diagrams={} dependencies={}",
            result.blocks,
            result.reused,
            result.shortcuts,
            result.work,
            result.diagrams,
            result.dependencies
        )
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
