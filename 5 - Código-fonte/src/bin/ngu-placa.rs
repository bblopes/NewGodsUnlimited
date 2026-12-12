//! `ngu-placa`: roda baterias da Placa de Petri sem tela (V13.3.1).
//!
//! ```text
//! ngu-placa rodar <bateria.json> [--ate TICK] [--saida PASTA] [--threads N]
//! ngu-placa conferir <bateria.json> [--ate TICK]   só imprime o hash de cada placa
//! ngu-placa exemplo                                imprime uma bateria de exemplo
//! ```
//!
//! O log de execução sai no mesmo formato do .exe (ver `laboratorio::registro`),
//! então o Claude lê do mesmo jeito uma bateria rodada aqui ou na interface.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use new_gods_unlimited::laboratorio::bateria::{self, Bateria};
use new_gods_unlimited::laboratorio::registro::{self, Evento, Execucao};
use serde_json::json;

const VERSAO: &str = env!("CARGO_PKG_VERSION");
const AJUDA: &str = "uso:
  ngu-placa rodar <bateria.json> [--ate TICK] [--saida PASTA] [--threads N]
  ngu-placa conferir <bateria.json> [--ate TICK]
  ngu-placa exemplo";

struct Opcoes {
    comando: String,
    arquivo: Option<PathBuf>,
    ate: Option<u64>,
    saida: PathBuf,
    threads: Option<usize>,
}

fn ler_opcoes() -> Result<Opcoes, String> {
    let mut args = std::env::args().skip(1);
    let comando = args.next().ok_or(AJUDA)?;
    let mut o = Opcoes { comando, arquivo: None, ate: None, saida: PathBuf::from("execucoes"), threads: None };
    while let Some(a) = args.next() {
        match a.as_str() {
            "--ate" => o.ate = Some(args.next().and_then(|v| v.replace(['.', '_'], "").parse().ok()).ok_or("--ate precisa de um número")?),
            "--saida" => o.saida = PathBuf::from(args.next().ok_or("--saida precisa de uma pasta")?),
            "--threads" => o.threads = Some(args.next().and_then(|v| v.parse().ok()).ok_or("--threads precisa de um número")?),
            "-h" | "--help" => return Err(AJUDA.into()),
            _ if o.arquivo.is_none() && !a.starts_with("--") => o.arquivo = Some(PathBuf::from(a)),
            _ => return Err(format!("opção desconhecida: {a}\n{AJUDA}")),
        }
    }
    Ok(o)
}

fn main() -> ExitCode {
    match executar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn executar() -> Result<(), String> {
    let o = ler_opcoes()?;
    if o.comando == "exemplo" {
        println!("{}", bateria::exemplo().texto());
        return Ok(());
    }
    if o.comando != "rodar" && o.comando != "conferir" {
        return Err(AJUDA.into());
    }
    if let Some(n) = o.threads {
        rayon::ThreadPoolBuilder::new().num_threads(n).build_global().map_err(|e| e.to_string())?;
    }
    let caminho = o.arquivo.clone().ok_or(AJUDA)?;
    let texto = std::fs::read_to_string(&caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
    let mut bat = Bateria::ler(&texto)?;
    let genoma = bat.genoma()?;
    // O log guarda o genoma: a bateria roda igual em qualquer máquina.
    bat.experimento.genoma = Some(bateria::genoma_em_hex(&genoma));
    let ate = o.ate.or(bat.conclusao.ate_tick).ok_or("a bateria não tem ponto de conclusão: use --ate TICK")?;

    let inicio = registro::agora_unix_ms();
    let relogio = Instant::now();
    let mut eventos = vec![Evento::novo(0, "montar", json!({ "placas": bat.experimento.placas.len(), "ate_tick": ate }))];
    let mut placas = bat.montar(&genoma);
    eprintln!("{}: {} placas até o tick {}", bat.nome, placas.len(), ate);
    let mut ultimo = Instant::now();
    bateria::rodar_ate(&mut placas, ate, |tick| {
        if ultimo.elapsed().as_secs() >= 5 {
            ultimo = Instant::now();
            let tps = tick as f64 / relogio.elapsed().as_secs_f64().max(1e-9);
            eprintln!("  tick {tick} ({:.0}%, {tps:.0} ticks/s por placa)", 100.0 * tick as f64 / ate as f64);
        }
        true
    });
    let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
    eventos.push(Evento::novo(tick, "encerrar", json!({ "por": "conclusao" })));
    eprintln!("  pronto em {:.1} s", relogio.elapsed().as_secs_f64());

    for (i, p) in placas.iter().enumerate() {
        println!("placa {:02}  seed {:<22} vivas {:>5}  hash {}", i + 1, p.seed, p.world.organisms.len(), p.hash_do_estado());
    }
    if o.comando == "conferir" {
        return Ok(());
    }
    let execucao = Execucao {
        programa: "ngu-placa".into(),
        versao: VERSAO.into(),
        inicio_unix_ms: inicio,
        encerrado_por: "conclusao".into(),
        nota: String::new(),
    };
    let pasta = registro::gravar(&o.saida, &bat, &placas, &eventos, &execucao).map_err(|e| e.to_string())?;
    println!("log: {}", pasta.display());
    Ok(())
}
