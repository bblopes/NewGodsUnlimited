//! Experimento de secas sem interface (V6, "Doomsday Protocol").
//!
//! Roda a simulação com os parâmetros da sessão do Bruno de 28/11 e aplica
//! secas automáticas: o sol cai para `--sol-seca` quando a população passa de
//! `--inicio-celulas` e volta quando os fitos caem abaixo de `--fim-fitos` ou
//! as células abaixo de `--fim-celulas`. Entre secas há um descanso mínimo.
//!
//! Saída em texto (stdout), uma linha JSON por registro, com prefixo:
//!   `T {...}` telemetria · `E {...}` evento · `G {...}` rede média (fotografia)
//!
//! Exemplo: `cargo run --release --bin experimento_secas -- --minutos 60`

use std::{collections::HashMap, env, time::Instant};

use macroquad::prelude::Vec2;

use new_gods_unlimited::{
    environment::{
        flow::{FlowField, FlowPreset},
        map::MapDefinition,
    },
    simulation::{
        brain::SLOT_COUNT,
        genome::Genome,
        world::{
            AntiCrammingConfig, SunSettings, World, DEFAULT_MEMBRANE_DECAY, DEFAULT_MEMBRANE_KNEE,
            DEFAULT_MEMBRANE_REGEN, DEFAULT_MEMBRANE_TENSION,
        },
    },
};

const SLOT_LABELS: [&str; SLOT_COUNT] = [
    "V<", "V>", "V^", "Vv", "Cx", "Cy", "En", "+1", "Ct", "PG", "PGx", "PGy", "P1", "P1x", "P1y",
    "P2", "P2x", "P2y", "P3", "P3x", "P3y", "Fx", "Fy", "PF", "PFx", "PFy", "Id", "I0", "I1", "I2", "I3",
    "I4", "I5", "I6", "I7", "I8", "I9", "I10", "I11", "I12", "I13", "I14", "I15", "T1", "T2", "T3",
    "←", "→", "↑", "↓", "Rep", "Fag", "EG", "E1", "E2", "E3", "Doar",
];

struct Opcoes {
    seed: u64,
    minutos: f64,
    ticks_max: u64,
    celulas: usize,
    inicio_celulas: usize,
    fim_fitos: usize,
    fim_celulas: usize,
    sol_seca: f32,
    descanso: u64,
    amostra: u64,
    foto_periodica: u64,
}

fn ler_opcoes() -> Opcoes {
    let mut o = Opcoes {
        seed: 847_291_530,
        minutos: 60.0,
        ticks_max: 50_000_000,
        celulas: 20,
        inicio_celulas: 80,
        fim_fitos: 200,
        fim_celulas: 10,
        sol_seca: 0.0,
        descanso: 30_000,
        amostra: 2_000,
        foto_periodica: 200_000,
    };
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i + 1 < args.len() {
        let v = &args[i + 1];
        match args[i].as_str() {
            "--seed" => o.seed = v.parse().unwrap_or(o.seed),
            "--minutos" => o.minutos = v.parse().unwrap_or(o.minutos),
            "--ticks" => o.ticks_max = v.parse().unwrap_or(o.ticks_max),
            "--celulas" => o.celulas = v.parse().unwrap_or(o.celulas),
            "--inicio-celulas" => o.inicio_celulas = v.parse().unwrap_or(o.inicio_celulas),
            "--fim-fitos" => o.fim_fitos = v.parse().unwrap_or(o.fim_fitos),
            "--fim-celulas" => o.fim_celulas = v.parse().unwrap_or(o.fim_celulas),
            "--sol-seca" => o.sol_seca = v.parse().unwrap_or(o.sol_seca),
            "--descanso" => o.descanso = v.parse().unwrap_or(o.descanso),
            "--amostra" => o.amostra = v.parse().unwrap_or(o.amostra),
            "--foto" => o.foto_periodica = v.parse().unwrap_or(o.foto_periodica),
            _ => {}
        }
        i += 2;
    }
    o
}

// Parâmetros da sessão de 28/11 (estado às 21:18, depois da 2ª cortada).
const EMISSAO: f32 = 0.005;
const VIDA_FITO: u32 = 3_210;
const ENERGIA_FITO: f32 = 67.0;
const MENTAL: f32 = 0.000_2;
const MIN_REPRO: f32 = 1_106.0;
const LIMITE: f32 = 20_000.0;
const FITO_GERACAO: f32 = 0.4;
const FITO_LIMITE: f32 = 26.0;
const FITO_FLIP: f32 = 0.02;
const SOL_NORMAL: f32 = 0.15;
const SOL_BASAL: f32 = 0.1;
const SOL_LIMIAR: f32 = 0.16;
const CORRENTE: f32 = 0.02;
const AC_DISTANCIA: f32 = 28.0;

fn sol(intensidade: f32) -> SunSettings {
    SunSettings { basal: SOL_BASAL, intensity: intensidade, threshold: SOL_LIMIAR }
}

fn novo_mundo(seed: u64, celulas: usize) -> World {
    let mut estado = seed ^ 0xF0DE_5EED_A11C_E5u64;
    let base = Genome::baseline();
    let fundadores: Vec<Genome> =
        (0..celulas.max(1)).map(|_| Genome::mutated_from(&base, &mut estado)).collect();
    let mut w = World::new_with_founder_genomes(seed, celulas, MapDefinition::default(), &fundadores);
    w.set_phytoplankton_reproduction_rate(FITO_GERACAO);
    w.set_phytoplankton_genetics(FITO_LIMITE, FITO_FLIP);
    w.set_membrane_settings(
        DEFAULT_MEMBRANE_KNEE,
        DEFAULT_MEMBRANE_DECAY,
        DEFAULT_MEMBRANE_REGEN,
        DEFAULT_MEMBRANE_TENSION,
    );
    w.sun = sol(SOL_NORMAL);
    w.set_anti_cramming(AntiCrammingConfig { enabled: true, force: 1.0, exclusion_distance: AC_DISTANCIA });
    w.reproduction_minimum = MIN_REPRO;
    w.organisms.clear();
    // Aquecimento sem células, com o começo da sessão (sol 1,0, emissão 0,12),
    // até o fitoplâncton chegar a ~5 mil, como estava quando o Bruno inseriu
    // as Baseline.
    w.sun = sol(1.0);
    let fluxo = FlowField::new(seed).with_preset(FlowPreset::Whirlpool).with_intensity(CORRENTE);
    let mut n = 0;
    while w.food.len() < 5_000 && n < 300_000 {
        w.tick(&fluxo, 0.12, 0.12, 600, 50.0, MENTAL, MIN_REPRO, LIMITE);
        n += 1;
    }
    w.sun = sol(SOL_NORMAL);
    semear(&mut w, celulas, seed);
    w
}

/// Insere `n` Baseline (cada uma com uma rodada de mutação) perto do centro.
fn semear(w: &mut World, n: usize, seed: u64) -> usize {
    let base = Genome::baseline();
    let mut estado = seed ^ 0x5EED_BA5E ^ w.tick;
    let mut postas = 0;
    let mut tentativas = 0;
    while postas < n && tentativas < 10_000 {
        tentativas += 1;
        estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let a = ((estado >> 33) as f32 / (1u64 << 31) as f32) * std::f32::consts::TAU;
        estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r = ((estado >> 33) as f32 / (1u64 << 31) as f32) * 1_500.0;
        let pos = Vec2::new(6_400.0 + r * a.cos(), 3_600.0 + r * a.sin());
        if w.insert_organism_with_genome_at(pos, Genome::mutated_from(&base, &mut estado)) {
            postas += 1;
        }
    }
    postas
}

fn ganho_gasto(w: &World) -> (f64, f64) {
    let l = &w.ledger;
    (
        l.food + l.prey,
        l.basal + l.swim + l.mental + l.pheromone + l.food_sensor + l.senescence + l.suction + l.donation_cost,
    )
}

/// Rede média: para cada ligação (origem → destino), a fração das células que
/// a têm e o peso médio entre elas. Só ligações presentes em ≥ 10% das células.
fn fotografia(w: &World, rotulo: &str, seca: u32, relogio: f64) {
    let n = w.organisms.len();
    if n == 0 {
        println!("G {{\"tick\":{},\"rotulo\":\"{rotulo}\",\"celulas\":0}}", w.tick);
        return;
    }
    let mut soma: HashMap<(usize, usize), (u32, f32)> = HashMap::new();
    let mut total_ligacoes = 0usize;
    let mut energia = 0.0f64;
    let mut geracao = 0u64;
    for o in &w.organisms {
        let mut vistas = std::collections::HashSet::new();
        let con = o.genome.decode_connections();
        total_ligacoes += con.len();
        energia += o.energy as f64;
        geracao += o.generation as u64;
        let mut por_par: HashMap<(usize, usize), f32> = HashMap::new();
        for c in &con {
            *por_par.entry((c.source, c.destination)).or_default() += c.weight;
        }
        for (par, peso) in por_par {
            if vistas.insert(par) {
                let e = soma.entry(par).or_default();
                e.0 += 1;
                e.1 += peso;
            }
        }
    }
    let mut ligacoes: Vec<String> = soma
        .iter()
        .filter(|(_, (c, _))| *c as f32 / n as f32 >= 0.10)
        .map(|((s, d), (c, p))| {
            format!(
                "[\"{}\",\"{}\",{:.3},{:.3}]",
                SLOT_LABELS[*s],
                SLOT_LABELS[*d],
                *c as f32 / n as f32,
                p / *c as f32
            )
        })
        .collect();
    ligacoes.sort();
    println!(
        "G {{\"tick\":{},\"relogio_s\":{relogio:.1},\"rotulo\":\"{rotulo}\",\"seca\":{seca},\"celulas\":{n},\"ligacoes_por_celula\":{:.2},\"energia_media\":{:.1},\"geracao_media\":{:.1},\"rede\":[{}]}}",
        w.tick,
        total_ligacoes as f64 / n as f64,
        energia / n as f64,
        geracao as f64 / n as f64,
        ligacoes.join(",")
    );
}

fn main() {
    let o = ler_opcoes();
    let fluxo = FlowField::new(o.seed).with_preset(FlowPreset::Whirlpool).with_intensity(CORRENTE);
    let mut w = novo_mundo(o.seed, o.celulas);
    let inicio = Instant::now();
    let mut em_seca = false;
    let mut secas = 0u32;
    let mut fim_ultima = 0u64;
    let mut extincoes = 0u32;
    let mut ultimo_foto = 0u64;
    let (mut g0, mut c0) = ganho_gasto(&w);
    let mut t_amostra = Instant::now();
    let mut tick_amostra = w.tick;
    println!(
        "E {{\"tick\":0,\"tipo\":\"inicio\",\"resumo\":\"seed {} · {} Baseline · sol {SOL_NORMAL} · seca: sol {} quando células ≥ {}, fim com fitos ≤ {} ou células ≤ {}, descanso {} ticks\"}}",
        o.seed, o.celulas, o.sol_seca, o.inicio_celulas, o.fim_fitos, o.fim_celulas, o.descanso
    );
    fotografia(&w, "inicio", 0, 0.0);
    loop {
        w.tick(&fluxo, EMISSAO, EMISSAO, VIDA_FITO, ENERGIA_FITO, MENTAL, MIN_REPRO, LIMITE);
        if w.tick % o.amostra != 0 {
            continue;
        }
        let relogio = inicio.elapsed().as_secs_f64();
        let celulas = w.organisms.len();
        let fitos = w.food.len();
        let (g, c) = ganho_gasto(&w);
        let roi = if c - c0 > 0.0 { (g - g0) / (c - c0) } else { 0.0 };
        g0 = g;
        c0 = c;
        let tps = (w.tick - tick_amostra) as f64 / t_amostra.elapsed().as_secs_f64().max(1e-6);
        t_amostra = Instant::now();
        tick_amostra = w.tick;
        let energia = if celulas > 0 {
            w.organisms.iter().map(|x| x.energy as f64).sum::<f64>() / celulas as f64
        } else {
            0.0
        };
        let ger_max = w.organisms.iter().map(|x| x.generation).max().unwrap_or(0);
        println!(
            "T {{\"tick\":{},\"relogio_s\":{relogio:.1},\"celulas\":{celulas},\"fitos\":{fitos},\"roi\":{roi:.3},\"energia\":{energia:.1},\"geracao_max\":{ger_max},\"tps\":{tps:.0},\"sol\":{:.2},\"seca\":{}}}",
            w.tick,
            w.sun.intensity,
            if em_seca { secas } else { 0 }
        );

        if celulas == 0 {
            extincoes += 1;
            println!("E {{\"tick\":{},\"relogio_s\":{relogio:.1},\"tipo\":\"extincao\",\"resumo\":\"extinção nº {extincoes}; recomeça com {} Baseline\"}}", w.tick, o.celulas);
            if extincoes > 30 {
                println!("E {{\"tick\":{},\"tipo\":\"fim\",\"resumo\":\"abortado: mais de 30 extinções\"}}", w.tick);
                break;
            }
            w.sun = sol(SOL_NORMAL);
            semear(&mut w, o.celulas, o.seed.wrapping_add(extincoes as u64));
            let (a, b) = ganho_gasto(&w);
            g0 = a;
            c0 = b;
            em_seca = false;
            fim_ultima = w.tick;
        } else if em_seca {
            if fitos <= o.fim_fitos || celulas <= o.fim_celulas {
                fotografia(&w, &format!("seca-{secas}-fim"), secas, relogio);
                w.sun = sol(SOL_NORMAL);
                em_seca = false;
                fim_ultima = w.tick;
                println!("E {{\"tick\":{},\"relogio_s\":{relogio:.1},\"tipo\":\"seca_fim\",\"seca\":{secas},\"antes\":{},\"depois\":{SOL_NORMAL},\"resumo\":\"fim da seca {secas}: {celulas} células, {fitos} fitos\"}}", w.tick, o.sol_seca);
            }
        } else if celulas >= o.inicio_celulas && w.tick.saturating_sub(fim_ultima) >= o.descanso {
            secas += 1;
            fotografia(&w, &format!("seca-{secas}-inicio"), secas, relogio);
            w.sun = sol(o.sol_seca);
            em_seca = true;
            println!("E {{\"tick\":{},\"relogio_s\":{relogio:.1},\"tipo\":\"seca_inicio\",\"seca\":{secas},\"antes\":{SOL_NORMAL},\"depois\":{},\"resumo\":\"seca {secas}: {celulas} células, {fitos} fitos\"}}", w.tick, o.sol_seca);
        }
        if w.tick - ultimo_foto >= o.foto_periodica {
            fotografia(&w, "periodica", secas, relogio);
            ultimo_foto = w.tick;
        }
        if relogio >= o.minutos * 60.0 || w.tick >= o.ticks_max {
            fotografia(&w, "fim", secas, relogio);
            println!("E {{\"tick\":{},\"relogio_s\":{relogio:.1},\"tipo\":\"fim\",\"resumo\":\"{secas} secas, {extincoes} extinções\"}}", w.tick);
            break;
        }
    }
}
