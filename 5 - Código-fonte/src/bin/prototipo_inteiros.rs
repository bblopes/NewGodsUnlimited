//! Bancada isolada do estudo "Determinismo forte e inteiros" (Conversa 3 de 3
//! do paralelo de 06/12; integração prevista para a V13).
//!
//! Não toca no motor: lê, no máximo, um retrato do mundo (`--motor`). Mede
//! quatro coisas, cada uma contra a versão que o motor usa hoje:
//!
//! 1. sorteio por contador (`simulation/rng.rs`) × LCG atual;
//! 2. molas das colônias: par calculado uma vez em inteiros × cada fito
//!    somando os vizinhos em `f32` (versão atual, V9.4.0);
//! 3. PF por diferença em inteiros × recálculo completo em `f32`;
//! 4. feromônio das células por malha (desfoque separável, pirâmide) ×
//!    depósito gaussiano por emissora.
//!
//! Uso:
//!   cargo run --release --bin prototipo_inteiros              (dados sintéticos)
//!   cargo run --release --bin prototipo_inteiros -- --motor dados-de-teste/populacao-referencia.ecosrun
//!   cargo test --release --bin prototipo_inteiros
//!
//! Sem o motor (só std) também compila direto com
//!   rustc -O --edition 2024 --cfg prototipo_sem_motor src/bin/prototipo_inteiros.rs

#![allow(unexpected_cfgs)]
#![allow(dead_code)]

#[path = "../simulation/fixed.rs"]
mod fixed;
#[path = "../simulation/rng.rs"]
mod rng;

use std::time::Instant;

// ---------------------------------------------------------------------------
// Constantes copiadas do motor (world.rs e pheromone.rs da main de 06/12).
// ---------------------------------------------------------------------------

const WORLD_WIDTH: f32 = 12_800.0;
const WORLD_HEIGHT: f32 = 7_200.0;
const SPACING: f32 = 36.0;
const MAX_LINKS: usize = 6;
const SPRING: f32 = 0.035;
const RUPTURE: f32 = 1.6;
const COHESION_REFERENCE: f32 = 20.0;
const MEMBRANE_NODE_NEIGHBOURS: u8 = 5;
const MEMBRANE_TENSION: f32 = 0.03;
const REACH: f32 = SPACING * 1.6;

const FIELD_WIDTH: usize = 128;
const FIELD_HEIGHT: usize = 72;
const FIELD_CELLS: usize = FIELD_WIDTH * FIELD_HEIGHT;
const PHEROMONE_RANGE: f32 = 500.0;
const FOOD_PHEROMONE_PPM: f32 = 0.12;

// ---------------------------------------------------------------------------
// Dados
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
pub struct Fito {
    pub x: f32,
    pub y: f32,
    pub id: u32,
    pub colonia: u32,
    pub coesao: f32,
    pub pin: f32,
    pub links: [u32; MAX_LINKS],
    pub n_links: u8,
    pub no: bool,
}

impl Fito {
    #[inline(always)]
    fn ligados(&self) -> &[u32] {
        &self.links[..self.n_links as usize]
    }

    #[inline(always)]
    fn ligado_a(&self, id: u32) -> bool {
        self.ligados().contains(&id)
    }

    /// Miolo da colônia-geleia (V9.4.0): só conversa com os ligados.
    #[inline(always)]
    fn miolo(&self) -> bool {
        !self.no && self.n_links as usize >= MAX_LINKS
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Emissora {
    pub x: f32,
    pub y: f32,
    pub pg: f32,
    pub assinatura: (f32, f32),
    pub generico: f32,
}

pub struct Retrato {
    pub origem: String,
    /// Fitos ordenados por id (como `World::food`).
    pub fitos: Vec<Fito>,
    /// Peso das fontes de PF por casa da malha química (1 fito = 256), tick
    /// a tick, com uma fonte por fito.
    pub contagens: Vec<Vec<u32>>,
    /// Igual, mas como o motor faz (V6.0.2): uma fonte por colônia, no centro
    /// dela, mais o cheiro da biomassa. Só no retrato do motor.
    pub contagens_colonia: Option<Vec<Vec<u32>>>,
    pub emissoras: Vec<Emissora>,
    /// Tempo real (µs, mediana) de `PheromoneField::rebuild` só com as
    /// células, medido no motor (inclui paredes e linha de visão).
    pub feromonio_motor_us: Option<f64>,
}

/// Gerador simples e determinístico para os dados sintéticos.
struct Sorteio(u64);

impl Sorteio {
    fn u(&mut self) -> f32 {
        self.0 = rng::misturar(self.0.wrapping_add(0x9E37_79B9_7F4A_7C15));
        rng::para_unidade(self.0)
    }
}

/// Colônias em favo (hexágonos com espaçamento ~36), tamanhos variados, como a
/// sessão de ~5.400 fitos do relatório V9. Ligações com os vizinhos do favo.
pub fn retrato_sintetico(total: usize, ticks: usize, emissoras: usize) -> Retrato {
    let mut s = Sorteio(2026_12_06);
    let mut fitos: Vec<Fito> = Vec::with_capacity(total);
    let mut colonia = 0u32;
    // Centros das colônias.
    let mut centros: Vec<(f32, f32, u32)> = Vec::new();
    while fitos.len() < total {
        colonia += 1;
        let r = s.u();
        let tamanho = if r < 0.35 {
            1 + (s.u() * 6.0) as usize
        } else if r < 0.8 {
            20 + (s.u() * 80.0) as usize
        } else {
            150 + (s.u() * 350.0) as usize
        };
        let tamanho = tamanho.min(total - fitos.len());
        let raio = (tamanho as f32).sqrt() * SPACING * 0.6 + 60.0;
        let (cx, cy) = loop {
            let cx = 300.0 + s.u() * (WORLD_WIDTH - 600.0);
            let cy = 300.0 + s.u() * (WORLD_HEIGHT - 600.0);
            if centros.iter().all(|&(x, y, _)| (x - cx).hypot(y - cy) > raio + 150.0) || centros.len() > 400 {
                break (cx, cy);
            }
        };
        centros.push((cx, cy, colonia));
        // Espiral no favo: anel a anel.
        let mut posicoes: Vec<(i32, i32)> = vec![(0, 0)];
        let dirs = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];
        let mut anel = 1;
        while posicoes.len() < tamanho {
            let (mut q, mut rr) = (anel * dirs[4].0, anel * dirs[4].1);
            for d in dirs {
                for _ in 0..anel {
                    if posicoes.len() < tamanho {
                        posicoes.push((q, rr));
                    }
                    q += d.0;
                    rr += d.1;
                }
            }
            anel += 1;
        }
        let base = fitos.len();
        for &(q, rr) in &posicoes {
            let x = cx + SPACING * (q as f32 + rr as f32 * 0.5) + (s.u() - 0.5) * 6.0;
            let y = cy + SPACING * (rr as f32 * 0.866) + (s.u() - 0.5) * 6.0;
            fitos.push(Fito {
                x: x.clamp(1.0, WORLD_WIDTH - 1.0),
                y: y.clamp(1.0, WORLD_HEIGHT - 1.0),
                id: 0,
                colonia,
                coesao: s.u() * 40.0,
                pin: s.u() * 0.3,
                ..Fito::default()
            });
        }
        // Ligações do favo (vizinhos a ~36).
        for i in 0..posicoes.len() {
            for j in (i + 1)..posicoes.len() {
                let (qi, ri) = posicoes[i];
                let (qj, rj) = posicoes[j];
                let dq = qj - qi;
                let dr = rj - ri;
                let vizinho = matches!((dq, dr), (1, 0) | (-1, 0) | (0, 1) | (0, -1) | (1, -1) | (-1, 1));
                // Alguns buracos: 4% das ligações faltam.
                if vizinho && s.u() > 0.04 {
                    let (a, b) = (base + i, base + j);
                    if (fitos[a].n_links as usize) < MAX_LINKS && (fitos[b].n_links as usize) < MAX_LINKS {
                        let na = fitos[a].n_links as usize;
                        fitos[a].links[na] = (b + 1) as u32;
                        fitos[a].n_links += 1;
                        let nb = fitos[b].n_links as usize;
                        fitos[b].links[nb] = (a + 1) as u32;
                        fitos[b].n_links += 1;
                    }
                }
            }
        }
    }
    for (i, f) in fitos.iter_mut().enumerate() {
        f.id = (i + 1) as u32;
        f.no = (f.n_links as usize) < MAX_LINKS;
    }
    // Trajetória: colônias derivam devagar com a corrente; nascimentos e
    // mortes de ~0,2% por tick.
    let mut posicoes: Vec<(f32, f32, u32)> = fitos.iter().map(|f| (f.x, f.y, f.colonia)).collect();
    let velocidades: Vec<(f32, f32)> = (0..=colonia)
        .map(|_| {
            let a = s.u() * std::f32::consts::TAU;
            let v = 0.2 + s.u() * 0.8;
            (a.cos() * v, a.sin() * v)
        })
        .collect();
    let mut contagens = Vec::with_capacity(ticks);
    for _ in 0..ticks {
        for p in &mut posicoes {
            let (vx, vy) = velocidades[p.2 as usize];
            p.0 = (p.0 + vx + (s.u() - 0.5) * 0.4).clamp(0.0, WORLD_WIDTH - 0.01);
            p.1 = (p.1 + vy + (s.u() - 0.5) * 0.4).clamp(0.0, WORLD_HEIGHT - 0.01);
        }
        let mortes = (posicoes.len() as f32 * 0.002) as usize;
        for _ in 0..mortes {
            let i = (s.u() * posicoes.len() as f32) as usize % posicoes.len();
            posicoes.swap_remove(i);
        }
        for _ in 0..mortes {
            let i = (s.u() * posicoes.len() as f32) as usize % posicoes.len();
            let mut p = posicoes[i];
            p.0 = (p.0 + (s.u() - 0.5) * 70.0).clamp(0.0, WORLD_WIDTH - 0.01);
            p.1 = (p.1 + (s.u() - 0.5) * 70.0).clamp(0.0, WORLD_HEIGHT - 0.01);
            posicoes.push(p);
        }
        contagens.push(contar(posicoes.iter().map(|p| (p.0, p.1))));
    }
    let emissoras = emissoras_sinteticas(emissoras, 77);
    Retrato { origem: format!("sintético ({total} fitos em favo, {ticks} ticks)"), fitos, contagens, contagens_colonia: None, emissoras, feromonio_motor_us: None }
}

pub fn emissoras_sinteticas(n: usize, semente: u64) -> Vec<Emissora> {
    let mut s = Sorteio(semente);
    (0..n)
        .map(|_| {
            let a = s.u() * std::f32::consts::TAU;
            Emissora {
                x: s.u() * WORLD_WIDTH,
                y: s.u() * WORLD_HEIGHT,
                pg: 1.0 + s.u(),
                assinatura: (a.cos(), a.sin()),
                generico: if s.u() < 0.5 { 0.85 * s.u() } else { 0.0 },
            }
        })
        .collect()
}

pub fn casa_quimica(x: f32, y: f32) -> usize {
    let cx = (x / WORLD_WIDTH * FIELD_WIDTH as f32).floor().clamp(0.0, FIELD_WIDTH as f32 - 1.0) as usize;
    let cy = (y / WORLD_HEIGHT * FIELD_HEIGHT as f32).floor().clamp(0.0, FIELD_HEIGHT as f32 - 1.0) as usize;
    cy * FIELD_WIDTH + cx
}

/// Peso de um fito nas contagens (Q8: frações de fito, como o cheiro da
/// biomassa, viram inteiros).
pub const PESO_FITO: u32 = 256;

pub fn contar(posicoes: impl Iterator<Item = (f32, f32)>) -> Vec<u32> {
    let mut c = vec![0u32; FIELD_CELLS];
    for (x, y) in posicoes {
        c[casa_quimica(x, y)] += PESO_FITO;
    }
    c
}

// ---------------------------------------------------------------------------
// Medição
// ---------------------------------------------------------------------------

/// Mediana do tempo (ms) de `repeticoes` chamadas.
fn medir<R>(repeticoes: usize, mut f: impl FnMut() -> R) -> (f64, R) {
    let mut tempos = Vec::with_capacity(repeticoes);
    let mut ultimo = None;
    for _ in 0..repeticoes {
        let t = Instant::now();
        let r = f();
        tempos.push(t.elapsed().as_secs_f64() * 1_000.0);
        ultimo = Some(std::hint::black_box(r));
    }
    tempos.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (tempos[tempos.len() / 2], ultimo.unwrap())
}

fn hash_f32(valores: impl IntoIterator<Item = f32>) -> u64 {
    fixed::hash_i64(valores.into_iter().map(|v| v.to_bits() as i64))
}

// ---------------------------------------------------------------------------
// 1. Sorteio
// ---------------------------------------------------------------------------

mod sorteio {
    use super::*;

    pub fn bancada(repeticoes: usize) {
        let n = 2_000_000u64;
        let (t_lcg, _) = medir(repeticoes, || {
            let mut estado = 42u64;
            let mut soma = 0.0f32;
            for _ in 0..n {
                soma += rng::lcg_atual(&mut estado);
            }
            soma
        });
        let (t_contador, _) = medir(repeticoes, || {
            let chave_tick = rng::chave_do_tick(42, 1234);
            let mut soma = 0.0f32;
            for id in 0..n {
                let mut f = rng::Fluxo::da_chave(chave_tick, id, rng::etapa::DIVISAO_FITO);
                soma += f.unidade();
            }
            soma
        });
        let (t_contador_completo, _) = medir(repeticoes, || {
            let mut soma = 0.0f32;
            for id in 0..n {
                soma += rng::para_unidade(rng::sortear_u64(42, 1234, id, rng::etapa::DIVISAO_FITO, 0));
            }
            soma
        });
        println!("\n## 1. Sorteio por contador\n");
        println!("| Gerador | ns por sorteio | Depende da ordem? |");
        println!("|---|---:|---|");
        println!("| LCG atual (`next_random_unit_from`) | {:.2} | sim |", t_lcg * 1e6 / n as f64);
        println!("| contador, chave do tick reaproveitada | {:.2} | não |", t_contador * 1e6 / n as f64);
        println!("| contador, tudo recalculado | {:.2} | não |", t_contador_completo * 1e6 / n as f64);
    }
}

// ---------------------------------------------------------------------------
// 2. Molas das colônias
// ---------------------------------------------------------------------------

mod molas {
    use super::*;
    use fixed::Soma2;

    /// Grade compacta, mesma ordem da `PackedGrid` do motor (casas linha a
    /// linha, índices decrescentes dentro da casa).
    pub struct Grade {
        cols: i32,
        rows: i32,
        cell: f32,
        pub starts: Vec<u32>,
        pub index: Vec<u32>,
    }

    impl Grade {
        pub fn nova(fitos: &[Fito], cell: f32) -> Self {
            let cols = (WORLD_WIDTH / cell).ceil() as i32 + 1;
            let rows = (WORLD_HEIGHT / cell).ceil() as i32 + 1;
            let cells = (cols * rows) as usize;
            let mut g = Self { cols, rows, cell, starts: vec![0; cells + 1], index: vec![0; fitos.len()] };
            for f in fitos {
                let c = g.casa(f.x, f.y);
                g.starts[c + 1] += 1;
            }
            for c in 0..cells {
                g.starts[c + 1] += g.starts[c];
            }
            let mut fill: Vec<u32> = g.starts[..cells].to_vec();
            for (i, f) in fitos.iter().enumerate().rev() {
                let c = g.casa(f.x, f.y);
                g.index[fill[c] as usize] = i as u32;
                fill[c] += 1;
            }
            g
        }

        #[inline(always)]
        fn xy(&self, x: f32, y: f32) -> (i32, i32) {
            (
                ((x / self.cell).floor() as i32).clamp(0, self.cols - 1),
                ((y / self.cell).floor() as i32).clamp(0, self.rows - 1),
            )
        }

        #[inline(always)]
        fn casa(&self, x: f32, y: f32) -> usize {
            let (cx, cy) = self.xy(x, y);
            (cy * self.cols + cx) as usize
        }

        #[inline(always)]
        fn faixa(&self, cx: i32, cy: i32) -> std::ops::Range<usize> {
            let c = (cy * self.cols + cx) as usize;
            self.starts[c] as usize..self.starts[c + 1] as usize
        }

        #[inline(always)]
        fn perto(&self, x: f32, y: f32, mut visita: impl FnMut(usize)) {
            let (cx, cy) = self.xy(x, y);
            let x0 = (cx - 1).max(0);
            let x1 = (cx + 1).min(self.cols - 1);
            for yy in (cy - 1).max(0)..=(cy + 1).min(self.rows - 1) {
                let from = self.starts[(yy * self.cols + x0) as usize] as usize;
                let to = self.starts[(yy * self.cols + x1) as usize + 1] as usize;
                for slot in from..to {
                    visita(self.index[slot] as usize);
                }
            }
        }

        /// Pares de casas a meia vizinhança: a própria e 4 à frente. Cada par
        /// de fitos próximos aparece uma vez só.
        pub fn pares_de_casas(&self, linhas: std::ops::Range<i32>, mut visita: impl FnMut(&[u32], &[u32], bool)) {
            for cy in linhas {
                for cx in 0..self.cols {
                    let a = &self.index[self.faixa(cx, cy)];
                    if a.is_empty() {
                        continue;
                    }
                    visita(a, a, true);
                    for (dx, dy) in [(1, 0), (-1, 1), (0, 1), (1, 1)] {
                        let nx = cx + dx;
                        let ny = cy + dy;
                        if nx < 0 || nx >= self.cols || ny >= self.rows {
                            continue;
                        }
                        let b = &self.index[self.faixa(nx, ny)];
                        if !b.is_empty() {
                            visita(a, b, false);
                        }
                    }
                }
            }
        }

        pub fn linhas(&self) -> i32 {
            self.rows
        }
    }

    /// Resultado por fito: força, vizinhos próximos, soma local (para a
    /// membrana) e contagem de ligações rompidas/novas (só para conferir).
    #[derive(Clone, Copy, Default)]
    pub struct Saida {
        pub fx: f32,
        pub fy: f32,
        pub vizinhos: u8,
    }

    pub struct Totais {
        pub forcas: Vec<(f32, f32)>,
        pub vizinhos: Vec<u8>,
        pub rompidas: usize,
        pub novas: usize,
        pub pares: usize,
    }

    #[inline(always)]
    fn mola(a: &Fito, b: &Fito, dist: f32) -> Option<f32> {
        let stored = ((a.coesao + b.coesao) / COHESION_REFERENCE).min(1.5);
        let pin = 1.0 + 2.0 * (a.pin + b.pin);
        let stiffness = SPRING * (1.0 + stored) * pin;
        let rupture = SPACING * RUPTURE * (1.0 + 0.8 * stored.min(1.0)) * (0.8 + 0.4 * pin / 3.0);
        if dist > rupture {
            return None;
        }
        Some((stiffness * (dist - SPACING)).clamp(-1.5, 1.5))
    }

    /// Empurrão/atração de contato (sinal: positivo puxa `a` para `b`).
    /// Simétrico em (a, b): (a.coesao + b.coesao) é comutativo no IEEE.
    #[inline(always)]
    fn contato(a: &Fito, b: &Fito, dist: f32, ligados: bool) -> f32 {
        if a.colonia == b.colonia {
            if dist < SPACING * 0.95 {
                -(SPACING * 0.95 - dist) * 0.25
            } else if !ligados {
                0.004 * (1.0 + (a.coesao + b.coesao) / COHESION_REFERENCE)
            } else {
                0.0
            }
        } else {
            -(REACH - dist) * 0.3
        }
    }

    fn indice_por_id(fitos: &[Fito], id: u32) -> Option<usize> {
        fitos.binary_search_by_key(&id, |f| f.id).ok()
    }

    // ------------------------- A: versão atual (f32) -------------------------

    fn atual_um(fitos: &[Fito], grade: &Grade, i: usize, pares: &mut usize, rompidas: &mut usize, novas: &mut usize) -> Saida {
        let a = fitos[i];
        let mut out = Saida::default();
        let (mut fx, mut fy) = (0.0f32, 0.0f32);
        for &link in a.ligados() {
            let Some(j) = indice_por_id(fitos, link) else { continue };
            let b = fitos[j];
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let dist = (dx * dx + dy * dy).sqrt().max(0.01);
            match mola(&a, &b, dist) {
                None => {
                    if a.id < b.id {
                        *rompidas += 1;
                    }
                }
                Some(pull) => {
                    fx += dx / dist * pull;
                    fy += dy / dist * pull;
                }
            }
        }
        let reach2 = REACH * REACH;
        let (mut sx, mut sy, mut n) = (0.0f32, 0.0f32, 0.0f32);
        let mut visita = |j: usize| {
            if j == i {
                return;
            }
            let b = &fitos[j];
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let d2 = dx * dx + dy * dy;
            *pares += 1;
            if d2 >= reach2 || d2 < 1e-8 {
                return;
            }
            let dist = d2.sqrt();
            let ligados = a.ligado_a(b.id);
            if a.colonia == b.colonia {
                sx += b.x;
                sy += b.y;
                n += 1.0;
                if dist < SPACING * 1.4 {
                    out.vizinhos = out.vizinhos.saturating_add(1);
                }
                if !ligados && dist < SPACING * 1.25 && a.id < b.id {
                    *novas += 1;
                }
            }
            let push = contato(&a, b, dist, ligados);
            fx += dx / dist * push;
            fy += dy / dist * push;
        };
        if a.miolo() {
            for &link in a.ligados() {
                if let Some(j) = indice_por_id(fitos, link) {
                    visita(j);
                }
            }
        } else {
            grade.perto(a.x, a.y, &mut visita);
        }
        if out.vizinhos < MEMBRANE_NODE_NEIGHBOURS && n >= 3.0 {
            let rigidity = (0.05 + 2.2 * a.pin + 0.2 * (a.coesao / 40.0).min(1.0)).min(1.0);
            let k = MEMBRANE_TENSION * 0.1 * (1.1 - rigidity);
            fx += (sx / n - a.x) * k;
            fy += (sy / n - a.y) * k;
        }
        out.fx = fx;
        out.fy = fy;
        out
    }

    pub fn atual(fitos: &[Fito], threads: usize) -> Totais {
        let grade = Grade::nova(fitos, REACH);
        let bloco = fitos.len().div_ceil(threads.max(1)).max(1);
        let partes: Vec<(Vec<Saida>, usize, usize, usize)> = std::thread::scope(|s| {
            let grade = &grade;
            let alcas: Vec<_> = (0..fitos.len())
                .step_by(bloco)
                .map(|inicio| {
                    s.spawn(move || {
                        let (mut p, mut r, mut nv) = (0, 0, 0);
                        let fim = (inicio + bloco).min(fitos.len());
                        let v: Vec<Saida> = (inicio..fim).map(|i| atual_um(fitos, grade, i, &mut p, &mut r, &mut nv)).collect();
                        (v, p, r, nv)
                    })
                })
                .collect();
            alcas.into_iter().map(|a| a.join().unwrap()).collect()
        });
        let mut t = Totais { forcas: Vec::with_capacity(fitos.len()), vizinhos: Vec::with_capacity(fitos.len()), rompidas: 0, novas: 0, pares: 0 };
        for (v, p, r, nv) in partes {
            t.pares += p;
            t.rompidas += r;
            t.novas += nv;
            for s in v {
                t.forcas.push((s.fx, s.fy));
                t.vizinhos.push(s.vizinhos);
            }
        }
        t
    }

    // ------------------ B: par uma vez, soma em inteiros --------------------

    /// Acumuladores de uma thread. Inteiros: juntar em qualquer ordem dá o
    /// mesmo total. `forca_f` só é usado no modo `F32` (contraprova).
    #[derive(Clone)]
    pub struct Acumulador {
        pub forca: Vec<Soma2>,
        pub forca_f: Vec<(f32, f32)>,
        pub local: Vec<(i64, i64, u32)>,
        pub vizinhos: Vec<u32>,
        pub rompidas: usize,
        pub novas: usize,
        pub pares: usize,
    }

    impl Acumulador {
        fn novo(n: usize, modo: Modo) -> Self {
            Self {
                forca: if modo == Modo::F32 { Vec::new() } else { vec![Soma2::default(); n] },
                forca_f: if modo == Modo::F32 { vec![(0.0, 0.0); n] } else { Vec::new() },
                local: vec![(0, 0, 0); n],
                vizinhos: vec![0; n],
                rompidas: 0,
                novas: 0,
                pares: 0,
            }
        }

        fn juntar(&mut self, outro: &Self) {
            for i in 0..self.local.len() {
                if let Some(f) = outro.forca.get(i) {
                    self.forca[i].juntar(f);
                }
                if let Some(f) = outro.forca_f.get(i) {
                    self.forca_f[i].0 += f.0;
                    self.forca_f[i].1 += f.1;
                }
                let (x, y, n) = outro.local[i];
                self.local[i].0 += x;
                self.local[i].1 += y;
                self.local[i].2 += n;
                self.vizinhos[i] += outro.vizinhos[i];
            }
            self.rompidas += outro.rompidas;
            self.novas += outro.novas;
            self.pares += outro.pares;
        }

        #[inline(always)]
        fn aplicar(&mut self, i: usize, j: usize, aplica_i: bool, aplica_j: bool, fx: f32, fy: f32, modo: Modo, q: Option<(i64, i64)>) {
            match modo {
                Modo::F32 => {
                    if aplica_i {
                        self.forca_f[i].0 += fx;
                        self.forca_f[i].1 += fy;
                    }
                    if aplica_j {
                        self.forca_f[j].0 -= fx;
                        self.forca_f[j].1 -= fy;
                    }
                }
                _ => {
                    let (qx, qy) = q.unwrap_or((fixed::forca(fx) as i64, fixed::forca(fy) as i64));
                    if aplica_i {
                        self.forca[i].somar(qx, qy);
                    }
                    if aplica_j {
                        self.forca[j].subtrair(qx, qy);
                    }
                }
            }
        }
    }

    /// Modo do cálculo do par: `Hibrido` faz a conta do par em f32 na ordem
    /// canônica (menor id primeiro) e só a soma em inteiros; `Inteiro` faz
    /// tudo em inteiros (posição Q8, raiz inteira, força Q16); `F32` é o
    /// mesmo laço somando em f32 (rápido, mas a ordem muda o resultado).
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Modo {
        Hibrido,
        Inteiro,
        F32,
    }

    #[inline(always)]
    fn par_contato(fitos: &[Fito], pos: &[fixed::P2], ia: usize, ib: usize, modo: Modo, acc: &mut Acumulador) {
        acc.pares += 1;
        // Ordem canônica: `a` é o de menor id, para que o par dê o mesmo
        // resultado venha de onde vier.
        let (ia, ib) = if fitos[ia].id < fitos[ib].id { (ia, ib) } else { (ib, ia) };
        let a = &fitos[ia];
        let b = &fitos[ib];
        // Distância primeiro: ~2/3 dos pares da grade estão fora do alcance.
        let (fx, fy, dist, q) = if modo == Modo::Inteiro {
            let (dx, dy) = pos[ib].menos(pos[ia]);
            let d2 = dx * dx + dy * dy;
            const REACH_Q8: i64 = (REACH * 256.0) as i64;
            if d2 >= REACH_Q8 * REACH_Q8 || d2 == 0 {
                return;
            }
            let dist_q8 = fixed::distancia(dx, dy).max(1);
            (dx as f32, dy as f32, dist_q8 as f32 / 256.0, Some((dx, dy, dist_q8)))
        } else {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let d2 = dx * dx + dy * dy;
            if d2 >= REACH * REACH || d2 < 1e-8 {
                return;
            }
            (dx, dy, d2.sqrt(), None)
        };
        let ligados = a.ligado_a(b.id);
        let ouve_a = ligados || !a.miolo();
        let ouve_b = ligados || !b.miolo();
        if !ouve_a && !ouve_b {
            return;
        }
        let push = contato(a, b, dist, ligados);
        match q {
            Some((dx, dy, dq)) => {
                let (qx, qy) = fixed::na_direcao(dx, dy, dq, fixed::forca(push) as i64);
                acc.aplicar(ia, ib, ouve_a, ouve_b, 0.0, 0.0, modo, Some((qx, qy)));
            }
            None => acc.aplicar(ia, ib, ouve_a, ouve_b, fx / dist * push, fy / dist * push, modo, None),
        }
        if a.colonia == b.colonia {
            if ouve_a {
                acc.local[ia].0 += pos[ib].x as i64;
                acc.local[ia].1 += pos[ib].y as i64;
                acc.local[ia].2 += 1;
                if dist < SPACING * 1.4 {
                    acc.vizinhos[ia] += 1;
                }
                // Ligação nova é anotada pelo lado de menor id (a).
                if !ligados && dist < SPACING * 1.25 {
                    acc.novas += 1;
                }
            }
            if ouve_b {
                acc.local[ib].0 += pos[ia].x as i64;
                acc.local[ib].1 += pos[ia].y as i64;
                acc.local[ib].2 += 1;
                if dist < SPACING * 1.4 {
                    acc.vizinhos[ib] += 1;
                }
            }
        }
    }

    #[inline(always)]
    fn par_mola(fitos: &[Fito], pos: &[fixed::P2], ia: usize, ib: usize, modo: Modo, acc: &mut Acumulador) {
        let a = &fitos[ia];
        let b = &fitos[ib];
        if modo == Modo::Inteiro {
            let (dx, dy) = pos[ib].menos(pos[ia]);
            let dist_q8 = fixed::distancia(dx, dy).max(3);
            let Some(pull) = mola(a, b, dist_q8 as f32 / 256.0) else {
                acc.rompidas += 1;
                return;
            };
            let q = fixed::na_direcao(dx, dy, dist_q8, fixed::forca(pull) as i64);
            acc.aplicar(ia, ib, true, true, 0.0, 0.0, modo, Some(q));
        } else {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let dist = (dx * dx + dy * dy).sqrt().max(0.01);
            let Some(pull) = mola(a, b, dist) else {
                acc.rompidas += 1;
                return;
            };
            acc.aplicar(ia, ib, true, true, dx / dist * pull, dy / dist * pull, modo, None);
        }
    }

    pub struct Preparo {
        pub grade: Grade,
        pub pos: Vec<fixed::P2>,
        /// Pares ligados (i, j) com id(i) < id(j).
        pub ligacoes: Vec<(u32, u32)>,
    }

    pub fn preparar(fitos: &[Fito]) -> Preparo {
        let grade = Grade::nova(fitos, REACH);
        let pos = fitos.iter().map(|f| fixed::P2::de_f32(f.x, f.y)).collect();
        let mut ligacoes = Vec::with_capacity(fitos.len() * 3);
        for (i, a) in fitos.iter().enumerate() {
            for &link in a.ligados() {
                if a.id < link
                    && let Some(j) = indice_por_id(fitos, link)
                {
                    ligacoes.push((i as u32, j as u32));
                }
            }
        }
        Preparo { grade, pos, ligacoes }
    }

    pub fn par_uma_vez(fitos: &[Fito], modo: Modo, threads: usize) -> Totais {
        let p = preparar(fitos);
        par_uma_vez_preparado(fitos, &p, modo, threads)
    }

    pub fn par_uma_vez_preparado(fitos: &[Fito], p: &Preparo, modo: Modo, threads: usize) -> Totais {
        let n = fitos.len();
        let threads = threads.max(1);
        let linhas = p.grade.linhas();
        let bloco_linhas = ((linhas + threads as i32 - 1) / threads as i32).max(1);
        let bloco_lig = p.ligacoes.len().div_ceil(threads).max(1);
        let accs: Vec<Acumulador> = std::thread::scope(|s| {
            let alcas: Vec<_> = (0..threads)
                .map(|t| {
                    let p = &p;
                    s.spawn(move || {
                        let mut acc = Acumulador::novo(n, modo);
                        let y0 = (t as i32 * bloco_linhas).min(linhas);
                        let y1 = ((t as i32 + 1) * bloco_linhas).min(linhas);
                        p.grade.pares_de_casas(y0..y1, |a, b, mesma_casa| {
                            if mesma_casa {
                                for (k, &i) in a.iter().enumerate() {
                                    for &j in &a[k + 1..] {
                                        par_contato(fitos, &p.pos, i as usize, j as usize, modo, &mut acc);
                                    }
                                }
                            } else {
                                for &i in a {
                                    for &j in b {
                                        par_contato(fitos, &p.pos, i as usize, j as usize, modo, &mut acc);
                                    }
                                }
                            }
                        });
                        let l0 = (t * bloco_lig).min(p.ligacoes.len());
                        let l1 = ((t + 1) * bloco_lig).min(p.ligacoes.len());
                        for &(i, j) in &p.ligacoes[l0..l1] {
                            par_mola(fitos, &p.pos, i as usize, j as usize, modo, &mut acc);
                        }
                        acc
                    })
                })
                .collect();
            alcas.into_iter().map(|a| a.join().unwrap()).collect()
        });
        let mut iter = accs.into_iter();
        let mut total = iter.next().unwrap();
        for outro in iter {
            total.juntar(&outro);
        }
        // Membrana: por fito, com a soma local já exata.
        let mut forcas = Vec::with_capacity(n);
        let mut vizinhos = Vec::with_capacity(n);
        for (i, a) in fitos.iter().enumerate() {
            let viz = total.vizinhos[i].min(255) as u8;
            let (mut fx, mut fy) = if modo == Modo::F32 { total.forca_f[i] } else { total.forca[i].para_f32() };
            let (sx, sy, cnt) = total.local[i];
            if viz < MEMBRANE_NODE_NEIGHBOURS && cnt >= 3 {
                let rigidity = (0.05 + 2.2 * a.pin + 0.2 * (a.coesao / 40.0).min(1.0)).min(1.0);
                let k = MEMBRANE_TENSION * 0.1 * (1.1 - rigidity);
                // Centro local: média exata em Q8, convertida uma vez.
                let cx = (sx as f64 / cnt as f64 / 256.0) as f32;
                let cy = (sy as f64 / cnt as f64 / 256.0) as f32;
                fx += (cx - a.x) * k;
                fy += (cy - a.y) * k;
            }
            forcas.push((fx, fy));
            vizinhos.push(viz);
        }
        Totais { forcas, vizinhos, rompidas: total.rompidas, novas: total.novas, pares: total.pares }
    }

    /// Hash das forças só da parte inteira (antes da membrana), por id: prova
    /// de igualdade bit a bit entre ordens e threads.
    pub fn hash_inteiro(fitos: &[Fito], modo: Modo, threads: usize) -> u64 {
        let p = preparar(fitos);
        let t = par_uma_vez_preparado(fitos, &p, modo, threads);
        let mut por_id: Vec<(u32, (f32, f32), u8)> = fitos.iter().zip(t.forcas.iter().zip(t.vizinhos.iter())).map(|(f, (&fz, &v))| (f.id, fz, v)).collect();
        por_id.sort_by_key(|x| x.0);
        fixed::hash_i64(por_id.iter().flat_map(|&(id, (fx, fy), v)| [id as i64, fx.to_bits() as i64, fy.to_bits() as i64, v as i64]))
    }

    // --------------- C: par uma vez em f32 (para mostrar o problema) -------

    pub fn par_uma_vez_f32(fitos: &[Fito]) -> Vec<(f32, f32)> {
        par_uma_vez(fitos, Modo::F32, 1).forcas
    }

    pub fn bancada(fitos: &[Fito], repeticoes: usize, threads_max: usize) {
        println!("\n## 2. Molas das colônias ({} fitos)\n", fitos.len());
        let ligacoes: usize = fitos.iter().map(|f| f.n_links as usize).sum::<usize>() / 2;
        let miolo = fitos.iter().filter(|f| f.miolo()).count();
        println!("Ligações: {ligacoes}; fitos de miolo (só conversam com os ligados): {miolo}.\n");

        let (t_a1, a1) = medir(repeticoes, || atual(fitos, 1));
        let (t_b1, b1) = medir(repeticoes, || par_uma_vez(fitos, Modo::Hibrido, 1));
        let (t_i1, i1) = medir(repeticoes, || par_uma_vez(fitos, Modo::Inteiro, 1));
        let (t_c1, _) = medir(repeticoes, || par_uma_vez(fitos, Modo::F32, 1));
        let mut linhas = vec![
            ("A. atual: cada fito soma os vizinhos (f32)", 1usize, t_a1, a1.pares),
            ("C. par uma vez, soma em f32 (não determinístico)", 1, t_c1, b1.pares),
            ("B. par uma vez, conta em f32, soma em inteiros", 1, t_b1, b1.pares),
            ("B'. par uma vez, tudo em inteiros", 1, t_i1, i1.pares),
        ];
        for th in [2usize, 4, 8] {
            if th > threads_max {
                continue;
            }
            let (ta, _) = medir(repeticoes, || atual(fitos, th));
            let (tb, _) = medir(repeticoes, || par_uma_vez(fitos, Modo::Hibrido, th));
            linhas.push(("A. atual", th, ta, a1.pares));
            linhas.push(("B. par uma vez, soma em inteiros", th, tb, b1.pares));
        }
        println!("| Versão | Threads | ms por tick | Pares examinados | ns por par | Ganho × A(1) |");
        println!("|---|---:|---:|---:|---:|---:|");
        for (nome, th, t, pares) in &linhas {
            println!("| {nome} | {th} | {t:.3} | {pares} | {:.1} | {:.2}× |", t * 1e6 / (*pares).max(1) as f64, t_a1 / t);
        }

        // Erro: B × A, por fito.
        let erro = |x: &Totais| {
            let mut max = 0.0f32;
            let mut soma = 0.0f64;
            let mut forte = 0.0f64;
            for (p, q) in x.forcas.iter().zip(a1.forcas.iter()) {
                let d = ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt();
                max = max.max(d);
                soma += d as f64;
                forte += ((q.0 * q.0 + q.1 * q.1).sqrt()) as f64;
            }
            let viz_dif = x.vizinhos.iter().zip(a1.vizinhos.iter()).filter(|(p, q)| p != q).count();
            (max, soma / x.forcas.len() as f64, forte / x.forcas.len() as f64, viz_dif)
        };
        let (mb, mdb, fm, vb) = erro(&b1);
        let (mi, mdi, _, vi) = erro(&i1);
        println!("\nErro contra a versão atual (força por fito, unidades/tick; força média |F| = {fm:.4}):\n");
        println!("| Versão | Erro máximo | Erro médio | Contagem de vizinhos diferente | Rompidas A/B | Novas A/B |");
        println!("|---|---:|---:|---:|---:|---:|");
        println!("| B (soma em inteiros) | {mb:.2e} | {mdb:.2e} | {vb} | {}/{} | {}/{} |", a1.rompidas, b1.rompidas, a1.novas, b1.novas);
        println!("| B' (tudo em inteiros) | {mi:.2e} | {mdi:.2e} | {vi} | {}/{} | {}/{} |", a1.rompidas, i1.rompidas, a1.novas, i1.novas);

        // Determinismo: ordem na memória e threads.
        let h_ref = hash_inteiro(fitos, Modo::Hibrido, 1);
        let h_ref_i = hash_inteiro(fitos, Modo::Inteiro, 1);
        let mut ok = true;
        let mut ok_i = true;
        for th in [1usize, 2, 4, 8] {
            ok &= hash_inteiro(fitos, Modo::Hibrido, th) == h_ref;
            ok_i &= hash_inteiro(fitos, Modo::Inteiro, th) == h_ref_i;
        }
        // Outra ordem de visita: ids espelhados (id' = máx − id) invertem a
        // ordem por id, a ordem dentro das casas e o lado "menor id" de cada
        // par. As forças, levadas de volta ao id original, têm de ser iguais.
        let espelho = espelhar(fitos);
        ok &= mesmo_resultado_espelhado(fitos, &espelho, Modo::Hibrido, 3);
        ok_i &= mesmo_resultado_espelhado(fitos, &espelho, Modo::Inteiro, 3);
        let c1 = par_uma_vez_f32(fitos);
        let c2 = par_uma_vez_f32(&espelho);
        let c_igual = iguais_espelhados(fitos, &espelho, &c1, &c2);
        println!("\nDeterminismo (1, 2, 4 e 8 threads e ordem de visita espelhada):\n");
        println!("| Versão | Mesmo hash em todas? | Hash |");
        println!("|---|---|---|");
        println!("| B (soma em inteiros) | {} | {h_ref:016x} |", if ok { "sim" } else { "NÃO" });
        println!("| B' (tudo em inteiros) | {} | {h_ref_i:016x} |", if ok_i { "sim" } else { "NÃO" });
        println!("| C (par uma vez, soma em f32) | {} | — |", if c_igual { "sim (por sorte)" } else { "não: a ordem muda o resultado" });

        // Divergência em 200 ticks só de molas (sem corrente, sem romper).
        let div = divergencia(fitos, 200);
        println!("\nTrajetória só com molas, 200 ticks, B × A: maior distância entre as posições = {:.3e} unidades (média {:.3e}).", div.0, div.1);
    }

    /// Ids espelhados (id' = máx − id), ligações ajustadas, ordem por id.
    pub fn espelhar(fitos: &[Fito]) -> Vec<Fito> {
        // Inverter os ids mantendo as ligações: id' = MAX - id. A ordem por id
        // fica invertida, e a grade visita tudo ao contrário.
        let max = fitos.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        let mut v: Vec<Fito> = fitos
            .iter()
            .map(|f| {
                let mut g = *f;
                g.id = max - f.id;
                for l in &mut g.links[..g.n_links as usize] {
                    *l = max - *l;
                }
                g
            })
            .collect();
        v.sort_by_key(|f| f.id);
        v
    }

    /// Forças iguais bit a bit, comparando cada fito com o seu espelho.
    pub fn iguais_espelhados(fitos: &[Fito], espelho: &[Fito], a: &[(f32, f32)], b: &[(f32, f32)]) -> bool {
        let max = fitos.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        fitos.iter().enumerate().all(|(i, f)| {
            let j = espelho.binary_search_by_key(&(max - f.id), |g| g.id).unwrap();
            a[i].0.to_bits() == b[j].0.to_bits() && a[i].1.to_bits() == b[j].1.to_bits()
        })
    }

    pub fn mesmo_resultado_espelhado(fitos: &[Fito], espelho: &[Fito], modo: Modo, threads: usize) -> bool {
        let a = par_uma_vez(fitos, modo, 1);
        let b = par_uma_vez(espelho, modo, threads);
        iguais_espelhados(fitos, espelho, &a.forcas, &b.forcas) && {
            let max = fitos.iter().map(|f| f.id).max().unwrap_or(0) + 1;
            fitos.iter().enumerate().all(|(i, f)| {
                let j = espelho.binary_search_by_key(&(max - f.id), |g| g.id).unwrap();
                a.vizinhos[i] == b.vizinhos[j]
            })
        }
    }

    pub fn divergencia(fitos: &[Fito], ticks: usize) -> (f32, f32) {
        let mut a = fitos.to_vec();
        let mut b = fitos.to_vec();
        for _ in 0..ticks {
            let fa = atual(&a, 1).forcas;
            let fb = par_uma_vez(&b, Modo::Hibrido, 1).forcas;
            for (f, (x, y)) in a.iter_mut().zip(fa) {
                f.x = (f.x + x).clamp(0.0, WORLD_WIDTH - 0.01);
                f.y = (f.y + y).clamp(0.0, WORLD_HEIGHT - 0.01);
            }
            for (f, (x, y)) in b.iter_mut().zip(fb) {
                f.x = (f.x + x).clamp(0.0, WORLD_WIDTH - 0.01);
                f.y = (f.y + y).clamp(0.0, WORLD_HEIGHT - 0.01);
            }
        }
        let mut max = 0.0f32;
        let mut soma = 0.0f64;
        for (p, q) in a.iter().zip(b.iter()) {
            let d = (p.x - q.x).hypot(p.y - q.y);
            max = max.max(d);
            soma += d as f64;
        }
        (max, (soma / a.len() as f64) as f32)
    }
}

// ---------------------------------------------------------------------------
// 3. PF por diferença
// ---------------------------------------------------------------------------

mod pf {
    use super::*;

    /// Escala dos pesos inteiros do núcleo: 2^16.
    pub const PESO_BITS: u32 = 16;

    pub struct Nucleos {
        /// Por casa de origem: (destino, peso f32, peso inteiro).
        pub lista: Vec<Vec<(u32, f32, i32)>>,
    }

    fn centro(x: usize, y: usize) -> (f32, f32) {
        let (sx, sy) = (WORLD_WIDTH / FIELD_WIDTH as f32, WORLD_HEIGHT / FIELD_HEIGHT as f32);
        ((x as f32 + 0.5) * sx, (y as f32 + 0.5) * sy)
    }

    /// Mesma gaussiana do motor (alcance 500, sigma 0,38 × 500), sem paredes.
    pub fn nucleos() -> Nucleos {
        let den = 2.0 * (PHEROMONE_RANGE * 0.38).powi(2);
        let (sx, sy) = (WORLD_WIDTH / FIELD_WIDTH as f32, WORLD_HEIGHT / FIELD_HEIGHT as f32);
        let mut lista = Vec::with_capacity(FIELD_CELLS);
        for src in 0..FIELD_CELLS {
            let (ox, oy) = centro(src % FIELD_WIDTH, src / FIELD_WIDTH);
            let min_x = ((ox - PHEROMONE_RANGE) / sx).floor().max(0.0) as usize;
            let max_x = ((ox + PHEROMONE_RANGE) / sx).ceil().min(FIELD_WIDTH as f32 - 1.0) as usize;
            let min_y = ((oy - PHEROMONE_RANGE) / sy).floor().max(0.0) as usize;
            let max_y = ((oy + PHEROMONE_RANGE) / sy).ceil().min(FIELD_HEIGHT as f32 - 1.0) as usize;
            let mut v = Vec::with_capacity(84);
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let (px, py) = centro(x, y);
                    let d2 = (px - ox).powi(2) + (py - oy).powi(2);
                    if d2 > PHEROMONE_RANGE * PHEROMONE_RANGE {
                        continue;
                    }
                    let w = (-d2 / den).exp();
                    v.push(((y * FIELD_WIDTH + x) as u32, w, (w * (1u32 << PESO_BITS) as f32).round() as i32));
                }
            }
            lista.push(v);
        }
        Nucleos { lista }
    }

    /// Versão atual: zera e refaz o campo inteiro em f32.
    pub fn completo_f32(n: &Nucleos, contagem: &[u32], campo: &mut [f32]) {
        campo.fill(0.0);
        for (src, &c) in contagem.iter().enumerate() {
            if c == 0 {
                continue;
            }
            let amount = FOOD_PHEROMONE_PPM * c as f32 / PESO_FITO as f32;
            for &(dst, w, _) in &n.lista[src] {
                campo[dst as usize] += amount * w;
            }
        }
    }

    /// Refaz inteiro, em inteiros (referência exata do incremental).
    pub fn completo_int(n: &Nucleos, contagem: &[u32], campo: &mut [i64]) {
        campo.fill(0);
        for (src, &c) in contagem.iter().enumerate() {
            if c == 0 {
                continue;
            }
            for &(dst, _, wi) in &n.lista[src] {
                campo[dst as usize] += c as i64 * wi as i64;
            }
        }
    }

    /// Por diferença: só as casas cuja contagem mudou.
    pub fn diferenca(n: &Nucleos, antes: &[u32], agora: &[u32], campo: &mut [i64]) -> usize {
        let mut mudou = 0;
        for src in 0..FIELD_CELLS {
            let d = agora[src] as i64 - antes[src] as i64;
            if d == 0 {
                continue;
            }
            mudou += 1;
            for &(dst, _, wi) in &n.lista[src] {
                campo[dst as usize] += d * wi as i64;
            }
        }
        mudou
    }

    pub fn ppm(valor: i64) -> f32 {
        (valor as f64 * FOOD_PHEROMONE_PPM as f64 / (1u64 << PESO_BITS) as f64 / PESO_FITO as f64) as f32
    }

    pub fn bancada(titulo: &str, contagens: &[Vec<u32>], repeticoes: usize) {
        let n = nucleos();
        let ticks = contagens.len();
        let fitos: f64 = contagens[0].iter().map(|&c| c as f64).sum::<f64>() / PESO_FITO as f64;
        let ocupadas = contagens[0].iter().filter(|&&c| c > 0).count();
        println!("\n## 3. PF por diferença — {titulo} ({fitos:.0} fitos, {ocupadas} casas com fonte, {ticks} ticks)\n");

        let mut f32c = vec![0.0f32; FIELD_CELLS];
        let mut intc = vec![0i64; FIELD_CELLS];
        let (t_f32, _) = medir(repeticoes.max(3), || {
            for c in contagens {
                completo_f32(&n, c, &mut f32c);
            }
        });
        let (t_int, _) = medir(repeticoes.max(3), || {
            for c in contagens {
                completo_int(&n, c, &mut intc);
            }
        });
        let mut mudancas = 0usize;
        let (t_dif, _) = medir(repeticoes.max(3), || {
            let mut campo = vec![0i64; FIELD_CELLS];
            completo_int(&n, &contagens[0], &mut campo);
            mudancas = 0;
            for k in 1..contagens.len() {
                mudancas += diferenca(&n, &contagens[k - 1], &contagens[k], &mut campo);
            }
            campo
        });
        // Prova: a cada tick, incremental == completo (bit a bit), e erro em
        // ppm contra o f32.
        let mut campo = vec![0i64; FIELD_CELLS];
        completo_int(&n, &contagens[0], &mut campo);
        let mut iguais = true;
        let mut erro_max = 0.0f32;
        let mut valor_max = 0.0f32;
        for k in 0..contagens.len() {
            if k > 0 {
                diferenca(&n, &contagens[k - 1], &contagens[k], &mut campo);
            }
            completo_int(&n, &contagens[k], &mut intc);
            iguais &= campo == intc;
            completo_f32(&n, &contagens[k], &mut f32c);
            for i in 0..FIELD_CELLS {
                erro_max = erro_max.max((ppm(campo[i]) - f32c[i]).abs());
                valor_max = valor_max.max(f32c[i]);
            }
        }
        let por_tick = |t: f64| t * 1000.0 / ticks as f64;
        // O primeiro tick do incremental é um completo; desconta-se só no
        // regime (ticks seguintes).
        println!("| Versão | µs por tick | Ganho |");
        println!("|---|---:|---:|");
        println!("| atual: refaz em f32 | {:.1} | 1,00× |", por_tick(t_f32));
        println!("| refaz em inteiros | {:.1} | {:.2}× |", por_tick(t_int), t_f32 / t_int);
        println!("| por diferença em inteiros | {:.1} | {:.2}× |", por_tick(t_dif), t_f32 / t_dif);
        println!(
            "\nCasas que mudaram de contagem: {:.1} por tick ({:.1}% das ocupadas).",
            mudancas as f64 / (ticks - 1).max(1) as f64,
            mudancas as f64 / (ticks - 1).max(1) as f64 / ocupadas.max(1) as f64 * 100.0
        );
        println!(
            "Campo por diferença idêntico ao recálculo completo em todos os {ticks} ticks: {}.",
            if iguais { "sim" } else { "NÃO" }
        );
        println!(
            "Erro máximo dos inteiros contra o f32 atual: {:.2e} ppm (campo chega a {:.3} ppm; {:.1e} relativo).",
            erro_max,
            valor_max,
            erro_max / valor_max.max(1e-9)
        );
    }
}

// ---------------------------------------------------------------------------
// 4. Feromônio das células por malha (pirâmide)
// ---------------------------------------------------------------------------

mod piramide {
    use super::*;

    const CAMADAS: usize = 4; // PG, assinatura x, assinatura y, um genérico

    fn sigma() -> f32 {
        PHEROMONE_RANGE * 0.38
    }

    /// Versão atual: cada emissora deposita a gaussiana nas casas ao alcance.
    pub fn direto(emissoras: &[Emissora], campos: &mut [Vec<f32>; CAMADAS]) {
        for c in campos.iter_mut() {
            c.fill(0.0);
        }
        let den = 2.0 * sigma().powi(2);
        let (sx, sy) = (WORLD_WIDTH / FIELD_WIDTH as f32, WORLD_HEIGHT / FIELD_HEIGHT as f32);
        for e in emissoras {
            let min_x = ((e.x - PHEROMONE_RANGE) / sx).floor().max(0.0) as usize;
            let max_x = ((e.x + PHEROMONE_RANGE) / sx).ceil().min(FIELD_WIDTH as f32 - 1.0) as usize;
            let min_y = ((e.y - PHEROMONE_RANGE) / sy).floor().max(0.0) as usize;
            let max_y = ((e.y + PHEROMONE_RANGE) / sy).ceil().min(FIELD_HEIGHT as f32 - 1.0) as usize;
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let px = (x as f32 + 0.5) * sx;
                    let py = (y as f32 + 0.5) * sy;
                    let d2 = (px - e.x).powi(2) + (py - e.y).powi(2);
                    if d2 > PHEROMONE_RANGE * PHEROMONE_RANGE {
                        continue;
                    }
                    let w = (-d2 / den).exp();
                    let i = y * FIELD_WIDTH + x;
                    let c = e.pg * w;
                    campos[0][i] += c;
                    campos[1][i] += c * e.assinatura.0;
                    campos[2][i] += c * e.assinatura.1;
                    if e.generico > 0.0 {
                        campos[3][i] += e.generico * w;
                    }
                }
            }
        }
    }

    /// Alternativa sem malha grossa: a emissora vai para o centro da sua casa
    /// e usa o núcleo pronto daquela casa (como o PF já faz, com paredes no
    /// motor). Custa a busca da lista, sem exp nem linha de visão por tick.
    pub fn nucleo_por_casa(n: &pf::Nucleos, emissoras: &[Emissora], campos: &mut [Vec<f32>; CAMADAS]) {
        for c in campos.iter_mut() {
            c.fill(0.0);
        }
        for e in emissoras {
            let src = casa_quimica(e.x, e.y);
            for &(dst, w, _) in &n.lista[src] {
                let i = dst as usize;
                let c = e.pg * w;
                campos[0][i] += c;
                campos[1][i] += c * e.assinatura.0;
                campos[2][i] += c * e.assinatura.1;
                if e.generico > 0.0 {
                    campos[3][i] += e.generico * w;
                }
            }
        }
    }

    /// Uma malha de `w × h` casas: depósito bilinear das emissoras, desfoque
    /// gaussiano separável (linhas, depois colunas).
    pub struct Malha {
        pub w: usize,
        pub h: usize,
        pub campos: [Vec<f32>; CAMADAS],
        tmp: Vec<f32>,
        nucleo: Vec<f32>,
    }

    impl Malha {
        pub fn nova(w: usize, h: usize) -> Self {
            let passo = WORLD_WIDTH / w as f32;
            let s = sigma() / passo;
            // Alcance quadrado: até 500 na diagonal ~707, o peso cai a 0,1%.
            let raio = (PHEROMONE_RANGE / passo).ceil() as i32;
            let nucleo: Vec<f32> = (-raio..=raio).map(|k| (-(k * k) as f32 / (2.0 * s * s)).exp()).collect();
            Self { w, h, campos: std::array::from_fn(|_| vec![0.0; w * h]), tmp: vec![0.0; w * h], nucleo }
        }

        pub fn construir(&mut self, emissoras: &[Emissora]) {
            for c in self.campos.iter_mut() {
                c.fill(0.0);
            }
            let (sx, sy) = (WORLD_WIDTH / self.w as f32, WORLD_HEIGHT / self.h as f32);
            for e in emissoras {
                // Coordenada contínua na malha (centro da casa em .5).
                let gx = (e.x / sx - 0.5).clamp(0.0, (self.w - 1) as f32);
                let gy = (e.y / sy - 0.5).clamp(0.0, (self.h - 1) as f32);
                let x0 = (gx.floor() as usize).min(self.w - 2);
                let y0 = (gy.floor() as usize).min(self.h - 2);
                let fx = gx - x0 as f32;
                let fy = gy - y0 as f32;
                let pesos = [
                    (x0, y0, (1.0 - fx) * (1.0 - fy)),
                    (x0 + 1, y0, fx * (1.0 - fy)),
                    (x0, y0 + 1, (1.0 - fx) * fy),
                    (x0 + 1, y0 + 1, fx * fy),
                ];
                for (x, y, p) in pesos {
                    let i = y * self.w + x;
                    let c = e.pg * p;
                    self.campos[0][i] += c;
                    self.campos[1][i] += c * e.assinatura.0;
                    self.campos[2][i] += c * e.assinatura.1;
                    self.campos[3][i] += e.generico * p;
                }
            }
            let raio = (self.nucleo.len() / 2) as i32;
            for c in 0..CAMADAS {
                if c == 3 && emissoras.iter().all(|e| e.generico == 0.0) {
                    continue;
                }
                let campo = &mut self.campos[c];
                // Linhas.
                for y in 0..self.h {
                    let linha = &campo[y * self.w..(y + 1) * self.w];
                    for x in 0..self.w {
                        let mut s = 0.0;
                        let k0 = (x as i32 - raio).max(0);
                        let k1 = (x as i32 + raio).min(self.w as i32 - 1);
                        for k in k0..=k1 {
                            s += linha[k as usize] * self.nucleo[(k - x as i32 + raio) as usize];
                        }
                        self.tmp[y * self.w + x] = s;
                    }
                }
                // Colunas.
                for x in 0..self.w {
                    for y in 0..self.h {
                        let mut s = 0.0;
                        let k0 = (y as i32 - raio).max(0);
                        let k1 = (y as i32 + raio).min(self.h as i32 - 1);
                        for k in k0..=k1 {
                            s += self.tmp[k as usize * self.w + x] * self.nucleo[(k - y as i32 + raio) as usize];
                        }
                        campo[y * self.w + x] = s;
                    }
                }
            }
        }

        /// Valor no ponto (x, y) do mundo, interpolado.
        #[inline(always)]
        pub fn ler(&self, camada: usize, x: f32, y: f32) -> f32 {
            let (sx, sy) = (WORLD_WIDTH / self.w as f32, WORLD_HEIGHT / self.h as f32);
            let gx = (x / sx - 0.5).clamp(0.0, (self.w - 1) as f32);
            let gy = (y / sy - 0.5).clamp(0.0, (self.h - 1) as f32);
            let x0 = (gx.floor() as usize).min(self.w - 2);
            let y0 = (gy.floor() as usize).min(self.h - 2);
            let fx = gx - x0 as f32;
            let fy = gy - y0 as f32;
            let c = &self.campos[camada];
            let i = y0 * self.w + x0;
            c[i] * (1.0 - fx) * (1.0 - fy) + c[i + 1] * fx * (1.0 - fy) + c[i + self.w] * (1.0 - fx) * fy + c[i + self.w + 1] * fx * fy
        }
    }

    /// Leituras de sensor como o motor faz (casa e as 4 vizinhas da malha
    /// 128×72), para cada emissora.
    fn sensores(emissoras: &[Emissora], valor: impl Fn(usize) -> f32) -> Vec<[f32; 3]> {
        emissoras
            .iter()
            .map(|e| {
                let i = casa_quimica(e.x, e.y);
                let (x, y) = (i % FIELD_WIDTH, i / FIELD_WIDTH);
                let idx = |x: usize, y: usize| y * FIELD_WIDTH + x;
                let centro = valor(i);
                let gx = valor(idx((x + 1).min(FIELD_WIDTH - 1), y)) - valor(idx(x.saturating_sub(1), y));
                let gy = valor(idx(x, y.saturating_sub(1))) - valor(idx(x, (y + 1).min(FIELD_HEIGHT - 1)));
                [centro, gx, gy]
            })
            .collect()
    }

    fn centro_casa(i: usize) -> (f32, f32) {
        let (sx, sy) = (WORLD_WIDTH / FIELD_WIDTH as f32, WORLD_HEIGHT / FIELD_HEIGHT as f32);
        (((i % FIELD_WIDTH) as f32 + 0.5) * sx, ((i / FIELD_WIDTH) as f32 + 0.5) * sy)
    }

    pub fn bancada(emissoras_reais: Option<&[Emissora]>, motor_us: Option<f64>, repeticoes: usize) {
        println!("\n## 4. Feromônio das células por malha (alcance 500)\n");
        if let (Some(e), Some(t)) = (emissoras_reais, motor_us) {
            println!("Motor real (`PheromoneField::rebuild` só com as {} células, com paredes): {t:.1} µs por tick.\n", e.len());
        }
        println!("Camadas: PG, assinatura x, assinatura y e um genérico. Sem paredes (ver relatório).\n");
        println!("| Emissoras | Versão | µs por tick | Ganho | Erro máx. no sensor (ppm) | Erro máx. no gradiente (ppm) | PG máx. (ppm) |");
        println!("|---:|---|---:|---:|---:|---:|---:|");
        let mut casos: Vec<(String, Vec<Emissora>)> = Vec::new();
        if let Some(e) = emissoras_reais {
            casos.push((format!("{} (motor)", e.len()), e.to_vec()));
        }
        for n in [100usize, 300, 1_000, 2_000, 3_000] {
            casos.push((n.to_string(), emissoras_sinteticas(n, n as u64)));
        }
        let nucleos = pf::nucleos();
        for (rotulo, em) in &casos {
            let mut campos: [Vec<f32>; CAMADAS] = std::array::from_fn(|_| vec![0.0; FIELD_CELLS]);
            let (t_dir, _) = medir(repeticoes, || direto(em, &mut campos));
            direto(em, &mut campos);
            let ref_s = sensores(em, |i| campos[0][i]);
            let pg_max = campos[0].iter().cloned().fold(0.0f32, f32::max);
            println!("| {rotulo} | atual: gaussiana por emissora | {:.1} | 1,00× | — | — | {pg_max:.3} |", t_dir * 1000.0);
            {
                let mut c2: [Vec<f32>; CAMADAS] = std::array::from_fn(|_| vec![0.0; FIELD_CELLS]);
                let (t, _) = medir(repeticoes, || nucleo_por_casa(&nucleos, em, &mut c2));
                let s = sensores(em, |i| c2[0][i]);
                let (mut e_c, mut e_g) = (0.0f32, 0.0f32);
                for (p, q) in s.iter().zip(ref_s.iter()) {
                    e_c = e_c.max((p[0] - q[0]).abs());
                    e_g = e_g.max((p[1] - q[1]).abs()).max((p[2] - q[2]).abs());
                }
                println!("| {rotulo} | núcleo pronto por casa (emissora no centro da casa) | {:.1} | {:.2}× | {e_c:.3} | {e_g:.3} | |", t * 1000.0, t_dir / t);
            }
            for (w, h, nome) in [(128usize, 72usize, "malha 128×72"), (64, 36, "pirâmide 64×36"), (32, 18, "pirâmide 32×18")] {
                let mut m = Malha::nova(w, h);
                let (t, _) = medir(repeticoes, || m.construir(em));
                m.construir(em);
                let s = if w == FIELD_WIDTH {
                    sensores(em, |i| m.campos[0][i])
                } else {
                    sensores(em, |i| {
                        let (x, y) = centro_casa(i);
                        m.ler(0, x, y)
                    })
                };
                let mut e_c = 0.0f32;
                let mut e_g = 0.0f32;
                for (p, q) in s.iter().zip(ref_s.iter()) {
                    e_c = e_c.max((p[0] - q[0]).abs());
                    e_g = e_g.max((p[1] - q[1]).abs()).max((p[2] - q[2]).abs());
                }
                println!("| {rotulo} | {nome} | {:.1} | {:.2}× | {e_c:.3} | {e_g:.3} | |", t * 1000.0, t_dir / t);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Retrato do motor (só no CI: precisa da biblioteca, que usa macroquad)
// ---------------------------------------------------------------------------

#[cfg(not(prototipo_sem_motor))]
mod motor {
    use super::*;
    use new_gods_unlimited::{
        environment::{
            flow::{FlowField, FlowPreset},
            map::MapDefinition,
        },
        simulation::pheromone::PheromoneField,
        simulation::world::{
            AntiCrammingConfig, DEFAULT_MENTAL_ENERGY_COST, FOOD_ENERGY, InitialNeuralConfiguration, MAX_ENERGY,
            MIN_EXCLUSION_DISTANCE, World,
        },
    };


    // --- Leitura da run validada: cópia de `benchmark_simulacao.rs` (o
    // estudo não mexe naquele arquivo). ---
    use std::{fs::File, io::{self, BufReader, Read}, path::Path};
    use new_gods_unlimited::simulation::genome::{
        Genome, LEGACY_V1_GENOME_BYTES, PRE_FOOD_SENSOR_RANGE_GENOME_BYTES, PRE_MUTATOR_GENOME_BYTES,
        PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES,
    };
    const RUN_MAGIC: [u8; 8] = *b"ECSRUN01";
    const MAX_RUN_FORMAT_VERSION: u32 = 28;
    const MAX_VALIDATED_GENOMES: usize = 20_000;

fn load_founder_genomes(path: &Path) -> Result<Vec<Genome>, String> {
    let mut reader = BufReader::new(
        File::open(path)
            .map_err(|error| format!("não foi possível abrir {}: {error}", path.display()))?,
    );
    let version = read_run_header(&mut reader).map_err(|error| error.to_string())?;
    if !(1..=MAX_RUN_FORMAT_VERSION).contains(&version) {
        return Err(format!(
            "{} usa versão {version}; o benchmark lê runs entre V1 e V{MAX_RUN_FORMAT_VERSION}.",
            path.display()
        ));
    }
    skip_exact(&mut reader, 8 + 8 + 4) // id, tick e população do cabeçalho
        .map_err(|error| error.to_string())?;
    skip_engine_settings(&mut reader, version).map_err(|error| error.to_string())?;
    let world = read_world_for_run_version(&mut reader, version)
        .map_err(|error| format!("checkpoint inválido em {}: {error}", path.display()))?;
    Ok(world
        .organisms
        .into_iter()
        .map(|organism| organism.genome)
        .collect())
}

fn skip_engine_settings(reader: &mut impl Read, version: u32) -> io::Result<()> {
    skip_exact(reader, 8)?; // seed
    if version >= 5 {
        skip_exact(reader, 1)?; // modo Amadeus
    }
    if version >= 8 {
        skip_exact(reader, 4)?; // configuração neural inicial
    }
    if version >= 7 {
        skip_exact(reader, 4)?; // preset de corrente
    }
    // intensidade, anti-cramming, metabolismo, emissões, alimento,
    // reprodução e população inicial.
    skip_exact(reader, 4 + 1 + 4 + 4 + 4 + 4)?;
    if version >= 4 {
        skip_exact(reader, 4)?; // emissão da área fértil
    }
    // vida e energia do fito; V18 acrescentou multiplicação sob luz.
    skip_exact(reader, 4 + 4)?;
    if version >= 18 {
        skip_exact(reader, 4)?;
    }
    skip_exact(reader, 4 + 4 + 8)?;
    if version >= 9 {
        let count = read_u32(reader)? as usize;
        if count > MAX_VALIDATED_GENOMES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "lista de genomas excede o limite seguro",
            ));
        }
        let bytes_per_genome = if version >= 17 {
            PRE_MUTATOR_GENOME_BYTES
        } else if version >= 16 {
            PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES
        } else if version >= 10 {
            PRE_FOOD_SENSOR_RANGE_GENOME_BYTES
        } else {
            LEGACY_V1_GENOME_BYTES
        };
        skip_exact(reader, count * bytes_per_genome)?;
    }
    Ok(())
}

fn read_world_for_run_version(reader: &mut impl Read, version: u32) -> io::Result<World> {
    match version {
        1 => World::read_checkpoint_v1(reader),
        2 => World::read_checkpoint_v2(reader),
        3 => World::read_checkpoint_v3(reader),
        4 | 5 => World::read_checkpoint_v4(reader),
        6..=9 => World::read_checkpoint_pre_pheromone(reader),
        10 => World::read_checkpoint_pre_donation(reader),
        11 => World::read_checkpoint_pre_world_expansion(reader),
        12 => World::read_checkpoint_pre_longevity(reader),
        13 => World::read_checkpoint_pre_event_counters(reader),
        14 => World::read_checkpoint_pre_age_counters(reader),
        15 => World::read_checkpoint_pre_food_sensor_range(reader),
        16 => World::read_checkpoint_pre_neural_node_activity(reader),
        17 | 18 => World::read_checkpoint_pre_food_pheromone(reader),
        19 => World::read_checkpoint_pre_age_sensor(reader),
        20 => World::read_checkpoint_pre_phyto_energy(reader),
        21 => World::read_checkpoint_pre_phyto_colony(reader),
        22 => World::read_checkpoint_pre_phyto_membrane(reader),
        23 => World::read_checkpoint_pre_burn_motor(reader),
        24 => World::read_checkpoint_pre_biomass(reader),
        25 => World::read_checkpoint_pre_fatigue(reader),
        26 => World::read_checkpoint_pre_mutators(reader),
        27 => World::read_checkpoint_pre_neuron_genes(reader),
        28 => World::read_checkpoint(reader),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "versão de checkpoint desconhecida",
        )),
    }
}

fn read_run_header(reader: &mut impl Read) -> io::Result<u32> {
    let mut magic = [0; RUN_MAGIC.len()];
    reader.read_exact(&mut magic)?;
    let version = read_u32(reader)?;
    if magic != RUN_MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "não é uma run ECSRUN01",
        ));
    }
    Ok(version)
}

fn read_u32(reader: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_u64(reader: &mut impl Read) -> io::Result<u64> {
    let mut bytes = [0; 8];
    reader.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

fn skip_exact(reader: &mut impl Read, bytes: usize) -> io::Result<()> {
    let mut discarded = vec![0; bytes];
    reader.read_exact(&mut discarded)
}

    /// Fontes de PF como o motor (V6.0.2 e V6.1.0): uma por colônia, no centro
    /// dela, com peso = nº de fitos; mais a biomassa com o cheiro configurado.
    /// Pesos em Q8 (1 fito = 256).
    fn fontes_por_colonia(world: &World) -> Vec<u32> {
        let mut somas: std::collections::BTreeMap<u32, (f64, f64, u32)> = Default::default();
        for p in &world.food {
            let e = somas.entry(p.colony).or_default();
            e.0 += p.position.x as f64;
            e.1 += p.position.y as f64;
            e.2 += 1;
        }
        let mut c = vec![0u32; FIELD_CELLS];
        for (_, (sx, sy, n)) in somas {
            c[casa_quimica((sx / n as f64) as f32, (sy / n as f64) as f32)] += n * PESO_FITO;
        }
        let cheiro = world.biomass_settings.smell;
        if cheiro > 0.0 {
            for b in &world.biomass {
                c[casa_quimica(b.position.x, b.position.y)] += (cheiro * b.energy / 50.0 * PESO_FITO as f32).round() as u32;
            }
        }
        c
    }

    /// Mundo do cenário "sessao" do benchmark: população 100 com os
    /// fundadores da run validada (Val 2 + genomas da população de
    /// referência), anti-cramming ligado, seed 42.
    pub fn retrato(run: &str, aquecimento: u64, ticks: usize) -> Retrato {
        let seed = 42;
        let fundadores = load_founder_genomes(Path::new(run)).expect("run validada");
        let mut world = World::new_with_initial_population(seed, 100, MapDefinition::default(), InitialNeuralConfiguration::ValidatedV2, &fundadores);
        world.set_anti_cramming(AntiCrammingConfig { enabled: true, force: 1.0, exclusion_distance: MIN_EXCLUSION_DISTANCE });
        let flow = FlowField::new(seed).with_preset(FlowPreset::Classic).with_intensity(1.0);
        let passo = |w: &mut World| {
            w.tick(&flow, 0.12, 0.12, 600, FOOD_ENERGY, DEFAULT_MENTAL_ENERGY_COST, MAX_ENERGY, 5_000.0);
        };
        let t = Instant::now();
        for _ in 0..aquecimento {
            passo(&mut world);
        }
        eprintln!("aquecimento de {aquecimento} ticks em {:.1} s", t.elapsed().as_secs_f64());
        let fitos: Vec<Fito> = world
            .food
            .iter()
            .map(|p| {
                let mut links = [0u32; MAX_LINKS];
                let ligados = p.linked_ids();
                links[..ligados.len()].copy_from_slice(ligados);
                Fito {
                    x: p.position.x,
                    y: p.position.y,
                    id: p.id,
                    colonia: p.colony,
                    coesao: p.cohesion,
                    pin: p.channel_fractions()[2],
                    links,
                    n_links: ligados.len() as u8,
                    no: p.node,
                }
            })
            .collect();
        let emissoras: Vec<Emissora> = world
            .organisms
            .iter()
            .map(|o| {
                let a = o.genome.pheromone_signature();
                Emissora { x: o.position.x, y: o.position.y, pg: 1.0, assinatura: (a.x, a.y), generico: 0.0 }
            })
            .collect();
        // Feromônio das células como o motor faz hoje (com paredes).
        let mapa = MapDefinition::default();
        let mut campo = PheromoneField::default();
        let (t, _) = medir(25, || campo.rebuild(&world.organisms, &[], &mapa));
        let feromonio_us = t * 1000.0;
        let mut contagens = Vec::with_capacity(ticks);
        let mut contagens_colonia = Vec::with_capacity(ticks);
        let mut celulas = Vec::with_capacity(ticks);
        for _ in 0..ticks {
            passo(&mut world);
            contagens.push(contar(world.food.iter().map(|p| (p.position.x, p.position.y))));
            contagens_colonia.push(fontes_por_colonia(&world));
            celulas.push(world.organisms.len());
        }
        eprintln!("células durante a gravação: {} a {}", celulas.iter().min().unwrap_or(&0), celulas.iter().max().unwrap_or(&0));
        Retrato {
            origem: format!(
                "motor, cenário sessão (população de referência), seed {seed}, {aquecimento} ticks de aquecimento, {} células vivas",
                emissoras.len()
            ),
            fitos,
            contagens,
            contagens_colonia: Some(contagens_colonia),
            emissoras,
            feromonio_motor_us: Some(feromonio_us),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tem = |f: &str| args.iter().any(|a| a == f);
    let valor = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let repeticoes: usize = valor("--repeticoes").and_then(|v| v.parse().ok()).unwrap_or(15);
    let threads_max: usize = valor("--threads").and_then(|v| v.parse().ok()).unwrap_or(8);
    let ticks: usize = valor("--ticks").and_then(|v| v.parse().ok()).unwrap_or(200);
    println!("# Bancada: determinismo forte e inteiros\n");
    println!(
        "Threads disponíveis: {}; repetições por medida: {repeticoes} (mediana).",
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
    );

    #[allow(unused_mut)]
    let mut retrato: Option<Retrato> = None;
    #[cfg(not(prototipo_sem_motor))]
    if tem("--motor") {
        let aquecimento: u64 = valor("--aquecimento").and_then(|v| v.parse().ok()).unwrap_or(15_000);
        let run = valor("--motor").filter(|v| !v.starts_with("--")).unwrap_or_else(|| "dados-de-teste/populacao-referencia.ecosrun".into());
        retrato = Some(motor::retrato(&run, aquecimento, ticks));
    }
    #[cfg(prototipo_sem_motor)]
    if tem("--motor") {
        eprintln!("--motor precisa da biblioteca: rode com cargo.");
    }
    let sintetico = retrato_sintetico(5_400, ticks, 200);
    let fontes: Vec<&Retrato> = match &retrato {
        Some(r) => vec![r, &sintetico],
        None => vec![&sintetico],
    };

    sorteio::bancada(repeticoes);
    for r in &fontes {
        println!("\n---\n\n# Dados: {}", r.origem);
        molas::bancada(&r.fitos, repeticoes, threads_max);
        pf::bancada("uma fonte por fito", &r.contagens, repeticoes.min(7));
        if let Some(c) = &r.contagens_colonia {
            pf::bancada("uma fonte por colônia + biomassa (como o motor)", c, repeticoes.min(7));
        }
    }
    piramide::bancada(retrato.as_ref().map(|r| r.emissoras.as_slice()), retrato.as_ref().and_then(|r| r.feromonio_motor_us), repeticoes);
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pequeno() -> Retrato {
        retrato_sintetico(1_500, 20, 50)
    }

    #[test]
    fn molas_inteiras_iguais_em_qualquer_ordem_e_threads() {
        let r = pequeno();
        for modo in [molas::Modo::Hibrido, molas::Modo::Inteiro] {
            let h = molas::hash_inteiro(&r.fitos, modo, 1);
            for th in [2, 4, 8] {
                assert_eq!(molas::hash_inteiro(&r.fitos, modo, th), h, "{modo:?} {th} threads");
            }
            let espelho = molas::espelhar(&r.fitos);
            // Ids espelhados mudam o hash por id; compara pelas forças
            // reordenadas para o id original.
            let a = molas::par_uma_vez(&r.fitos, modo, 1);
            let b = molas::par_uma_vez(&espelho, modo, 3);
            let max = r.fitos.iter().map(|f| f.id).max().unwrap() + 1;
            for (i, f) in r.fitos.iter().enumerate() {
                let j = espelho.binary_search_by_key(&(max - f.id), |g| g.id).unwrap();
                assert_eq!(a.forcas[i].0.to_bits(), b.forcas[j].0.to_bits(), "{modo:?} fito {}", f.id);
                assert_eq!(a.forcas[i].1.to_bits(), b.forcas[j].1.to_bits());
                assert_eq!(a.vizinhos[i], b.vizinhos[j]);
            }
        }
    }

    #[test]
    fn molas_inteiras_perto_da_atual() {
        let r = pequeno();
        let a = molas::atual(&r.fitos, 1);
        let b = molas::par_uma_vez(&r.fitos, molas::Modo::Hibrido, 1);
        assert_eq!(a.rompidas, b.rompidas);
        assert_eq!(a.novas, b.novas);
        for (p, q) in a.forcas.iter().zip(b.forcas.iter()) {
            assert!((p.0 - q.0).abs() < 1e-3 && (p.1 - q.1).abs() < 1e-3, "{p:?} × {q:?}");
        }
        assert_eq!(a.vizinhos, b.vizinhos);
    }

    #[test]
    fn pf_por_diferenca_identico_ao_completo() {
        let r = pequeno();
        let n = pf::nucleos();
        let mut campo = vec![0i64; FIELD_CELLS];
        let mut completo = vec![0i64; FIELD_CELLS];
        pf::completo_int(&n, &r.contagens[0], &mut campo);
        for k in 1..r.contagens.len() {
            pf::diferenca(&n, &r.contagens[k - 1], &r.contagens[k], &mut campo);
            pf::completo_int(&n, &r.contagens[k], &mut completo);
            assert_eq!(campo, completo, "tick {k}");
        }
    }
}
