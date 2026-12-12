//! V13.1.0: Placa de Petri.
//!
//! Cada placa é um `World` próprio, com a sua seed e as suas regras. As placas
//! nunca conversam entre si: uma não muda o sorteio da outra, e por isso uma
//! placa serve de grupo de controle para as demais. A placa ocupa o canto
//! (0, 0)–(300, 300) de um mundo de tamanho normal (`MapDefinition::arena`):
//! tudo que nasce ou se move fica preso nesse quadrado.
//!
//! As placas rodam em paralelo (uma por núcleo) e nunca param: o experimento
//! só pausa quando a pessoa pausa.

use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use macroquad::prelude::vec2;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use new_gods_unlimited::config::{WORLD_HEIGHT, WORLD_WIDTH};
use new_gods_unlimited::environment::flow::FlowField;
use new_gods_unlimited::environment::map::MapDefinition;
use new_gods_unlimited::simulation::genome::Genome;
use new_gods_unlimited::simulation::world::World;

use crate::engine::{aplicar_regras_na_placa, EnvSettings};

/// Lado da placa, em unidades do mundo.
pub const LADO_DA_PLACA: f32 = 300.0;
/// Uma amostra de demografia a cada tantos ticks.
const AMOSTRA_A_CADA: u64 = 250;
/// Amostras guardadas por placa (250 × 40.000 = 10 milhões de ticks).
const MAX_AMOSTRAS: usize = 40_000;
/// Fitos desenhados por placa (a contagem continua exata).
const MAX_FITOS_NO_QUADRO: usize = 2_000;
/// Ticks por lote em cada velocidade; a última roda o máximo que der.
const LOTES: [u32; 6] = [1, 4, 16, 64, 256, 0];

/// O que a interface manda para montar uma placa.
#[derive(Clone, Debug, Deserialize)]
pub struct PlacaSpec {
    pub env: EnvSettings,
    /// Texto, porque seeds de 64 bits não cabem num número do JavaScript.
    pub seed: String,
    #[serde(default)]
    pub rotulo: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Experimento {
    pub placas: Vec<PlacaSpec>,
    /// Indivíduo da célula de cada placa (mesma chave da população inicial).
    pub neural: String,
    /// Fitos colocados no centro no começo (cada um vira uma colônia).
    #[serde(default = "um")]
    pub fitos: usize,
}

fn um() -> usize {
    1
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PlacaQuadro {
    pub rotulo: String,
    pub seed: String,
    /// x, y e raio de cada célula.
    pub celulas: Vec<[f32; 3]>,
    /// x e y de cada fito (no máximo `MAX_FITOS_NO_QUADRO`).
    pub fitos: Vec<[f32; 2]>,
    pub vivas: usize,
    pub n_fitos: usize,
    pub energia_media: f32,
    pub nascimentos: u64,
    pub mortes: u64,
    pub sol: f32,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PetriQuadro {
    pub montado: bool,
    pub tick: u64,
    pub rodando: bool,
    pub velocidade: usize,
    pub tps: f32,
    pub lado: f32,
    pub versao: u64,
    pub placas: Vec<PlacaQuadro>,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Amostra {
    pub tick: u64,
    pub vivas: usize,
    pub fitos: usize,
    pub energia_media: f32,
    pub nascimentos: u64,
    pub mortes: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PetriDemografia {
    /// Muda a cada montagem: a interface descarta o que tinha.
    pub versao: u64,
    /// Por placa, só as amostras depois de `desde`.
    pub placas: Vec<Vec<Amostra>>,
}

/// Comandos simples que a interface manda direto.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PetriComando {
    Rodar { valor: bool },
    Velocidade { valor: usize },
    /// Regras novas para uma placa (`placa`) ou para todas (`None`).
    Regras { placa: Option<usize>, env: EnvSettings },
    Limpar,
}

enum Ordem {
    Montar(Experimento, Genome),
    Simples(PetriComando),
}

struct Placa {
    world: World,
    env: EnvSettings,
    seed: String,
    rotulo: String,
    amostras: Vec<Amostra>,
}

/// Abiogênese proporcional à área: a placa recebe a mesma densidade de fito
/// espontâneo que o mundo inteiro receberia.
fn fracao_da_area() -> f32 {
    (LADO_DA_PLACA * LADO_DA_PLACA) / (WORLD_WIDTH * WORLD_HEIGHT)
}

fn seed_de(texto: &str) -> u64 {
    texto.trim().parse::<u64>().unwrap_or_else(|_| {
        // FNV-1a: texto livre vira uma seed estável.
        texto.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
    })
}

impl Placa {
    fn nova(spec: PlacaSpec, genoma: &Genome, fitos: usize) -> Self {
        let env = spec.env.sanitized();
        let mut map = MapDefinition::empty();
        // Luz em toda a placa: quem regula é a intensidade do sol nas regras.
        let luz = vec![255u8; map.cell_count()];
        map.set_sunlight_values(&luz);
        map.arena = vec2(LADO_DA_PLACA, LADO_DA_PLACA);
        let mut world = World::new_with_map(seed_de(&spec.seed), 0, map);
        aplicar_regras_na_placa(&mut world, &env);
        let centro = LADO_DA_PLACA * 0.5;
        for i in 0..fitos.clamp(1, 200) {
            let p = if i == 0 {
                vec2(centro, centro)
            } else {
                let a = i as f32 * 2.399_963; // ângulo áureo
                let r = 9.0 * (i as f32).sqrt();
                vec2(centro + r * a.cos(), centro + r * a.sin())
            };
            world.insert_phytoplankton_at(p);
        }
        world.insert_organism_with_genome_at(vec2(LADO_DA_PLACA * 0.15, centro), genoma.clone());
        let mut placa = Self { world, env, seed: spec.seed, rotulo: spec.rotulo, amostras: Vec::new() };
        placa.amostrar();
        placa
    }

    fn passo(&mut self, flow: &FlowField) {
        if self.env.pressure_wave_on {
            self.world.sun.intensity = self.env.wave_intensity(self.world.tick);
        }
        let emissao = self.env.emission * fracao_da_area();
        self.world.tick(
            flow,
            emissao,
            emissao,
            self.env.lifetime,
            self.env.food_energy,
            self.env.mental,
            self.env.min_repro,
            self.env.limit,
        );
        if self.world.tick % AMOSTRA_A_CADA == 0 {
            self.amostrar();
        }
    }

    fn energia_media(&self) -> f32 {
        let n = self.world.organisms.len();
        if n == 0 {
            0.0
        } else {
            self.world.organisms.iter().map(|o| o.energy).sum::<f32>() / n as f32
        }
    }

    fn amostrar(&mut self) {
        if self.amostras.len() >= MAX_AMOSTRAS {
            return;
        }
        self.amostras.push(Amostra {
            tick: self.world.tick,
            vivas: self.world.organisms.len(),
            fitos: self.world.food.len(),
            energia_media: self.energia_media(),
            nascimentos: self.world.births_total,
            mortes: self.world.deaths_total,
        });
    }

    fn quadro(&self) -> PlacaQuadro {
        let passo = (self.world.food.len() / MAX_FITOS_NO_QUADRO).max(1);
        PlacaQuadro {
            rotulo: self.rotulo.clone(),
            seed: self.seed.clone(),
            celulas: self
                .world
                .organisms
                .iter()
                .map(|o| [o.position.x, o.position.y, o.physical_radius()])
                .collect(),
            fitos: self.world.food.iter().step_by(passo).map(|f| [f.position.x, f.position.y]).collect(),
            vivas: self.world.organisms.len(),
            n_fitos: self.world.food.len(),
            energia_media: self.energia_media(),
            nascimentos: self.world.births_total,
            mortes: self.world.deaths_total,
            sol: self.world.sun.intensity,
        }
    }
}

struct Compartilhado {
    quadro: Mutex<Arc<PetriQuadro>>,
    /// Cópia das amostras por placa, atualizada a cada publicação.
    demografia: Mutex<(u64, Vec<Vec<Amostra>>)>,
}

pub struct Petri {
    ordens: Mutex<mpsc::Sender<Ordem>>,
    shared: Arc<Compartilhado>,
}

impl Petri {
    pub fn iniciar() -> Self {
        let (tx, rx) = mpsc::channel();
        let shared = Arc::new(Compartilhado {
            quadro: Mutex::new(Arc::new(PetriQuadro { lado: LADO_DA_PLACA, ..Default::default() })),
            demografia: Mutex::new((0, Vec::new())),
        });
        let s = Arc::clone(&shared);
        thread::Builder::new()
            .name("placa-de-petri".into())
            .spawn(move || trabalhador(rx, s))
            .expect("thread da Placa de Petri");
        Self { ordens: Mutex::new(tx), shared }
    }

    pub fn montar(&self, experimento: Experimento, genoma: Genome) {
        if let Ok(tx) = self.ordens.lock() {
            let _ = tx.send(Ordem::Montar(experimento, genoma));
        }
    }

    pub fn comando(&self, comando: PetriComando) {
        if let Ok(tx) = self.ordens.lock() {
            let _ = tx.send(Ordem::Simples(comando));
        }
    }

    pub fn quadro(&self) -> PetriQuadro {
        self.shared.quadro.lock().map(|q| (**q).clone()).unwrap_or_default()
    }

    /// Amostras de cada placa a partir do índice `desde` (o que a interface já tem).
    pub fn demografia(&self, versao: u64, desde: usize) -> PetriDemografia {
        let Ok(d) = self.shared.demografia.lock() else { return PetriDemografia::default() };
        let inicio = if d.0 == versao { desde } else { 0 };
        PetriDemografia {
            versao: d.0,
            placas: d.1.iter().map(|a| a.get(inicio.min(a.len())..).unwrap_or(&[]).to_vec()).collect(),
        }
    }
}

fn trabalhador(rx: mpsc::Receiver<Ordem>, shared: Arc<Compartilhado>) {
    let flow = FlowField::new(1).with_intensity(0.0);
    let mut placas: Vec<Placa> = Vec::new();
    let mut rodando = false;
    let mut velocidade = 2usize;
    let mut versao = 0u64;
    let mut tps = 0.0f32;
    let mut ultimo_quadro = Instant::now() - Duration::from_secs(1);
    let mut janela = (Instant::now(), 0u64);
    loop {
        let mut mudou = false;
        // Sem nada para fazer, espera a próxima ordem em vez de girar.
        let primeira = if rodando && !placas.is_empty() {
            rx.try_recv().ok()
        } else {
            match rx.recv_timeout(Duration::from_millis(50)) {
                Ok(o) => Some(o),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        };
        let mut pendentes: Vec<Ordem> = primeira.into_iter().collect();
        pendentes.extend(rx.try_iter());
        for ordem in pendentes {
            mudou = true;
            match ordem {
                Ordem::Montar(exp, genoma) => {
                    let fitos = exp.fitos;
                    placas = exp.placas.into_par_iter().map(|spec| Placa::nova(spec, &genoma, fitos)).collect();
                    versao += 1;
                    rodando = false;
                }
                Ordem::Simples(PetriComando::Rodar { valor }) => rodando = valor,
                Ordem::Simples(PetriComando::Velocidade { valor }) => velocidade = valor.min(LOTES.len() - 1),
                Ordem::Simples(PetriComando::Regras { placa, env }) => {
                    let env = env.sanitized();
                    for (i, p) in placas.iter_mut().enumerate() {
                        if placa.is_none() || placa == Some(i) {
                            p.env = env.clone();
                            aplicar_regras_na_placa(&mut p.world, &p.env);
                        }
                    }
                }
                Ordem::Simples(PetriComando::Limpar) => {
                    placas.clear();
                    versao += 1;
                    rodando = false;
                }
            }
        }

        if rodando && !placas.is_empty() {
            let inicio = Instant::now();
            let lote = LOTES[velocidade];
            if lote > 0 {
                placas.par_iter_mut().for_each(|p| {
                    for _ in 0..lote {
                        p.passo(&flow);
                    }
                });
                janela.1 += lote as u64;
                // Velocidades baixas: ~60 lotes por segundo.
                let alvo = Duration::from_millis(16);
                let gasto = inicio.elapsed();
                if gasto < alvo {
                    thread::sleep(alvo - gasto);
                }
            } else {
                // Máxima: lotes de 64 até ~30 ms.
                let mut feitos = 0u64;
                while inicio.elapsed() < Duration::from_millis(30) {
                    placas.par_iter_mut().for_each(|p| {
                        for _ in 0..64 {
                            p.passo(&flow);
                        }
                    });
                    feitos += 64;
                }
                janela.1 += feitos;
            }
            let dt = janela.0.elapsed().as_secs_f32();
            if dt >= 0.5 {
                tps = janela.1 as f32 / dt;
                janela = (Instant::now(), 0);
            }
            mudou = true;
        }

        if mudou && ultimo_quadro.elapsed() >= Duration::from_millis(30) {
            ultimo_quadro = Instant::now();
            let quadro = PetriQuadro {
                montado: !placas.is_empty(),
                tick: placas.first().map(|p| p.world.tick).unwrap_or(0),
                rodando,
                velocidade,
                tps: if rodando { tps } else { 0.0 },
                lado: LADO_DA_PLACA,
                versao,
                placas: placas.iter().map(Placa::quadro).collect(),
            };
            if let Ok(mut q) = shared.quadro.lock() {
                *q = Arc::new(quadro);
            }
            if let Ok(mut d) = shared.demografia.lock() {
                if d.0 != versao || d.1.len() != placas.len() {
                    *d = (versao, placas.iter().map(|p| p.amostras.clone()).collect());
                } else {
                    for (copia, p) in d.1.iter_mut().zip(&placas) {
                        if p.amostras.len() > copia.len() {
                            copia.extend_from_slice(&p.amostras[copia.len()..]);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placas_com_a_mesma_seed_e_as_mesmas_regras_dao_o_mesmo_resultado() {
        let spec = |seed: &str| PlacaSpec { env: EnvSettings::default(), seed: seed.into(), rotulo: String::new() };
        let genoma = Genome::baseline();
        let flow = FlowField::new(1).with_intensity(0.0);
        let mut a = Placa::nova(spec("42"), &genoma, 3);
        let mut b = Placa::nova(spec("42"), &genoma, 3);
        let mut c = Placa::nova(spec("43"), &genoma, 3);
        for _ in 0..2_000 {
            a.passo(&flow);
            b.passo(&flow);
            c.passo(&flow);
        }
        let estado = |p: &Placa| {
            let mut v = Vec::new();
            p.world.write_checkpoint(&mut v).unwrap();
            v
        };
        assert_eq!(estado(&a), estado(&b));
        assert!(a.world.food.iter().all(|f| f.position.x <= LADO_DA_PLACA && f.position.y <= LADO_DA_PLACA));
        assert_eq!(a.amostras.len(), 1 + 2_000 / AMOSTRA_A_CADA as usize);
        let _ = c;
    }
}
