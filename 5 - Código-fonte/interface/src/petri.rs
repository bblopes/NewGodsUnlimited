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

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use new_gods_unlimited::laboratorio::placa::{corrente_da_placa, Placa};
use new_gods_unlimited::simulation::genome::Genome;

use crate::engine::EnvSettings;

/// V13.3.1: a placa, a bateria e os indicadores moram na biblioteca
/// (`laboratorio`), para a mesma bateria rodar também no `ngu-placa`.
pub use new_gods_unlimited::laboratorio::bateria::Experimento;
pub use new_gods_unlimited::laboratorio::placa::{Indicadores as Amostra, AMOSTRA_A_CADA, LADO_DA_PLACA};

/// Fitos desenhados por placa (a contagem continua exata).
const MAX_FITOS_NO_QUADRO: usize = 2_000;
/// Ticks por lote em cada velocidade; a última roda o máximo que der.
const LOTES: [u32; 6] = [1, 4, 16, 64, 256, 0];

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

fn quadro_da_placa(p: &Placa) -> PlacaQuadro {
    let passo = (p.world.food.len() / MAX_FITOS_NO_QUADRO).max(1);
    PlacaQuadro {
        rotulo: p.rotulo.clone(),
        seed: p.seed.clone(),
        celulas: p.world.organisms.iter().map(|o| [o.position.x, o.position.y, o.physical_radius()]).collect(),
        fitos: p.world.food.iter().step_by(passo).map(|f| [f.position.x, f.position.y]).collect(),
        vivas: p.world.organisms.len(),
        n_fitos: p.world.food.len(),
        energia_media: p.energia_media(),
        nascimentos: p.world.births_total,
        mortes: p.world.deaths_total,
        sol: p.world.sun.intensity,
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
    let flow = corrente_da_placa();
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
                    let (fitos, celulas) = (exp.fitos, exp.celulas);
                    placas = exp
                        .placas
                        .into_par_iter()
                        .map(|spec| Placa::nova_com_intervalo(spec, &genoma, fitos, celulas, AMOSTRA_A_CADA))
                        .collect();
                    versao += 1;
                    rodando = false;
                }
                Ordem::Simples(PetriComando::Rodar { valor }) => rodando = valor,
                Ordem::Simples(PetriComando::Velocidade { valor }) => velocidade = valor.min(LOTES.len() - 1),
                Ordem::Simples(PetriComando::Regras { placa, env }) => {
                    for (i, p) in placas.iter_mut().enumerate() {
                        if placa.is_none() || placa == Some(i) {
                            p.aplicar_regras(env.clone());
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
                placas: placas.iter().map(quadro_da_placa).collect(),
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
    use new_gods_unlimited::laboratorio::placa::PlacaSpec;

    /// A placa da interface é a mesma da biblioteca: o quadro reflete o mundo.
    #[test]
    fn quadro_mostra_a_placa() {
        let spec = PlacaSpec { env: EnvSettings::default(), seed: "42".into(), rotulo: "A".into() };
        let p = Placa::nova(spec, &Genome::baseline(), 3);
        let q = quadro_da_placa(&p);
        assert_eq!(q.vivas, 1);
        assert_eq!(q.n_fitos, p.world.food.len());
        assert_eq!(q.rotulo, "A");
    }
}
