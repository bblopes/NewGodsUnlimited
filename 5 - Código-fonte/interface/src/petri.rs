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

use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use new_gods_unlimited::laboratorio::bateria::Bateria;
use new_gods_unlimited::laboratorio::placa::{corrente_da_placa, Placa};
use new_gods_unlimited::laboratorio::registro::{self, agora_unix_ms, Evento, Execucao};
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
    /// V13.6.0: mancha de sol (raio 0 = luz na placa inteira) e o
    /// deslocamento dela agora (sol que anda).
    pub sol_mancha: f32,
    pub sol_desloc: [f32; 2],
    /// V13.6.1: cor genética, id e energia de cada célula (mesma ordem de `celulas`).
    pub cores: Vec<u32>,
    pub ids: Vec<u64>,
    /// V13.8.0: espécie de cada célula (vazio quando ninguém tem espécie) e
    /// canibais que esperam haver vegetarianos.
    pub especies: Vec<u8>,
    pub canibais_esperando: usize,
    pub energias: Vec<f32>,
    /// V13.6.1: placa vista por dentro (a do foco): todos os fitos, com a cor
    /// de cada um, a colônia e a grossura da membrana (-1 = não é nó).
    pub detalhe: bool,
    pub fito_estilo: Vec<u32>,
    pub fito_colonia: Vec<u32>,
    pub fito_membrana: Vec<f32>,
    /// Índices (em `fitos`) dos nós com a membrana queimando.
    pub fito_queima: Vec<u32>,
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
    /// V13.4.0: a bateria carregada (vazio se a placa foi montada sem bateria).
    pub bateria_id: String,
    pub bateria_nome: String,
    /// Já rodou: as regras e os fatores não mudam mais até encerrar.
    pub travada: bool,
    /// Ponto de conclusão da bateria (0 = sem ponto).
    pub ate_tick: u64,
    /// Chegou ao ponto de conclusão e pausou sozinha.
    pub concluido: bool,
    /// Encerrada: o log foi gravado e a placa não roda mais.
    pub encerrado: bool,
    /// Pasta do último log gravado.
    pub ultimo_log: String,
    /// V13.6.1: threads pedidas (0 = todos os núcleos), em uso e o máximo da máquina.
    pub threads: usize,
    pub threads_em_uso: usize,
    pub threads_max: usize,
    /// Placa vista por dentro (`None` = nenhuma).
    pub foco: Option<usize>,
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
    /// V13.6.1: quantas threads as placas usam (0 = todos os núcleos).
    Threads { valor: usize },
    /// V13.6.1: placa vista por dentro (manda o detalhe só dela).
    Foco { placa: Option<usize> },
}

enum Ordem {
    Montar(Experimento, Genome),
    Carregar(Box<Bateria>, Genome),
    Encerrar { nota: String, por: String, resposta: mpsc::Sender<Result<String, String>> },
    Simples(PetriComando),
    /// V13.5.0: um evento para o log da bateria em curso (Claude, Assumir…).
    Evento { tipo: String, dados: serde_json::Value },
}

/// Uma bateria em curso: o que vai para o log ao encerrar.
struct EmCurso {
    bateria: Bateria,
    eventos: Vec<Evento>,
    inicio_unix_ms: u128,
    travada: bool,
    concluido: bool,
    encerrado: bool,
}

fn quadro_da_placa(p: &Placa, detalhe: bool) -> PlacaQuadro {
    let w = &p.world;
    let passo = if detalhe { 1 } else { (w.food.len() / MAX_FITOS_NO_QUADRO).max(1) };
    let mut q = PlacaQuadro {
        rotulo: p.rotulo.clone(),
        seed: p.seed.clone(),
        celulas: w.organisms.iter().map(|o| [o.position.x, o.position.y, o.physical_radius()]).collect(),
        fitos: w.food.iter().step_by(passo).map(|f| [f.position.x, f.position.y]).collect(),
        vivas: w.organisms.len(),
        n_fitos: w.food.len(),
        energia_media: p.energia_media(),
        nascimentos: w.births_total,
        mortes: w.deaths_total,
        sol: w.sun.intensity,
        sol_mancha: p.env.sun_spot_radius,
        sol_desloc: [w.map.sun_offset.x, w.map.sun_offset.y],
        cores: w
            .organisms
            .iter()
            .map(|o| {
                let [r, g, b] = o.genome.genetic_rgb();
                ((r as u32) << 16) | ((g as u32) << 8) | b as u32
            })
            .collect(),
        ids: w.organisms.iter().map(|o| o.id).collect(),
        especies: crate::engine::especies_das_celulas(w),
        canibais_esperando: w.waiting_cannibals.len(),
        energias: w.organisms.iter().map(|o| o.energy).collect(),
        detalhe,
        ..Default::default()
    };
    if detalhe {
        let limite = w.phytoplankton_stock_limit;
        q.fito_estilo = w.food.iter().map(|f| crate::engine::phyto_style(f, limite)).collect();
        q.fito_colonia = w.food.iter().map(|f| f.colony).collect();
        q.fito_membrana = w.food.iter().map(|f| if f.node { f.membrane } else { -1.0 }).collect();
        q.fito_queima = w
            .food
            .iter()
            .enumerate()
            .filter(|(_, f)| f.node && f.is_burning())
            .map(|(i, _)| i as u32)
            .collect();
    }
    q
}

struct Compartilhado {
    quadro: Mutex<Arc<PetriQuadro>>,
    /// Cópia das amostras por placa, atualizada a cada publicação.
    demografia: Mutex<(u64, Vec<Vec<Amostra>>)>,
}

pub struct Petri {
    ordens: Mutex<mpsc::Sender<Ordem>>,
    shared: Arc<Compartilhado>,
    /// `4 - Dados/Laboratorio` (ou a pasta de dados do app).
    pub laboratorio: PathBuf,
}

impl Petri {
    pub fn iniciar(laboratorio: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();
        let shared = Arc::new(Compartilhado {
            quadro: Mutex::new(Arc::new(PetriQuadro { lado: LADO_DA_PLACA, ..Default::default() })),
            demografia: Mutex::new((0, Vec::new())),
        });
        let s = Arc::clone(&shared);
        let execucoes = crate::baterias::pasta_execucoes(&laboratorio);
        let status = laboratorio.join("Status").join(format!("instancia-{}.json", std::process::id()));
        thread::Builder::new()
            .name("placa-de-petri".into())
            .spawn(move || trabalhador(rx, s, execucoes, status))
            .expect("thread da Placa de Petri");
        Self { ordens: Mutex::new(tx), shared, laboratorio }
    }

    pub fn montar(&self, experimento: Experimento, genoma: Genome) {
        if let Ok(tx) = self.ordens.lock() {
            let _ = tx.send(Ordem::Montar(experimento, genoma));
        }
    }

    /// V13.4.0: carrega a bateria pausada. Só roda quando a pessoa der Rodar.
    pub fn carregar(&self, bateria: Bateria, genoma: Genome) {
        if let Ok(tx) = self.ordens.lock() {
            let _ = tx.send(Ordem::Carregar(Box::new(bateria), genoma));
        }
    }

    /// V13.4.0: grava o log da bateria em curso e devolve a pasta.
    pub fn encerrar(&self, nota: String, por: String) -> Result<String, String> {
        let (tx, rx) = mpsc::channel();
        self.ordens
            .lock()
            .map_err(|e| e.to_string())?
            .send(Ordem::Encerrar { nota, por, resposta: tx })
            .map_err(|e| e.to_string())?;
        rx.recv_timeout(Duration::from_secs(60)).map_err(|e| e.to_string())?
    }

    /// V13.5.0: anota um evento no log da bateria em curso (se houver).
    pub fn evento(&self, tipo: String, dados: serde_json::Value) {
        if let Ok(tx) = self.ordens.lock() {
            let _ = tx.send(Ordem::Evento { tipo, dados });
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

/// V13.6.3: status ao vivo da instância, para acompanhar de fora (o Claude lê
/// `4 - Dados/Laboratorio/Status`). Sai a cada ~5 s enquanto há placas.
#[derive(Serialize)]
struct StatusAoVivo<'a> {
    pid: u32,
    versao: &'a str,
    atualizado_unix_ms: u128,
    bateria_id: &'a str,
    bateria_nome: &'a str,
    rodando: bool,
    concluido: bool,
    encerrado: bool,
    tick: u64,
    ate_tick: u64,
    /// Ticks por segundo agora e na média do tempo rodando.
    tps: f32,
    tps_medio: f32,
    segundos_rodando: f32,
    /// Segundos até o ponto de conclusão, pela velocidade média (0 = sem ponto).
    previsao_fim_s: f32,
    threads: usize,
    placas: Vec<[usize; 2]>,
}

fn gravar_status(caminho: &std::path::Path, s: &StatusAoVivo) {
    if let Some(pasta) = caminho.parent() {
        let _ = std::fs::create_dir_all(pasta);
    }
    if let Ok(texto) = serde_json::to_string_pretty(s) {
        let tmp = caminho.with_extension("tmp");
        if std::fs::write(&tmp, texto).is_ok() {
            let _ = std::fs::rename(&tmp, caminho);
        }
    }
}

fn trabalhador(rx: mpsc::Receiver<Ordem>, shared: Arc<Compartilhado>, execucoes: PathBuf, status: PathBuf) {
    let flow = corrente_da_placa();
    let mut placas: Vec<Placa> = Vec::new();
    let mut rodando = false;
    let mut velocidade = 2usize;
    let mut versao = 0u64;
    let mut tps = 0.0f32;
    let mut ultimo_quadro = Instant::now() - Duration::from_secs(1);
    let mut janela = (Instant::now(), 0u64);
    let mut curso: Option<EmCurso> = None;
    let mut ultimo_log = String::new();
    // Mudança que ainda não saiu no quadro (o quadro sai no máximo a cada 30 ms).
    let mut a_publicar = false;
    // V13.6.1: pool próprio da Placa; 0 = um thread por núcleo (como antes).
    let mut threads = 0usize;
    let mut pool = crate::engine::build_pool(threads).expect("pool da Placa de Petri");
    let mut foco: Option<usize> = None;
    let mut ultimo_status = Instant::now() - Duration::from_secs(60);
    // Tempo rodando e ticks feitos desde o carregamento (para a média).
    let mut rodado = (Duration::ZERO, 0u64, 0u64);
    // V13.6.5: o pedido de "não suspender" deste thread (a Placa calcula aqui).
    let mut acordado = false;
    loop {
        let mut mudou = std::mem::take(&mut a_publicar);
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
                    placas = pool.install(|| {
                        exp.placas
                            .into_par_iter()
                            .map(|spec| Placa::nova_com_intervalo(spec, &genoma, fitos, celulas, AMOSTRA_A_CADA))
                            .collect()
                    });
                    versao += 1;
                    rodando = false;
                    curso = None;
                }
                Ordem::Carregar(bateria, genoma) => {
                    // Já conferida ao carregar: aqui não falha.
                    placas = pool.install(|| bateria.montar(&genoma)).unwrap_or_default();
                    versao += 1;
                    rodando = false;
                    let eventos = vec![Evento::novo(0, "carregar", serde_json::json!({
                        "bateria_id": bateria.id,
                        "placas": placas.len(),
                    }))];
                    curso = Some(EmCurso {
                        bateria: *bateria,
                        eventos,
                        inicio_unix_ms: agora_unix_ms(),
                        travada: false,
                        concluido: false,
                        encerrado: false,
                    });
                }
                Ordem::Encerrar { nota, por, resposta } => {
                    let r = match curso.as_mut() {
                        None => Err("nenhuma bateria carregada".to_owned()),
                        Some(c) if c.encerrado => Err("esta bateria já foi encerrada".to_owned()),
                        Some(c) => {
                            rodando = false;
                            let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
                            // Uma última amostra no tick do encerramento.
                            for p in placas.iter_mut() {
                                if p.amostras.last().map(|a| a.tick) != Some(tick) {
                                    p.amostrar();
                                }
                            }
                            c.eventos.push(Evento::novo(tick, "encerrar", serde_json::json!({ "por": por, "nota": nota })));
                            let exec = Execucao {
                                programa: "interface".into(),
                                versao: env!("CARGO_PKG_VERSION").into(),
                                inicio_unix_ms: c.inicio_unix_ms,
                                encerrado_por: por,
                                nota,
                            };
                            registro::gravar(&execucoes, &c.bateria, &placas, &c.eventos, &exec)
                                .map(|p| p.display().to_string())
                                .map_err(|e| e.to_string())
                                .inspect(|pasta| {
                                    c.encerrado = true;
                                    ultimo_log = pasta.clone();
                                })
                        }
                    };
                    let _ = resposta.send(r);
                }
                Ordem::Simples(PetriComando::Rodar { valor }) => {
                    let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
                    match curso.as_mut() {
                        // Encerrada ou no ponto de conclusão: não roda mais.
                        Some(c) if valor && (c.encerrado || c.concluido) => {}
                        Some(c) => {
                            if valor != rodando {
                                c.eventos.push(Evento::novo(tick, if valor { "rodar" } else { "pausar" }, serde_json::Value::Null));
                            }
                            c.travada |= valor;
                            rodando = valor;
                        }
                        None => rodando = valor,
                    }
                }
                Ordem::Simples(PetriComando::Velocidade { valor }) => {
                    velocidade = valor.min(LOTES.len() - 1);
                    if let Some(c) = curso.as_mut() {
                        let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
                        c.eventos.push(Evento::novo(tick, "velocidade", serde_json::json!(velocidade)));
                    }
                }
                Ordem::Simples(PetriComando::Regras { placa, env }) => {
                    // Bateria rodando ou já rodada: as regras não mudam.
                    if curso.as_ref().is_some_and(|c| c.travada) {
                        continue;
                    }
                    for (i, p) in placas.iter_mut().enumerate() {
                        if placa.is_none() || placa == Some(i) {
                            p.aplicar_regras(env.clone());
                        }
                    }
                }
                Ordem::Evento { tipo, dados } => {
                    if let Some(c) = curso.as_mut().filter(|c| !c.encerrado) {
                        let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
                        c.eventos.push(Evento::novo(tick, &tipo, dados));
                    }
                }
                Ordem::Simples(PetriComando::Threads { valor }) => {
                    let valor = valor.min(crate::engine::max_threads());
                    if valor != threads {
                        if let Ok(novo) = crate::engine::build_pool(valor) {
                            pool = novo;
                            threads = valor;
                        }
                    }
                }
                Ordem::Simples(PetriComando::Foco { placa }) => foco = placa,
                Ordem::Simples(PetriComando::Limpar) => {
                    placas.clear();
                    versao += 1;
                    rodando = false;
                    curso = None;
                }
            }
        }

        // Quanto falta até o ponto de conclusão (u64::MAX = sem ponto).
        let tick_atual = placas.first().map(|p| p.world.tick).unwrap_or(0);
        let falta = curso
            .as_ref()
            .and_then(|c| c.bateria.conclusao.ate_tick)
            .map(|ate| ate.saturating_sub(tick_atual))
            .unwrap_or(u64::MAX);
        if rodando && falta == 0 {
            rodando = false;
            mudou = true;
            if let Some(c) = curso.as_mut() {
                c.concluido = true;
                c.eventos.push(Evento::novo(tick_atual, "conclusao", serde_json::Value::Null));
            }
        }

        // V13.6.5: Windows acordado enquanto houver placa rodando (Rodar ou
        // roteiro do Claude); pausou, concluiu ou encerrou, solta.
        let deve_segurar = rodando && !placas.is_empty();
        if deve_segurar != acordado {
            new_gods_unlimited::acordado::manter_acordado(deve_segurar, false);
            acordado = deve_segurar;
        }

        if rodando && !placas.is_empty() {
            let inicio = Instant::now();
            let tick_antes = placas.first().map(|p| p.world.tick).unwrap_or(0);
            let lote = LOTES[velocidade];
            if lote > 0 {
                let lote = (lote as u64).min(falta) as u32;
                // V13.6.9: com várias placas, cada uma fica numa thread só.
                let ao_lado = placas.len() > 1;
                pool.install(|| {
                    placas.par_iter_mut().for_each(|p| {
                        for _ in 0..lote {
                            if ao_lado { p.passo_ao_lado(&flow) } else { p.passo(&flow) }
                        }
                    })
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
                while inicio.elapsed() < Duration::from_millis(30) && feitos < falta {
                    let n = 64u64.min(falta - feitos);
                    let ao_lado = placas.len() > 1;
                    pool.install(|| {
                        placas.par_iter_mut().for_each(|p| {
                            for _ in 0..n {
                                if ao_lado { p.passo_ao_lado(&flow) } else { p.passo(&flow) }
                            }
                        })
                    });
                    feitos += n;
                }
                janela.1 += feitos;
            }
            rodado.0 += inicio.elapsed();
            rodado.1 += placas.first().map(|p| p.world.tick).unwrap_or(0).saturating_sub(tick_antes);
            let dt = janela.0.elapsed().as_secs_f32();
            if dt >= 0.5 {
                tps = janela.1 as f32 / dt;
                janela = (Instant::now(), 0);
            }
            mudou = true;
        }

        if rodado.2 != versao {
            rodado = (Duration::ZERO, 0, versao);
        }
        if !placas.is_empty() && ultimo_status.elapsed() >= Duration::from_secs(5) {
            ultimo_status = Instant::now();
            let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
            let ate = curso.as_ref().and_then(|c| c.bateria.conclusao.ate_tick).unwrap_or(0);
            let seg = rodado.0.as_secs_f32();
            let medio = if seg > 0.5 { rodado.1 as f32 / seg } else { 0.0 };
            gravar_status(&status, &StatusAoVivo {
                pid: std::process::id(),
                versao: env!("CARGO_PKG_VERSION"),
                atualizado_unix_ms: agora_unix_ms(),
                bateria_id: curso.as_ref().map(|c| c.bateria.id.as_str()).unwrap_or(""),
                bateria_nome: curso.as_ref().map(|c| c.bateria.nome.as_str()).unwrap_or(""),
                rodando,
                concluido: curso.as_ref().is_some_and(|c| c.concluido),
                encerrado: curso.as_ref().is_some_and(|c| c.encerrado),
                tick,
                ate_tick: ate,
                tps: if rodando { tps } else { 0.0 },
                tps_medio: medio,
                segundos_rodando: seg,
                previsao_fim_s: if ate > tick && medio > 0.0 { (ate - tick) as f32 / medio } else { 0.0 },
                threads: pool.current_num_threads(),
                placas: placas.iter().map(|p| [p.world.organisms.len(), p.world.food.len()]).collect(),
            });
        }
        if mudou && ultimo_quadro.elapsed() < Duration::from_millis(30) {
            a_publicar = true;
        } else if mudou {
            ultimo_quadro = Instant::now();
            let quadro = PetriQuadro {
                montado: !placas.is_empty(),
                tick: placas.first().map(|p| p.world.tick).unwrap_or(0),
                rodando,
                velocidade,
                tps: if rodando { tps } else { 0.0 },
                lado: placas.first().map(|p| p.lado).unwrap_or(LADO_DA_PLACA),
                versao,
                placas: placas.iter().enumerate().map(|(i, p)| quadro_da_placa(p, foco == Some(i))).collect(),
                bateria_id: curso.as_ref().map(|c| c.bateria.id.clone()).unwrap_or_default(),
                bateria_nome: curso.as_ref().map(|c| c.bateria.nome.clone()).unwrap_or_default(),
                travada: curso.as_ref().is_some_and(|c| c.travada),
                ate_tick: curso.as_ref().and_then(|c| c.bateria.conclusao.ate_tick).unwrap_or(0),
                concluido: curso.as_ref().is_some_and(|c| c.concluido),
                encerrado: curso.as_ref().is_some_and(|c| c.encerrado),
                ultimo_log: ultimo_log.clone(),
                threads,
                threads_em_uso: pool.current_num_threads(),
                threads_max: crate::engine::max_threads(),
                foco,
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
        let spec = PlacaSpec { env: EnvSettings::default(), seed: "42".into(), rotulo: "A".into(), agenda: Vec::new() };
        let p = Placa::nova(spec, &Genome::baseline(), 3);
        let q = quadro_da_placa(&p, true);
        assert_eq!(q.fito_colonia.len(), q.n_fitos);
        assert_eq!(q.cores.len(), q.vivas);
        assert_eq!(q.vivas, 1);
        assert_eq!(q.n_fitos, p.world.food.len());
        assert_eq!(q.rotulo, "A");
    }

    /// Carrega pausada, roda até o ponto de conclusão, para sozinha, trava as
    /// regras e grava o log ao encerrar.
    #[test]
    fn bateria_carrega_pausada_para_no_ponto_e_grava_o_log() {
        let base = std::env::temp_dir().join(format!("ngu-petri-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let petri = Petri::iniciar(base.clone());
        let mut b = new_gods_unlimited::laboratorio::bateria::exemplo();
        b.id = "BAT-0001".into();
        b.conclusao.ate_tick = Some(300);
        b.amostra_a_cada = 100;
        let g = b.genoma().unwrap();
        petri.carregar(b, g);
        let espera = |cond: &dyn Fn(&PetriQuadro) -> bool| {
            for _ in 0..400 {
                let q = petri.quadro();
                if cond(&q) {
                    return q;
                }
                thread::sleep(Duration::from_millis(25));
            }
            panic!("tempo esgotado: {:?}", petri.quadro().tick);
        };
        let q = espera(&|q| q.montado);
        assert!(!q.rodando && !q.travada && q.tick == 0 && q.bateria_id == "BAT-0001");
        petri.comando(PetriComando::Velocidade { valor: 5 });
        petri.comando(PetriComando::Rodar { valor: true });
        let q = espera(&|q| q.concluido);
        assert_eq!(q.tick, 300);
        assert!(q.travada && !q.rodando);
        // Rodar de novo não passa do ponto.
        petri.comando(PetriComando::Rodar { valor: true });
        thread::sleep(Duration::from_millis(100));
        assert_eq!(petri.quadro().tick, 300);
        let pasta = petri.encerrar("teste".into(), "pessoa".into()).unwrap();
        let m: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(&pasta).join("manifesto.json")).unwrap()).unwrap();
        assert_eq!(m["bateria_id"], "BAT-0001");
        assert_eq!(m["nota"], "teste");
        assert_eq!(m["ticks"], 300);
        assert!(petri.encerrar(String::new(), "pessoa".into()).is_err());
        let _ = std::fs::remove_dir_all(&base);
    }
}
