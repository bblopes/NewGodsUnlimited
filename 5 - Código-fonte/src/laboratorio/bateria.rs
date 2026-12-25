//! Bateria: o preset de execução da Placa de Petri.
//!
//! Uma bateria guarda tudo o que um experimento precisa para ser repetido
//! igual: as placas (regras e seed de cada uma), a célula inicial, o fito
//! inicial, o ponto de conclusão e, para quem for ler depois, a pergunta e a
//! previsão. O mesmo arquivo roda no .exe e no `ngu-placa`.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::laboratorio::agenda;
use crate::laboratorio::fundadoras::{Fundadoras, Invasora};
use crate::laboratorio::placa::{corrente_da_placa, Placa, PlacaSpec, AMOSTRA_A_CADA};
use crate::simulation::genome::{Genome, GENOME_BYTES};

/// Versão do formato do arquivo de bateria.
pub const FORMATO_DA_BATERIA: u32 = 1;

fn formato_atual() -> u32 {
    FORMATO_DA_BATERIA
}

fn um() -> usize {
    1
}

fn amostra_padrao() -> u64 {
    AMOSTRA_A_CADA
}

/// O experimento em si: o que a interface manda para montar as placas.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Experimento {
    pub placas: Vec<PlacaSpec>,
    /// Indivíduo da célula de cada placa (mesma chave da população inicial).
    pub neural: String,
    /// Genoma da célula em hexadecimal. Quando existe, vale mais que `neural`:
    /// é o que garante que a bateria roda igual em qualquer máquina, mesmo
    /// sem o banco de indivíduos de quem a criou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genoma: Option<String>,
    /// Fitos colocados no centro no começo (cada um vira uma colônia).
    #[serde(default = "um")]
    pub fitos: usize,
    /// V13.3.2: células fundadoras por placa (todas com o mesmo genoma).
    #[serde(default = "um")]
    pub celulas: usize,
    /// V13.4.2: lado de cada placa (padrão 300).
    #[serde(default = "lado_padrao")]
    pub lado: f32,
    /// V13.4.2: pré-aquecimento (fitos que a placa precisa ter antes de as
    /// fundadoras entrarem). 0 = desligado.
    #[serde(default)]
    pub aquecer: usize,
    /// V13.7.0: parte das fundadoras com outro genoma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invasora: Option<Invasora>,
}

fn lado_padrao() -> f32 {
    crate::laboratorio::placa::LADO_DA_PLACA
}

/// Quando o experimento termina sozinho. Sem nada, só quando alguém encerra.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Conclusao {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ate_tick: Option<u64>,
}

fn usuario() -> String {
    ORIGEM_USUARIO.into()
}

/// Quem criou a bateria. A do Claude não muda: para mexer, cria-se uma variação.
pub const ORIGEM_CLAUDE: &str = "claude";
pub const ORIGEM_USUARIO: &str = "usuario";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bateria {
    #[serde(default = "formato_atual")]
    pub formato: u32,
    /// V13.4.0: identificador fixo, independente do nome (`BAT-0001`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// "claude" ou "usuario".
    #[serde(default = "usuario")]
    pub origem: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub criada: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub modificada: String,
    pub nome: String,
    /// V13.4.0: id (antes, o nome) da bateria de que esta é uma variação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deriva_de: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub descricao: String,
    /// A pergunta e a previsão escritas antes de rodar.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pergunta: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub previsao: String,
    /// Tese ou hipótese que a bateria testa (por exemplo "H4").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tese: Option<String>,
    /// V13.6.3: o que a bateria assume, em frases curtas (fundadoras, comida,
    /// sol, tamanho, o que ficou de fora). É o ponto de ancoragem para ir
    /// refinando as próximas baterias.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub premissas: Vec<String>,
    /// V13.6.3: de qual bateria esta aprendeu e o que mudou (só texto).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub aprendizado: String,
    /// Como as placas foram montadas: "manual", "iguais" ou "fatores", e os
    /// fatores (campo, de, até, passos). Só para leitura: as placas já vêm
    /// prontas em `experimento.placas`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub modo: String,
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub fatores: serde_json::Value,
    #[serde(default = "um")]
    pub replicas: usize,
    pub experimento: Experimento,
    #[serde(default)]
    pub conclusao: Conclusao,
    #[serde(default = "amostra_padrao")]
    pub amostra_a_cada: u64,
    /// V13.4.0: o estado da tela da Placa (modo, fatores, base…) para a
    /// bateria abrir no .exe do jeito que foi montada. O motor não lê.
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub ui: serde_json::Value,
}

/// `BAT-0001`, `BAT-0002`… a partir do número.
pub fn id_de(numero: u32) -> String {
    format!("BAT-{numero:04}")
}

/// O número de um id (`BAT-0007` → 7).
pub fn numero_do_id(id: &str) -> Option<u32> {
    id.strip_prefix("BAT-")?.parse().ok()
}

impl Bateria {
    pub fn ler(texto: &str) -> Result<Self, String> {
        let bateria: Self = serde_json::from_str(texto).map_err(|e| format!("bateria inválida: {e}"))?;
        if bateria.formato > FORMATO_DA_BATERIA {
            return Err(format!(
                "bateria no formato {} (este programa lê até o {})",
                bateria.formato, FORMATO_DA_BATERIA
            ));
        }
        if bateria.experimento.placas.is_empty() {
            return Err("a bateria não tem placas".into());
        }
        Ok(bateria)
    }

    pub fn texto(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// O genoma da célula inicial: o embutido no arquivo ou um indivíduo
    /// embutido do programa.
    pub fn genoma(&self) -> Result<Genome, String> {
        if let Some(hex) = &self.experimento.genoma {
            return genoma_de_hex(hex);
        }
        genoma_embutido(&self.experimento.neural).ok_or_else(|| {
            format!(
                "o indivíduo \"{}\" não é embutido e a bateria não traz o genoma",
                self.experimento.neural
            )
        })
    }

    /// Quem entra em cada placa: a célula da bateria e, se houver, a invasora.
    pub fn fundadoras(&self, genoma: &Genome) -> Result<Fundadoras, String> {
        let celulas = self.experimento.celulas;
        let Some(inv) = &self.experimento.invasora else {
            return Ok(Fundadoras::iguais(genoma, celulas));
        };
        let invasora = match &inv.genoma {
            Some(hex) => genoma_de_hex(hex)?,
            None => genoma_embutido(&inv.neural)
                .ok_or_else(|| format!("a invasora \"{}\" não é embutida e a bateria não traz o genoma", inv.neural))?,
        };
        if invasora.bytes() == genoma.bytes() {
            return Err("a invasora tem o mesmo genoma da célula da bateria".into());
        }
        if celulas < 2 {
            return Err("para misturar fundadoras, a placa precisa de pelo menos 2 células".into());
        }
        Ok(Fundadoras::com_invasora(genoma, &invasora, inv.fracao, celulas))
    }

    /// Confere a invasora e as agendas sem montar nada.
    pub fn conferir(&self, genoma: &Genome) -> Result<Fundadoras, String> {
        for (i, spec) in self.experimento.placas.iter().enumerate() {
            agenda::conferida(spec.agenda.clone(), &spec.env).map_err(|e| format!("placa {}: {e}", i + 1))?;
        }
        self.fundadoras(genoma)
    }

    /// Monta as placas (em paralelo, uma por núcleo). Erro se a invasora ou a
    /// agenda de alguma placa não servir.
    pub fn montar(&self, genoma: &Genome) -> Result<Vec<Placa>, String> {
        let fundadoras = self.conferir(genoma)?;
        let fitos = self.experimento.fitos;
        let lado = self.experimento.lado;
        let aquecer = self.experimento.aquecer;
        let intervalo = self.amostra_a_cada.max(1);
        Ok(self
            .experimento
            .placas
            .clone()
            .into_par_iter()
            .map(|spec| Placa::nova_com_lado(spec, fundadoras.clone(), fitos, intervalo, lado, aquecer))
            .collect())
    }
}

/// Roda as placas até `ate_tick`. Desde a V13.6.9 as placas não esperam
/// umas pelas outras: antes havia uma barreira a cada 1.000 ticks e a placa
/// mais lenta segurava todas. Agora cada placa anda em lotes de 1.000 ticks
/// numa fila (FIFO), e quem fica livre pega o próximo lote de qualquer placa.
/// As placas não dividem estado, então o resultado de cada uma é o mesmo de
/// antes, tick a tick.
///
/// `progresso` é chamado ~4 vezes por segundo com o tick médio das placas;
/// se devolver `false`, todas param no mesmo tick (o da mais adiantada).
pub fn rodar_ate(placas: &mut [Placa], ate_tick: u64, mut progresso: impl FnMut(u64) -> bool) {
    use std::sync::atomic::{AtomicU64, Ordering};
    const LOTE: u64 = 1_000;
    if placas.is_empty() {
        return;
    }
    let flow = corrente_da_placa();
    // Várias placas: cada uma numa thread só (ver `Placa::passo_ao_lado`).
    let ao_lado = placas.len() > 1;
    let ticks: Vec<AtomicU64> = placas.iter().map(|p| AtomicU64::new(p.world.tick)).collect();
    let alvo = AtomicU64::new(ate_tick);
    let media = |t: &[AtomicU64]| t.iter().map(|a| a.load(Ordering::Relaxed)).sum::<u64>() / t.len() as u64;
    let menor = |t: &[AtomicU64]| t.iter().map(|a| a.load(Ordering::Relaxed)).min().unwrap_or(ate_tick);
    let maior = |t: &[AtomicU64]| t.iter().map(|a| a.load(Ordering::Relaxed)).max().unwrap_or(ate_tick);
    if menor(&ticks) >= ate_tick || !progresso(media(&ticks)) {
        return;
    }

    fn lote<'s>(
        s: &rayon::ScopeFifo<'s>,
        p: &'s mut Placa,
        t: &'s AtomicU64,
        alvo: &'s AtomicU64,
        flow: &'s crate::environment::flow::FlowField,
        ao_lado: bool,
    ) {
        let fim = (p.world.tick + LOTE).min(alvo.load(Ordering::Relaxed));
        while p.world.tick < fim {
            if ao_lado { p.passo_ao_lado(flow) } else { p.passo(flow) }
        }
        t.store(p.world.tick, Ordering::Relaxed);
        if p.world.tick < alvo.load(Ordering::Relaxed) {
            s.spawn_fifo(move |s| lote(s, p, t, alvo, flow, ao_lado));
        }
    }

    std::thread::scope(|escopo| {
        let (alvo, flow, ticks_ref) = (&alvo, &flow, &ticks);
        let placas_ref = &mut *placas;
        let trabalho = escopo.spawn(move || {
            rayon::scope_fifo(|s| {
                for (p, t) in placas_ref.iter_mut().zip(ticks_ref.iter()) {
                    s.spawn_fifo(move |s| lote(s, p, t, alvo, flow, ao_lado));
                }
            });
        });
        let mut parou = false;
        while !trabalho.is_finished() {
            std::thread::sleep(std::time::Duration::from_millis(250));
            if !parou && !trabalho.is_finished() && !progresso(media(&ticks)) {
                // Arredonda para cima no lote: ninguém precisa voltar atrás.
                alvo.store(maior(&ticks).div_ceil(LOTE) * LOTE + LOTE, Ordering::Relaxed);
                parou = true;
            }
        }
        trabalho.join().expect("uma placa entrou em pânico");
    });
    // Parada antes do fim: as atrasadas andam até a mais adiantada.
    let fim = placas.iter().map(|p| p.world.tick).max().unwrap_or(ate_tick);
    placas.par_iter_mut().for_each(|p| {
        while p.world.tick < fim {
            if ao_lado { p.passo_ao_lado(&flow) } else { p.passo(&flow) }
        }
    });
}

/// Indivíduos que todo NGU conhece pelo nome.
pub fn genoma_embutido(chave: &str) -> Option<Genome> {
    match chave {
        "baseline" | "pfguia" => {
            let guia = Genome::food_gradient_ideal();
            Some(guia.with_last_hour_reproduction().unwrap_or(guia))
        }
        "baseline_auto" => Some(Genome::baseline_automutation()),
        "vegetariano" => Some(Genome::vegetarian()),
        "canibal" => Some(Genome::cannibal()),
        _ => None,
    }
}

pub fn genoma_em_hex(genoma: &Genome) -> String {
    genoma.bytes().iter().map(|b| format!("{b:02x}")).collect()
}

pub fn genoma_de_hex(hex: &str) -> Result<Genome, String> {
    let hex = hex.trim();
    if hex.len() != GENOME_BYTES * 2 {
        return Err(format!("genoma com {} dígitos; esperado {}", hex.len(), GENOME_BYTES * 2));
    }
    let mut bytes = [0u8; GENOME_BYTES];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|_| "genoma com dígito inválido".to_string())?;
    }
    Ok(Genome::from_bytes(bytes))
}

/// Uma bateria pequena de exemplo: 3 placas iguais com seeds diferentes.
pub fn exemplo() -> Bateria {
    use crate::laboratorio::regras::EnvSettings;
    Bateria {
        formato: FORMATO_DA_BATERIA,
        id: String::new(),
        origem: ORIGEM_USUARIO.into(),
        criada: String::new(),
        modificada: String::new(),
        ui: serde_json::Value::Null,
        nome: "Exemplo · 3 placas iguais".into(),
        deriva_de: None,
        descricao: "Três placas com as regras padrão e seeds diferentes.".into(),
        pergunta: "As seeds variam muito entre si com as regras padrão?".into(),
        previsao: "A população das três fica na mesma ordem de grandeza.".into(),
        tese: None,
        premissas: Vec::new(),
        aprendizado: String::new(),
        modo: "iguais".into(),
        fatores: serde_json::Value::Null,
        replicas: 3,
        experimento: Experimento {
            placas: (1..=3)
                .map(|i| PlacaSpec { env: EnvSettings::default(), seed: i.to_string(), rotulo: format!("Placa {i}"), agenda: Vec::new() })
                .collect(),
            neural: "baseline".into(),
            genoma: None,
            fitos: 1,
            celulas: 1,
            lado: lado_padrao(),
            aquecer: 0,
            invasora: None,
        },
        conclusao: Conclusao { ate_tick: Some(20_000) },
        amostra_a_cada: 1_000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_de_bateria() {
        assert_eq!(id_de(3), "BAT-0003");
        assert_eq!(numero_do_id("BAT-0042"), Some(42));
        assert_eq!(numero_do_id("H4"), None);
    }

    #[test]
    fn bateria_vai_e_volta_em_json() {
        let b = exemplo();
        let c = Bateria::ler(&b.texto()).unwrap();
        assert_eq!(c.experimento.placas.len(), 3);
        assert_eq!(c.conclusao.ate_tick, Some(20_000));
    }

    #[test]
    fn genoma_vai_e_volta_em_hex() {
        let g = genoma_embutido("baseline_auto").unwrap();
        let h = genoma_em_hex(&g);
        assert_eq!(genoma_de_hex(&h).unwrap().bytes(), g.bytes());
    }

    /// A mesma bateria rodada duas vezes dá o mesmo hash em todas as placas.
    #[test]
    fn mesma_bateria_mesmo_resultado() {
        let b = exemplo();
        let g = b.genoma().unwrap();
        let mut x = b.montar(&g).unwrap();
        let mut y = b.montar(&g).unwrap();
        rodar_ate(&mut x, 3_000, |_| true);
        rodar_ate(&mut y, 3_000, |_| true);
        let hx: Vec<_> = x.iter().map(Placa::hash_do_estado).collect();
        let hy: Vec<_> = y.iter().map(Placa::hash_do_estado).collect();
        assert_eq!(hx, hy);
        assert!(x.iter().all(|p| p.world.tick == 3_000));
    }

    /// V13.6.9: correr solto dá o mesmo estado que o passo a passo em lote
    /// de antes, placa por placa.
    #[test]
    fn correr_solto_igual_ao_passo_a_passo() {
        let b = exemplo();
        let g = b.genoma().unwrap();
        let mut x = b.montar(&g).unwrap();
        let mut y = b.montar(&g).unwrap();
        rodar_ate(&mut x, 2_500, |_| true);
        let flow = corrente_da_placa();
        for p in y.iter_mut() {
            while p.world.tick < 2_500 {
                p.passo(&flow);
            }
        }
        let hx: Vec<_> = x.iter().map(Placa::hash_do_estado).collect();
        let hy: Vec<_> = y.iter().map(Placa::hash_do_estado).collect();
        assert_eq!(hx, hy);
    }

    /// Parar no meio deixa todas as placas no mesmo tick.
    #[test]
    fn parar_no_meio_deixa_tick_comum() {
        let b = exemplo();
        let g = b.genoma().unwrap();
        let mut x = b.montar(&g).unwrap();
        let mut chamadas = 0;
        rodar_ate(&mut x, 1_000_000, |_| {
            chamadas += 1;
            chamadas < 3
        });
        let t = x[0].world.tick;
        assert!(t > 0 && t < 1_000_000);
        assert!(x.iter().all(|p| p.world.tick == t));
    }

    /// V13.7.0: a agenda muda a regra no tick marcado. Até ele, a placa é a
    /// mesma sem agenda; depois, não. Marcar o valor que já vale não muda nada.
    #[test]
    fn agenda_muda_a_regra_no_tick_marcado() {
        use crate::laboratorio::agenda::Mudanca;
        let mudar = |valor: f64| {
            let mut b = exemplo();
            b.experimento.placas.truncate(1);
            b.experimento.placas[0].agenda =
                vec![Mudanca { tick: 500, regras: serde_json::from_value(serde_json::json!({ "phyto_gen": valor })).unwrap() }];
            b
        };
        let hashes = |b: &Bateria| {
            let mut p = b.montar(&b.genoma().unwrap()).unwrap();
            [500, 501, 2_500].map(|t| {
                rodar_ate(&mut p, t, |_| true);
                (p[0].hash_do_estado(), p[0].env.phyto_gen)
            })
        };
        let mut sem = exemplo();
        sem.experimento.placas.truncate(1);
        let igual = f64::from(sem.experimento.placas[0].env.clone().sanitized().phyto_gen);
        let (base, mesma, outra) = (hashes(&sem), hashes(&mudar(igual)), hashes(&mudar(2.0)));
        assert_eq!(base, mesma);
        assert_eq!(base[0], outra[0], "até o tick 500 nada muda");
        assert_eq!(outra[1].1, 2.0);
        assert_ne!(base[2].0, outra[2].0);
    }

    /// V13.7.0: fundadoras misturadas, com a parte de cada uma medida.
    #[test]
    fn fundadoras_misturadas_entram_e_sao_medidas() {
        for aquecer in [0, 20] {
            let mut b = exemplo();
            b.experimento.placas.truncate(1);
            (b.experimento.celulas, b.experimento.fitos, b.experimento.aquecer) = (10, 20, aquecer);
            b.experimento.invasora = Some(Invasora { neural: "baseline_auto".into(), genoma: None, fracao: 0.2 });
            let b = Bateria::ler(&b.texto()).unwrap();
            let mut p = b.montar(&b.genoma().unwrap()).unwrap();
            for tick in [0, 1] {
                rodar_ate(&mut p, tick, |_| true);
                if p[0].world.organisms.is_empty() {
                    continue; // pré-aquecida: as células entram no primeiro tick
                }
                assert_eq!(p[0].world.organisms.len(), 10);
                assert_eq!(p[0].indicadores().invasoras, Some(0.2), "tick {tick}");
            }
            assert!(!p[0].world.organisms.is_empty());
        }
        let mut b = exemplo();
        b.experimento.invasora = Some(Invasora { neural: "ninguem".into(), genoma: None, fracao: 0.2 });
        assert!(b.montar(&b.genoma().unwrap()).is_err());
    }

    /// Campos que a bateria não conhece não quebram a leitura (arquivos de
    /// versões mais novas do mesmo formato).
    #[test]
    fn campos_desconhecidos_sao_ignorados() {
        let mut v: serde_json::Value = serde_json::from_str(&exemplo().texto()).unwrap();
        v["campo_novo"] = serde_json::json!(1);
        assert!(Bateria::ler(&v.to_string()).is_ok());
    }
}
