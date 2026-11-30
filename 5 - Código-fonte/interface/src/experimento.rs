//! Experimento sem interface do protocolo de pressão (para o CI).
//!
//! `new_gods_unlimited_interface.exe --experimento-pressao <saida.txt> <config> <seeds> <minutos> <ticks>`
//!
//! Usa exatamente o mesmo `make_world`, as mesmas condições de abertura
//! (`padrao`) e o mesmo `pressao.rs` do programa. Cada seed roda numa thread.
//! Linhas: `T {...}` amostra, `E {...}` evento, `R {...}` resumo da run.

use std::fmt::Write as _;
use std::io::Write as _;
use std::time::Instant;

use new_gods_unlimited::simulation::genome::Genome;

use crate::engine::{make_world, EnvSettings};
use crate::padrao;
use crate::pressao::{Acao, Pressao, AMOSTRA_TICKS};

#[derive(Clone)]
struct Config {
    nome: String,
    ligado: bool,
    janela: f32,
    janelas: f32,
    tolerancia: f32,
    sobrevivem: f32,
    freio: f32,
    /// Regra extra em teste: religa se as células caírem abaixo desta fração
    /// das células do desligamento (0 = sem a regra).
    queda_celulas: f32,
}

fn config(nome: &str) -> Config {
    let base = Config { nome: nome.to_owned(), ligado: true, janela: 100_000.0, janelas: 4.0, tolerancia: 0.25, sobrevivem: 0.5, freio: 10.0, queda_celulas: 0.0 };
    match nome {
        "controle" => Config { ligado: false, ..base },
        "bruno" => Config { janela: 10_000.0, janelas: 2.0, tolerancia: 0.30, sobrevivem: 0.70, freio: 71.0, ..base },
        "padrao80" => Config { sobrevivem: 0.80, ..base },
        "queda70" => Config { queda_celulas: 0.70, ..base },
        "curto_queda" => Config { janela: 20_000.0, janelas: 3.0, sobrevivem: 0.70, queda_celulas: 0.70, ..base },
        "curto90" => Config { janela: 20_000.0, janelas: 3.0, sobrevivem: 0.90, ..base },
        "curto_queda85" => Config { janela: 20_000.0, janelas: 3.0, sobrevivem: 0.70, queda_celulas: 0.85, ..base },
        _ => base,
    }
}

fn rodar_seed(cfg: &Config, seed: u64, minutos: f64, ticks_max: u64) -> String {
    let mut out = String::new();
    let mut env: EnvSettings = padrao::env();
    let mut init = padrao::init();
    init.seed = seed.to_string();
    env.pressure_on = cfg.ligado;
    env.stab_window = cfg.janela;
    env.stab_windows = cfg.janelas;
    env.stab_tolerance = cfg.tolerancia;
    env.pressure_survive = cfg.sobrevivem;
    env.pressure_brake = cfg.freio;
    let env = env.sanitized();
    let mapa = padrao::mapa();
    let mut world = make_world(&init, &env, &mapa, &Genome::baseline());
    let flow = env.flow_field(init.seed());
    let regras = env.pressure_rules();
    let mut p = Pressao::new(world.tick);
    let inicio = Instant::now();
    let mut celulas_no_corte = 0usize;
    let mut extincao: Option<u64> = None;
    let mut min_pos = usize::MAX;
    let mut viu_celulas = false;
    let _ = writeln!(out, "E {{\"seed\":{seed},\"config\":\"{}\",\"tipo\":\"inicio\"}}", cfg.nome);
    loop {
        world.tick(&flow, env.emission, env.emission, env.lifetime, env.food_energy, env.mental, env.min_repro, env.limit);
        let tick = world.tick;
        if tick % AMOSTRA_TICKS != 0 {
            continue;
        }
        let cel = world.organisms.len();
        let fit = world.food.len();
        if cel > 0 {
            viu_celulas = true;
        }
        if viu_celulas && !world.warming_up() {
            min_pos = min_pos.min(cel);
        }
        let mut ligado = env.pressure_on;
        // Regra extra: queda das células durante o sol desligado.
        if p.sol_desligado && cfg.queda_celulas > 0.0 && (cel as f32) < celulas_no_corte as f32 * cfg.queda_celulas {
            ligado = false;
        }
        let pos_aquecimento = !world.warming_up();
        if pos_aquecimento {
            match p.amostra(tick, cel, fit, &regras, ligado) {
                Some(Acao::Desligar) => {
                    world.sun.intensity = 0.0;
                    celulas_no_corte = cel;
                    let _ = writeln!(out, "E {{\"seed\":{seed},\"tick\":{tick},\"tipo\":\"desliga\",\"celulas\":{cel},\"fitos\":{fit}}}");
                }
                Some(Acao::Religar(m)) => {
                    world.sun = env.sun();
                    let motivo = if m == "protocolo desligado" { "queda_celulas".to_owned() } else { m };
                    let _ = writeln!(out, "E {{\"seed\":{seed},\"tick\":{tick},\"tipo\":\"religa\",\"motivo\":\"{motivo}\",\"celulas\":{cel},\"fitos\":{fit}}}");
                }
                None => {}
            }
        }
        if viu_celulas && cel == 0 && extincao.is_none() && pos_aquecimento {
            extincao = Some(tick);
            let _ = writeln!(out, "E {{\"seed\":{seed},\"tick\":{tick},\"tipo\":\"extincao\"}}");
        }
        if tick % 5_000 == 0 {
            let e = if cel > 0 { world.organisms.iter().map(|o| o.energy as f64).sum::<f64>() / cel as f64 } else { 0.0 };
            let _ = writeln!(out, "T {{\"seed\":{seed},\"tick\":{tick},\"celulas\":{cel},\"fitos\":{fit},\"energia\":{e:.0},\"sol\":{:.2},\"s\":{:.0}}}", world.sun.intensity, inicio.elapsed().as_secs_f64());
        }
        if extincao.is_some() || inicio.elapsed().as_secs_f64() > minutos * 60.0 || tick >= ticks_max {
            break;
        }
    }
    let cortes = p.cortes.len();
    let _ = writeln!(
        out,
        "R {{\"seed\":{seed},\"config\":\"{}\",\"tick_final\":{},\"celulas_final\":{},\"desligamentos\":{cortes},\"extincao\":{},\"min_celulas\":{},\"segundos\":{:.0}}}",
        cfg.nome,
        world.tick,
        world.organisms.len(),
        extincao.map(|t| t.to_string()).unwrap_or("null".into()),
        if min_pos == usize::MAX { 0 } else { min_pos },
        inicio.elapsed().as_secs_f64()
    );
    out
}

pub fn rodar(args: &[String]) {
    let saida = args.first().cloned().unwrap_or_else(|| "experimento.txt".into());
    let cfg = config(args.get(1).map(String::as_str).unwrap_or("padrao"));
    let seeds: Vec<u64> = args.get(2).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![847_291_530]);
    let minutos: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(40.0);
    let ticks: u64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(3_000_000);
    let threads: Vec<_> = seeds
        .into_iter()
        .map(|seed| {
            let c = cfg.clone();
            std::thread::spawn(move || rodar_seed(&c, seed, minutos, ticks))
        })
        .collect();
    let mut texto = String::new();
    for t in threads {
        texto.push_str(&t.join().unwrap_or_else(|_| "E {\"tipo\":\"panico\"}\n".into()));
    }
    if let Ok(mut f) = std::fs::File::create(&saida) {
        let _ = f.write_all(texto.as_bytes());
    }
}
