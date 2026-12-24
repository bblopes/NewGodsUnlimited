//! `ngu-placa`: roda baterias da Placa de Petri sem tela (V13.3.1).
//!
//! ```text
//! ngu-placa rodar <bateria.json> [--ate TICK] [--saida PASTA] [--threads N]
//!                  [--limite-min MIN] [--nota TEXTO]
//! ngu-placa conferir <bateria.json> [--ate TICK]   só imprime o hash de cada placa
//! ngu-placa exemplo                                imprime uma bateria de exemplo
//! ngu-placa acordado [--limite-min MIN]            só segura o Windows acordado
//! ```
//!
//! O log de execução sai no mesmo formato do .exe (ver `laboratorio::registro`),
//! então o Claude lê do mesmo jeito uma bateria rodada aqui ou na interface.
//!
//! V13.5.1: `--limite-min` encerra a bateria por tempo (as máquinas do GitHub
//! param em 6 h) e grava o log parcial com `encerrado_por: "tempo"`; `--nota`
//! vai para o log (por exemplo, qual execução do GitHub rodou a bateria).
//!
//! V13.6.5: enquanto roda, pede ao Windows para não suspender (`acordado`).

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use new_gods_unlimited::laboratorio::bateria::{self, Bateria};
use new_gods_unlimited::laboratorio::registro::{self, Evento, Execucao};
use serde_json::json;

const VERSAO: &str = env!("CARGO_PKG_VERSION");
const AJUDA: &str = "uso:
  ngu-placa rodar <bateria.json> [--ate TICK] [--saida PASTA] [--threads N]
                   [--limite-min MIN] [--nota TEXTO]
  ngu-placa conferir <bateria.json> [--ate TICK]
  ngu-placa exemplo
  ngu-placa acordado [--limite-min MIN]   segura o Windows acordado (padrão 690 min)";

struct Opcoes {
    comando: String,
    arquivo: Option<PathBuf>,
    ate: Option<u64>,
    saida: PathBuf,
    threads: Option<usize>,
    limite_min: Option<f64>,
    nota: String,
}

fn ler_opcoes() -> Result<Opcoes, String> {
    let mut args = std::env::args().skip(1);
    let comando = args.next().ok_or(AJUDA)?;
    let mut o = Opcoes { comando, arquivo: None, ate: None, saida: PathBuf::from("execucoes"), threads: None, limite_min: None, nota: String::new() };
    while let Some(a) = args.next() {
        match a.as_str() {
            "--ate" => o.ate = Some(args.next().and_then(|v| v.replace(['.', '_'], "").parse().ok()).ok_or("--ate precisa de um número")?),
            "--saida" => o.saida = PathBuf::from(args.next().ok_or("--saida precisa de uma pasta")?),
            "--threads" => o.threads = Some(args.next().and_then(|v| v.parse().ok()).ok_or("--threads precisa de um número")?),
            "--limite-min" => o.limite_min = Some(args.next().and_then(|v| v.replace(',', ".").parse().ok()).filter(|m: &f64| *m > 0.0).ok_or("--limite-min precisa de um número de minutos")?),
            "--nota" => o.nota = args.next().ok_or("--nota precisa de um texto")?,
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
    if o.comando == "acordado" {
        // V13.6.5: para quando as baterias rodam fora do Windows (VM Linux):
        // o agendador do Windows abre isto no começo do dia de trabalho e o
        // PC não dorme até o fim (padrão: 7h30 + 11h30 = 19h).
        let minutos = o.limite_min.unwrap_or(690.0);
        let _acordado = new_gods_unlimited::acordado::Segurar::sistema();
        if new_gods_unlimited::acordado::reinicio_pendente() {
            eprintln!("aviso: o Windows Update tem um reinício pendente");
        }
        println!("Windows acordado por {minutos} min (feche esta janela para soltar antes).");
        std::thread::sleep(std::time::Duration::from_secs_f64(minutos * 60.0));
        return Ok(());
    }
    if o.comando != "rodar" && o.comando != "conferir" {
        return Err(AJUDA.into());
    }
    // V13.6.5: o Windows não suspende enquanto a bateria roda.
    let _acordado = new_gods_unlimited::acordado::Segurar::sistema();
    if new_gods_unlimited::acordado::reinicio_pendente() {
        eprintln!("aviso: o Windows Update tem um reinício pendente; ele pode reiniciar o PC no meio da bateria");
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
    let mut placas = bat.montar(&genoma)?;
    eprintln!("{}: {} placas até o tick {}", bat.nome, placas.len(), ate);
    let mut ultimo = Instant::now();
    let limite = o.limite_min.map(|m| std::time::Duration::from_secs_f64(m * 60.0));
    let mut estourou = false;
    bateria::rodar_ate(&mut placas, ate, |tick| {
        if limite.is_some_and(|l| relogio.elapsed() >= l) {
            estourou = true;
            eprintln!("  limite de tempo no tick {tick}: encerrando e gravando o log parcial");
            return false;
        }
        if ultimo.elapsed().as_secs() >= 5 {
            ultimo = Instant::now();
            let tps = tick as f64 / relogio.elapsed().as_secs_f64().max(1e-9);
            eprintln!("  tick {tick} ({:.0}%, {tps:.0} ticks/s por placa)", 100.0 * tick as f64 / ate as f64);
        }
        true
    });
    let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
    let encerrado_por = if estourou { "tempo" } else { "conclusao" };
    eventos.push(Evento::novo(tick, "encerrar", json!({ "por": encerrado_por, "ate_tick": ate })));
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
        encerrado_por: encerrado_por.into(),
        nota: o.nota.clone(),
    };
    let pasta = registro::gravar(&o.saida, &bat, &placas, &eventos, &execucao).map_err(|e| e.to_string())?;
    println!("log: {}", pasta.display());
    Ok(())
}
