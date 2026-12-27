use std::env;
use std::fs::File;
use std::io::{self, BufReader};
use tokengate_compressor::compress_reader;
use tokengate_router::{route_request, RouterPolicy};

struct CliArgs {
    input_path: Option<String>,
    cheap_model: String,
    strong_model: String,
    max_cheap_tokens: usize,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut args = env::args().skip(1);
    let mut cfg = CliArgs {
        input_path: None,
        cheap_model: "fast-small".to_string(),
        strong_model: "strong-main".to_string(),
        max_cheap_tokens: 500,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--input" => {
                cfg.input_path = Some(
                    args.next()
                        .ok_or_else(|| "--input requiere una ruta".to_string())?,
                );
            }
            "--cheap-model" => {
                cfg.cheap_model = args
                    .next()
                    .ok_or_else(|| "--cheap-model requiere un valor".to_string())?;
            }
            "--strong-model" => {
                cfg.strong_model = args
                    .next()
                    .ok_or_else(|| "--strong-model requiere un valor".to_string())?;
            }
            "--max-tokens" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "--max-tokens requiere un número".to_string())?;
                cfg.max_cheap_tokens = raw
                    .parse::<usize>()
                    .map_err(|_| format!("--max-tokens inválido: '{raw}'"))?;
            }
            "--help" | "-h" => {
                return Err(
                    "Uso: tokengate-cli [--input <archivo>] [--cheap-model <id>] [--strong-model <id>] [--max-tokens <n>]"
                        .to_string(),
                );
            }
            other => {
                return Err(format!("flag desconocida: '{other}'"));
            }
        }
    }

    Ok(cfg)
}

fn main() {
    let cfg = match parse_args() {
        Ok(cfg) => cfg,
        Err(msg) if msg.starts_with("Uso:") => {
            eprintln!("{msg}");
            return;
        }
        Err(msg) => {
            eprintln!("Error: {msg}");
            std::process::exit(2);
        }
    };

    let report = match cfg.input_path {
        Some(path) => {
            let file = File::open(&path).expect("no se pudo abrir el archivo de entrada");
            compress_reader(BufReader::new(file)).expect("error leyendo el archivo")
        }
        None => {
            let stdin = io::stdin();
            compress_reader(stdin.lock()).expect("error leyendo stdin")
        }
    };

    let remaining_tokens = report.output.len() / 4;

    let policy = RouterPolicy {
        cheap_model: cfg.cheap_model,
        strong_model: cfg.strong_model,
        max_cheap_tokens: cfg.max_cheap_tokens,
    };

    let decision = route_request(&report.output, remaining_tokens, &policy);

    println!(
        "{{\"original_lines\":{},\"compressed_lines\":{},\"estimated_tokens_saved\":{},\"model\":\"{}\",\"fallback\":{},\"reason\":\"{}\"}}",
        report.original_lines,
        report.compressed_lines,
        report.estimated_tokens_saved,
        decision.model,
        decision
            .fallback_model
            .map(|m| format!("\"{m}\""))
            .unwrap_or_else(|| "null".to_string()),
        decision.reason
    );
}
