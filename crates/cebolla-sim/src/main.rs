//! cebolla-sim: simulador de jugadores para validar la economía (GDD: "la mejora de cebollas
//! requiere jugar; el gimnasio impulsa pero no sustituye el ascenso").

mod advice;
mod report;
mod rng;
mod sim;

use sim::{Outcome, Params, profiles};
use std::process::ExitCode;

struct Cli {
    par: Params,
    profile: String,
    out: String,
    balance: Option<String>,
}

fn parse() -> Result<Cli, String> {
    let mut cli = Cli {
        par: Params { days: 7, sessions_per_day: 3, session_min: 10.0, seed: 1, samples: 24 },
        profile: "todos".into(),
        out: "docs/balance/sim-report.md".into(),
        balance: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut val = |name: &str| args.next().ok_or(format!("falta valor para {name}"));
        match a.as_str() {
            "--days" => cli.par.days = val("--days")?.parse().map_err(|e| format!("--days: {e}"))?,
            "--sessions-per-day" => {
                cli.par.sessions_per_day =
                    val("--sessions-per-day")?.parse().map_err(|e| format!("--sessions-per-day: {e}"))?
            }
            "--session-min" => {
                cli.par.session_min = val("--session-min")?.parse().map_err(|e| format!("--session-min: {e}"))?
            }
            "--seed" => cli.par.seed = val("--seed")?.parse().map_err(|e| format!("--seed: {e}"))?,
            "--samples" => cli.par.samples = val("--samples")?.parse().map_err(|e| format!("--samples: {e}"))?,
            "--profile" => cli.profile = val("--profile")?,
            "--out" => cli.out = val("--out")?,
            "--balance" => cli.balance = Some(val("--balance")?),
            "-h" | "--help" => {
                return Err("uso: cebolla-sim [--days N] [--sessions-per-day N] [--session-min N] [--seed S] \
                    [--samples N] [--profile casual|medio|experto|solo-gimnasio|todos] [--out ruta.md] [--balance ruta.toml]"
                    .into());
            }
            other => return Err(format!("argumento desconocido: {other}")),
        }
    }
    if cli.par.days == 0 || cli.par.sessions_per_day == 0 || cli.par.session_min <= 0.0 || cli.par.samples == 0 {
        return Err("days, sessions-per-day, session-min y samples deben ser > 0".into());
    }
    Ok(cli)
}

fn main() -> ExitCode {
    let cli = match parse() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let cfg = match &cli.balance {
        None => cebolla_core::Config::default(),
        Some(path) => match std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|t| cebolla_core::Config::from_toml_str(&t))
        {
            Ok(c) => c,
            Err(e) => {
                eprintln!("balance inválido ({path}): {e}");
                return ExitCode::from(2);
            }
        },
    };
    let all = profiles();
    let chosen: Vec<_> =
        if cli.profile == "todos" { all } else { all.into_iter().filter(|p| p.key == cli.profile).collect() };
    if chosen.is_empty() {
        eprintln!("perfil desconocido: {}", cli.profile);
        return ExitCode::from(2);
    }
    let t0 = std::time::Instant::now();
    // Un hilo por perfil: cada simulación es independiente y determinista.
    let outcomes: Vec<Outcome> = std::thread::scope(|s| {
        let handles: Vec<_> = chosen
            .iter()
            .map(|p| {
                let (par, cfg) = (cli.par, &cfg);
                s.spawn(move || sim::simulate(p, par, cfg))
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("hilo de simulación")).collect()
    });
    let md = report::render(&outcomes, &cli.par, cli.balance.as_deref());
    if let Some(dir) = std::path::Path::new(&cli.out).parent()
        && !dir.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&cli.out, md) {
        eprintln!("no se pudo escribir {}: {e}", cli.out);
        return ExitCode::FAILURE;
    }
    println!("informe escrito en {} ({:.1} s)", cli.out, t0.elapsed().as_secs_f64());
    ExitCode::SUCCESS
}
