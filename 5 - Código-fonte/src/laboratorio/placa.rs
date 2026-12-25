//! Uma placa da Placa de Petri, sem tela.
//!
//! Cada placa é um `World` próprio, com a sua seed e as suas regras. As placas
//! nunca conversam entre si: uma não muda o sorteio da outra, e por isso uma
//! placa serve de grupo de controle para as demais. A placa ocupa o canto
//! (0, 0)–(300, 300) de um mundo de tamanho normal (`MapDefinition::arena`):
//! tudo que nasce ou se move fica preso nesse quadrado.
//!
//! V13.3.1: saiu da interface para a biblioteca e passou a medir os
//! indicadores das baterias. A medição só lê o mundo: nada dela volta para a
//! simulação, então o hash de estado é o mesmo com ou sem ela.

use std::collections::HashMap;

use macroquad::prelude::vec2;
use serde::{Deserialize, Serialize};

use crate::config::{WORLD_HEIGHT, WORLD_WIDTH};
use crate::environment::flow::FlowField;
use crate::environment::map::MapDefinition;
use crate::laboratorio::agenda::Mudanca;
use crate::laboratorio::fundadoras::Fundadoras;
use crate::laboratorio::regras::{aplicar_regras_na_placa, EnvSettings};
use crate::laboratorio::retrato::{fotografar_genomas, FotoDoGenoma, Retrato, GENOMAS_A_CADA};
use crate::simulation::genome::Genome;
use crate::simulation::mat::Det;
use crate::simulation::world::{BehaviorStats, LifeStats, World, BEHAVIOR_MOTOR_COUNT};

/// Lado da placa, em unidades do mundo.
pub const LADO_DA_PLACA: f32 = 300.0;
/// Intervalo padrão entre duas amostras de indicadores.
pub const AMOSTRA_A_CADA: u64 = 250;
/// Amostras guardadas na memória por placa (250 × 40.000 = 10 milhões de ticks).
pub const MAX_AMOSTRAS: usize = 40_000;
/// Linhagens (nós da árvore) guardadas por amostra, as com mais vivas.
pub const LINHAGENS_POR_AMOSTRA: usize = 8;
/// Células fundadoras no máximo por placa.
pub const MAX_FUNDADORAS: usize = 500;

/// O que define uma placa.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlacaSpec {
    pub env: EnvSettings,
    /// Texto, porque seeds de 64 bits não cabem num número do JavaScript.
    pub seed: String,
    #[serde(default)]
    pub rotulo: String,
    /// V13.7.0: regras que mudam sozinhas no meio do experimento.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agenda: Vec<Mudanca>,
}

/// Indicadores de uma placa num instante. As médias "na janela" valem para
/// os ticks desde a amostra anterior.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Indicadores {
    pub tick: u64,
    pub vivas: usize,
    pub fitos: usize,
    pub energia_media: f32,
    /// Totais acumulados desde o começo da placa.
    pub nascimentos: u64,
    pub mortes: u64,
    #[serde(default)]
    pub mortes_fome: u64,
    #[serde(default)]
    pub mortes_idade: u64,
    #[serde(default)]
    pub mortes_fagocitose: u64,
    /// Idade média das vivas, em ticks.
    #[serde(default)]
    pub idade_media: f32,
    #[serde(default)]
    pub geracao_media: f32,
    #[serde(default)]
    pub geracao_max: u32,
    /// Sensores externos lidos por célula por tick, na janela.
    #[serde(default)]
    pub sensores_lidos: f32,
    /// Nós ativos e ligações efetivas por célula viva, no instante.
    #[serde(default)]
    pub nos_ativos: f32,
    #[serde(default)]
    pub ligacoes: f32,
    /// Fração das célula-ticks com cada motor ligado, na janela, na ordem de
    /// `BEHAVIOR_MOTORS` (nado, reproduzir, fagocitar, PG, P1, P2, P3, doar, queimar).
    #[serde(default)]
    pub motores: [f32; BEHAVIOR_MOTOR_COUNT],
    /// Energia comida (fito + presa + biomassa) por célula por tick, na janela.
    #[serde(default)]
    pub comida: f32,
    /// As linhagens (nó da árvore) com mais vivas: `[nó, vivas]`.
    #[serde(default)]
    pub linhagens: Vec<[u32; 2]>,
    /// V13.6.0: idade média ao morrer (todas as causas) e da mãe ao dividir,
    /// na janela (0 = ninguém morreu ou dividiu na janela).
    #[serde(default)]
    pub idade_ao_morrer: f32,
    #[serde(default)]
    pub idade_ao_dividir: f32,
    /// V13.6.0: vida máxima média das vivas, pelo gene de longevidade.
    #[serde(default)]
    pub vida_do_gene: f32,
    /// V13.6.0: estações (meio período) que cabem na idade média ao morrer.
    /// 0 com as Estações desligadas.
    #[serde(default)]
    pub estacoes_por_vida: f32,
    /// V13.6.0: luz média onde as células estão e luz média da placa. A
    /// razão diz se as células seguem o sol (acima de 1) ou não.
    #[serde(default)]
    pub luz_nas_celulas: f32,
    #[serde(default)]
    pub luz_da_placa: f32,
    /// V13.6.12: ativação média de cada motor por célula por tick, na janela,
    /// e a parte dela gasta com alvo (só fagocitar, doar e queimar têm alvo).
    #[serde(default)]
    pub ativacao: [f32; BEHAVIOR_MOTOR_COUNT],
    #[serde(default)]
    pub com_alvo: [f32; BEHAVIOR_MOTOR_COUNT],
    /// V13.6.12: energia ganha com presas e gasta puxando-as, por célula por
    /// tick, na janela. A diferença é o lucro da caça.
    #[serde(default)]
    pub ganho_da_caca: f32,
    #[serde(default)]
    pub custo_da_caca: f32,
    /// V13.6.12: o que as médias escondem (a mesma medida do Sandbox).
    #[serde(default)]
    pub retrato: Retrato,
    /// V13.7.0: parte das células que descende da fundadora invasora.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invasoras: Option<f32>,
}

/// O que a medição guarda entre duas amostras (fora do mundo, fora do hash).
#[derive(Clone, Copy, Default)]
struct Anterior {
    comportamento: BehaviorStats,
    comida: f64,
    presas: f64,
    succao: f64,
    vida: LifeStats,
}

pub struct Placa {
    pub world: World,
    pub env: EnvSettings,
    pub seed: String,
    pub rotulo: String,
    pub amostras: Vec<Indicadores>,
    /// V13.6.12: genomas das maiores linhagens, a cada [`GENOMAS_A_CADA`] ticks.
    pub genomas: Vec<FotoDoGenoma>,
    pub amostra_a_cada: u64,
    /// V13.4.2: lado da placa (300 até a V13.4.1).
    pub lado: f32,
    anterior: Anterior,
    /// V13.7.0: quem fundou a placa e as mudanças marcadas (quantas já foram feitas).
    pub fundadoras: Fundadoras,
    agenda: Vec<Mudanca>,
    mudancas_feitas: usize,
}

/// Abiogênese proporcional à área: a placa recebe a mesma densidade de fito
/// espontâneo que o mundo inteiro receberia.
pub fn fracao_da_area() -> f32 {
    fracao_da_area_de(LADO_DA_PLACA)
}

pub fn fracao_da_area_de(lado: f32) -> f32 {
    (lado * lado) / (WORLD_WIDTH * WORLD_HEIGHT)
}

/// V13.4.2: menor e maior lado aceitos (o mundo inteiro é o limite).
pub const LADO_MINIMO: f32 = 100.0;
pub fn lado_maximo() -> f32 {
    WORLD_WIDTH.min(WORLD_HEIGHT)
}

/// Seed em texto: um número vira ele mesmo; texto livre vira uma seed estável.
pub fn seed_de(texto: &str) -> u64 {
    texto.trim().parse::<u64>().unwrap_or_else(|_| {
        // FNV-1a.
        texto.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
    })
}

/// V13.6.0: luz média da placa, numa grade de 20 × 20 pontos.
fn luz_media_da_placa(w: &World) -> f32 {
    let passos = 20;
    let mut soma = 0.0f64;
    for i in 0..passos {
        for j in 0..passos {
            let p = vec2(
                (i as f32 + 0.5) / passos as f32 * w.map.arena.x,
                (j as f32 + 0.5) / passos as f32 * w.map.arena.y,
            );
            soma += w.sun.light(&w.map, p) as f64;
        }
    }
    (soma / (passos * passos) as f64) as f32
}

/// O campo de corrente das placas: parado (a placa é um prato fechado).
pub fn corrente_da_placa() -> FlowField {
    FlowField::new(1).with_intensity(0.0)
}

impl Placa {
    pub fn nova(spec: PlacaSpec, genoma: &Genome, fitos: usize) -> Self {
        Self::nova_com_intervalo(spec, genoma, fitos, 1, AMOSTRA_A_CADA)
    }

    /// `celulas`: quantas células fundadoras (V13.3.2). A primeira nasce no
    /// mesmo lugar de sempre; as outras, num anel em volta do centro.
    pub fn nova_com_intervalo(spec: PlacaSpec, genoma: &Genome, fitos: usize, celulas: usize, amostra_a_cada: u64) -> Self {
        Self::nova_com_lado(spec, Fundadoras::iguais(genoma, celulas), fitos, amostra_a_cada, LADO_DA_PLACA, 0)
    }

    /// V13.4.2: placa de lado escolhido.
    /// `aquecer`: se maior que zero, a placa começa só com fito e as
    /// fundadoras entram quando houver esse tanto de fitos (como o
    /// pré-aquecimento do Sandbox).
    pub fn nova_com_lado(spec: PlacaSpec, mut fundadoras: Fundadoras, fitos: usize, amostra_a_cada: u64, lado: f32, aquecer: usize) -> Self {
        fundadoras.genomas.truncate(MAX_FUNDADORAS);
        let lado = lado.clamp(LADO_MINIMO, lado_maximo());
        let env = spec.env.sanitized();
        let mut map = MapDefinition::empty();
        // Luz em toda a placa: quem regula é a intensidade do sol nas regras.
        let luz = vec![255u8; map.cell_count()];
        map.set_sunlight_values(&luz);
        map.arena = vec2(lado, lado);
        let mut world = World::new_with_map(seed_de(&spec.seed), 0, map);
        aplicar_regras_na_placa(&mut world, &env);
        let centro = lado * 0.5;
        // V13.4.2: numa placa maior o fito se espalha na mesma proporção
        // (na de 300 fica igual à V13.4.1) e cabem mais fitos.
        let escala = lado / LADO_DA_PLACA;
        let max_fitos = if lado > LADO_DA_PLACA { 2_000 } else { 200 };
        let n_fitos = fitos.clamp(1, max_fitos);
        for i in 0..n_fitos {
            let p = if i == 0 {
                vec2(centro, centro)
            } else {
                let a = i as f32 * 2.399_963; // ângulo áureo
                // Na placa maior, cada fito vira uma colônia separada,
                // espalhadas pela placa toda (girassol).
                let r = if escala > 1.0 {
                    lado * 0.45 * ((i as f32 + 0.5) / n_fitos as f32).sqrt()
                } else {
                    9.0 * (i as f32).sqrt()
                };
                vec2(centro + r * a.dcos(), centro + r * a.dsin())
            };
            world.insert_phytoplankton_at(p);
        }
        if aquecer > 0 {
            world.hold_founders(fundadoras.genomas.clone(), aquecer.min(50_000));
        } else {
            // V13.8.0: os canibais podem ter que esperar as presas.
            let genomas = world.hold_cannibals(fundadoras.genomas.clone());
            let alvo = genomas.len();
            world.insert_organism_with_genome_at(vec2(centro - (centro - lado * 0.15).min(LADO_DA_PLACA * 0.35), centro), genomas[0].clone());
            // As demais em girassol (espiral áurea) pela placa: cada ponto é uma
            // tentativa; o mundo recusa o que encosta em outra célula.
            let tentativas = alvo * 6;
            for k in 0..tentativas {
                if world.organisms.len() >= alvo {
                    break;
                }
                let a = k as f32 * 2.399_963;
                // V13.4.2: as fundadoras ficam perto do fito do centro, como na
                // placa de 300 (raio de 132), mesmo numa placa maior.
                let r = (lado * 0.44).min(LADO_DA_PLACA * 0.44) * ((k as f32 + 0.5) / tentativas as f32).sqrt();
                // Quem não coube deixa a vez para o próximo ponto.
                let proxima = genomas[world.organisms.len()].clone();
                world.insert_organism_with_genome_at(vec2(centro + r * a.dcos(), centro + r * a.dsin()), proxima);
            }
        }
        let mut placa = Self {
            world,
            env,
            seed: spec.seed,
            rotulo: spec.rotulo,
            amostras: Vec::new(),
            genomas: Vec::new(),
            amostra_a_cada: amostra_a_cada.max(1),
            lado,
            anterior: Anterior::default(),
            fundadoras,
            agenda: spec.agenda,
            mudancas_feitas: 0,
        };
        placa.agenda.sort_by_key(|m| m.tick);
        placa.amostrar();
        placa
    }

    /// Regras novas no meio do experimento (modo Manual).
    pub fn aplicar_regras(&mut self, env: EnvSettings) {
        self.env = env.sanitized();
        aplicar_regras_na_placa(&mut self.world, &self.env);
    }

    /// V13.7.0: aplica as mudanças da agenda que venceram. A agenda já foi
    /// conferida ao ler a bateria; uma mudança inválida não muda nada.
    fn cumprir_agenda(&mut self) {
        while let Some(m) = self.agenda.get(self.mudancas_feitas).filter(|m| m.tick <= self.world.tick) {
            let nova = m.aplicada(&self.env);
            self.mudancas_feitas += 1;
            if let Ok(env) = nova {
                self.aplicar_regras(env);
            }
        }
    }

    pub fn passo(&mut self, flow: &FlowField) {
        self.cumprir_agenda();
        if self.env.pressure_wave_on {
            self.world.sun.intensity = self.env.wave_intensity(self.world.tick);
        }
        let emissao = self.env.emission * fracao_da_area_de(self.lado);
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
        if self.world.tick % self.amostra_a_cada == 0 {
            self.amostrar();
        }
        if self.world.tick % GENOMAS_A_CADA == 0 {
            self.genomas.extend(fotografar_genomas(&self.world));
        }
    }

    /// V13.6.9: o mesmo `passo`, para quando várias placas rodam lado a lado
    /// (uma por thread). A placa não divide o próprio tick entre threads:
    /// as placas já ocupam os núcleos, e dividir fazia todas disputarem o
    /// mesmo grupo de threads, uma por vez. O resultado é idêntico.
    pub fn passo_ao_lado(&mut self, flow: &FlowField) {
        crate::simulation::parallel::sem_divisao(|| self.passo(flow));
    }

    pub fn energia_media(&self) -> f32 {
        let n = self.world.organisms.len();
        if n == 0 {
            0.0
        } else {
            self.world.organisms.iter().map(|o| o.energy).sum::<f32>() / n as f32
        }
    }

    /// Mede os indicadores agora, sem mudar nada no mundo.
    pub fn indicadores(&self) -> Indicadores {
        let w = &self.world;
        let n = w.organisms.len();
        let por_celula = |soma: f64| if n == 0 { 0.0 } else { (soma / n as f64) as f32 };
        let c = &w.behavior;
        let a = &self.anterior.comportamento;
        let celula_ticks = c.cell_ticks - a.cell_ticks;
        let na_janela = |valor: f64| if celula_ticks > 0.0 { (valor / celula_ticks) as f32 } else { 0.0 };
        let mut motores = [0.0f32; BEHAVIOR_MOTOR_COUNT];
        for (i, m) in motores.iter_mut().enumerate() {
            *m = na_janela(c.active[i] - a.active[i]);
        }
        let mut ativacao = [0.0f32; BEHAVIOR_MOTOR_COUNT];
        let mut com_alvo = [0.0f32; BEHAVIOR_MOTOR_COUNT];
        for i in 0..BEHAVIOR_MOTOR_COUNT {
            ativacao[i] = na_janela(c.activation[i] - a.activation[i]);
            com_alvo[i] = na_janela(c.effective[i] - a.effective[i]);
        }
        let comida_total = comida_acumulada(w);
        let mut por_no: HashMap<u32, u32> = HashMap::new();
        for o in &w.organisms {
            *por_no.entry(o.lineage_node).or_default() += 1;
        }
        let mut linhagens: Vec<[u32; 2]> = por_no.into_iter().map(|(no, vivas)| [no, vivas]).collect();
        linhagens.sort_by(|x, y| y[1].cmp(&x[1]).then(x[0].cmp(&y[0])));
        linhagens.truncate(LINHAGENS_POR_AMOSTRA);
        let v = &w.life_stats;
        let av = &self.anterior.vida;
        let media = |soma: f64, quantos: u64| if quantos == 0 { 0.0 } else { (soma / quantos as f64) as f32 };
        let idade_ao_morrer = media(v.death_age_sum - av.death_age_sum, v.deaths.saturating_sub(av.deaths));
        Indicadores {
            tick: w.tick,
            vivas: n,
            fitos: w.food.len(),
            energia_media: self.energia_media(),
            nascimentos: w.births_total,
            mortes: w.deaths_total,
            mortes_fome: w.deaths_by_starvation_total,
            mortes_idade: w.deaths_by_age_total,
            mortes_fagocitose: w.deaths_by_phagocytosis_total,
            idade_media: por_celula(w.organisms.iter().map(|o| o.age_ticks as f64).sum()),
            geracao_media: por_celula(w.organisms.iter().map(|o| o.generation as f64).sum()),
            geracao_max: w.organisms.iter().map(|o| o.generation).max().unwrap_or(0),
            sensores_lidos: na_janela(c.sensors_read - a.sensors_read),
            nos_ativos: por_celula(w.organisms.iter().map(|o| o.brain.active_node_count() as f64).sum()),
            ligacoes: por_celula(w.organisms.iter().map(|o| o.brain.connection_count() as f64).sum()),
            motores,
            comida: na_janela(comida_total - self.anterior.comida),
            linhagens,
            idade_ao_morrer,
            idade_ao_dividir: media(v.division_age_sum - av.division_age_sum, v.divisions.saturating_sub(av.divisions)),
            vida_do_gene: w.average_maximum_age_ticks(),
            estacoes_por_vida: if self.env.pressure_wave_on && idade_ao_morrer > 0.0 {
                idade_ao_morrer / (self.env.pressure_wave_period.max(1.0) * 0.5)
            } else {
                0.0
            },
            luz_nas_celulas: if n == 0 {
                0.0
            } else {
                (w.organisms.iter().map(|o| w.sun.light(&w.map, o.position) as f64).sum::<f64>() / n as f64) as f32
            },
            luz_da_placa: luz_media_da_placa(w),
            ativacao,
            com_alvo,
            ganho_da_caca: na_janela(w.ledger.prey - self.anterior.presas),
            custo_da_caca: na_janela(w.ledger.suction - self.anterior.succao),
            retrato: Retrato::de(w),
            invasoras: self.fundadoras.fracao_invasora(w),
        }
    }

    pub fn amostrar(&mut self) {
        let amostra = self.indicadores();
        self.anterior = Anterior {
            comportamento: self.world.behavior,
            comida: comida_acumulada(&self.world),
            presas: self.world.ledger.prey,
            succao: self.world.ledger.suction,
            vida: self.world.life_stats,
        };
        if self.amostras.len() < MAX_AMOSTRAS {
            self.amostras.push(amostra);
        }
    }

    /// Hash do estado da placa (checkpoint inteiro), para conferir que duas
    /// execuções da mesma bateria deram o mesmo resultado.
    pub fn hash_do_estado(&self) -> String {
        let mut bytes = Vec::new();
        if self.world.write_checkpoint(&mut bytes).is_err() {
            return String::new();
        }
        format!("{:016x}", fnv1a(&bytes))
    }
}

fn comida_acumulada(w: &World) -> f64 {
    w.ledger.food + w.ledger.prey + w.ledger.biomass
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(seed: &str) -> PlacaSpec {
        PlacaSpec { env: EnvSettings::default(), seed: seed.into(), rotulo: String::new(), agenda: Vec::new() }
    }

    #[test]
    fn placas_com_a_mesma_seed_e_as_mesmas_regras_dao_o_mesmo_resultado() {
        let genoma = Genome::baseline();
        let flow = corrente_da_placa();
        let mut a = Placa::nova(spec("42"), &genoma, 3);
        let mut b = Placa::nova(spec("42"), &genoma, 3);
        for _ in 0..2_000 {
            a.passo(&flow);
            b.passo(&flow);
        }
        assert_eq!(a.hash_do_estado(), b.hash_do_estado());
        assert_eq!(a.amostras, b.amostras);
        assert!(a.world.food.iter().all(|f| f.position.x <= LADO_DA_PLACA && f.position.y <= LADO_DA_PLACA));
        assert_eq!(a.amostras.len(), 1 + 2_000 / AMOSTRA_A_CADA as usize);
    }

    /// V13.6.0: mancha de sol na placa: luz no centro, escuro no canto. Com
    /// a deriva, a mancha anda, e raio 0 volta à luz na placa inteira.
    #[test]
    fn mancha_de_sol_ilumina_o_centro_e_anda_com_a_deriva() {
        let genoma = Genome::baseline();
        let flow = corrente_da_placa();
        let mut env = EnvSettings::default();
        env.sun_spot_radius = 100.0;
        env.sun_dynamic = true;
        env.sun_drift_speed = 5.0;
        let mut placa = Placa::nova(PlacaSpec { env: env.clone(), seed: "3".into(), rotulo: String::new(), agenda: Vec::new() }, &genoma, 3);
        let sol = placa.world.sun;
        let centro = vec2(150.0, 150.0);
        assert!(sol.light(&placa.world.map, centro) > sol.light(&placa.world.map, vec2(10.0, 10.0)));
        for _ in 0..1_000 {
            placa.passo(&flow);
        }
        // 5 casas × 40 em 1.000 ticks = 200 unidades para leste.
        assert!((placa.world.map.sun_offset.x - 200.0).abs() < 1e-2);
        let sol = placa.world.sun;
        assert!(sol.light(&placa.world.map, vec2(50.0, 150.0)) > sol.light(&placa.world.map, centro));
        let ultima = placa.amostras.last().unwrap();
        assert!(ultima.luz_da_placa > 0.0);
        // V13.6.2: no modo estático a velocidade não vale.
        env.sun_dynamic = false;
        placa.aplicar_regras(env.clone());
        placa.passo(&flow);
        assert_eq!(placa.world.map.sun_offset, macroquad::prelude::Vec2::ZERO);
        env.sun_spot_radius = 0.0;
        placa.aplicar_regras(env);
        assert!(placa.world.map.sunlight_values().iter().all(|v| *v == 255));
    }

    /// A medição só lê: medir a cada tick ou a cada 1.000 dá o mesmo mundo.
    #[test]
    fn medir_nao_muda_o_mundo() {
        let genoma = Genome::baseline();
        let flow = corrente_da_placa();
        let mut a = Placa::nova_com_intervalo(spec("7"), &genoma, 3, 1, 1);
        let mut b = Placa::nova_com_intervalo(spec("7"), &genoma, 3, 1, 1_000);
        for _ in 0..3_000 {
            a.passo(&flow);
            b.passo(&flow);
        }
        assert_eq!(a.hash_do_estado(), b.hash_do_estado());
        assert_eq!(a.amostras.len(), 3_001);
        assert_eq!(b.amostras.len(), 4);
    }

    #[test]
    fn varias_fundadoras_dentro_da_placa() {
        let p = Placa::nova_com_intervalo(spec("5"), &Genome::baseline(), 3, 40, 1_000);
        assert_eq!(p.world.organisms.len(), 40);
        assert!(p.world.organisms.iter().all(|o| (0.0..=LADO_DA_PLACA).contains(&o.position.x) && (0.0..=LADO_DA_PLACA).contains(&o.position.y)));
    }

    #[test]
    fn indicadores_fazem_sentido() {
        let genoma = Genome::baseline();
        let flow = corrente_da_placa();
        let mut p = Placa::nova(spec("11"), &genoma, 5);
        for _ in 0..5_000 {
            p.passo(&flow);
        }
        for a in &p.amostras {
            assert!(a.motores.iter().all(|m| (0.0..=1.0).contains(m)));
            assert!(a.sensores_lidos >= 0.0);
            assert!(a.mortes_fome + a.mortes_idade + a.mortes_fagocitose <= a.mortes);
            let vivas_nas_linhagens: u32 = a.linhagens.iter().map(|l| l[1]).sum();
            assert!(vivas_nas_linhagens as usize <= a.vivas);
        }
    }
}
