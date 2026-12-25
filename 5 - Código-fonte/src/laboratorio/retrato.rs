//! Retrato de um mundo (V13.6.12): o que as médias escondem.
//!
//! Serve à Placa de Petri, ao `ngu-placa` **e ao Sandbox**: todos chamam
//! [`Retrato::de`] com o `World` deles, então a mesma medida quer dizer a
//! mesma coisa nos dois lugares. O retrato só lê o mundo: não sorteia, não
//! escreve e não entra no checkpoint, e por isso o hash de estado não muda.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::simulation::brain::EXTERNAL_SLOT_COUNT;
use crate::simulation::genome::Species;
use crate::simulation::world::{Organism, SpeciesStats, World, BEHAVIOR_ACTIVE_THRESHOLD};

/// Linhagens (nós da árvore) descritas em cada retrato, as com mais vivas.
pub const LINHAGENS_NO_RETRATO: usize = 8;
/// Intervalo entre duas fotos dos genomas das maiores linhagens.
pub const GENOMAS_A_CADA: u64 = 10_000;
/// Quantas linhagens entram em cada foto dos genomas.
pub const GENOMAS_POR_FOTO: usize = 3;

/// Uma linhagem no instante do retrato. `vivas` 0 = posição vazia.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerfilDaLinhagem {
    pub no: u32,
    pub vivas: u32,
    /// Sensores externos lidos por célula, em média.
    pub sensores: f32,
    /// Fração das células com Fagocitar e com Reproduzir ligados agora.
    pub cacando: f32,
    pub dividindo: f32,
    pub energia: f32,
}

/// V14.0.0: uma das duas espécies no instante do retrato.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerfilDaEspecie {
    pub vivas: u32,
    pub energia: f32,
    /// Fração das vivas com alguma ligação que lê o PC (feromônio do canibal).
    pub sentem_pc: f32,
    /// Fração das vivas emitindo PC agora. No vegetariano, são os imitadores.
    pub emitem_pc: f32,
    /// Nascimentos, mortes por causa e energia comida, desde a abertura.
    pub contas: SpeciesStats,
}

/// Slots do terceiro canal químico, que nas espécies é o PC.
const LEITURA_DO_PC: u32 = 0b111 << 18;

impl PerfilDaEspecie {
    fn de(world: &World, especie: Species) -> Self {
        let mut perfil = Self { contas: world.species_stats[especie as usize], ..Self::default() };
        let (mut energia, mut sentem, mut emitem) = (0.0f64, 0u32, 0u32);
        for o in world.organisms.iter().filter(|o| o.species() == especie) {
            perfil.vivas += 1;
            energia += o.energy as f64;
            sentem += (o.brain.external_reads() & LEITURA_DO_PC != 0) as u32;
            emitem += (o.motors.emit_p3 > BEHAVIOR_ACTIVE_THRESHOLD) as u32;
        }
        if perfil.vivas > 0 {
            let n = perfil.vivas as f64;
            perfil.energia = mil(energia / n);
            perfil.sentem_pc = mil(sentem as f64 / n);
            perfil.emitem_pc = mil(emitem as f64 / n);
        }
        perfil
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Retrato {
    /// V14.0.0: vegetarianos e canibais. Tudo zero num mundo sem espécies.
    pub vegetarianos: PerfilDaEspecie,
    pub canibais: PerfilDaEspecie,
    /// Fração das células vivas que lê cada sensor externo, na ordem dos slots.
    pub sensores: [f32; EXTERNAL_SLOT_COUNT],
    /// Faixas entre as células: 10%, 25%, mediana, 75% e 90%.
    pub faixa_sensores: [f32; 5],
    pub faixa_nos: [f32; 5],
    pub faixa_energia: [f32; 5],
    pub linhagens: [PerfilDaLinhagem; LINHAGENS_NO_RETRATO],
    /// Colônias de fito, quantas têm membrana e o tamanho da maior.
    pub colonias: u32,
    pub colonias_com_membrana: u32,
    pub maior_colonia: u32,
    /// Estoque médio do fito: é a energia que ele rende a quem o come.
    pub valor_do_fito: f32,
}

/// O genoma de uma célula de uma das maiores linhagens (linha de `genomas.jsonl`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FotoDoGenoma {
    pub tick: u64,
    pub no: u32,
    pub codigo: String,
    pub vivas: u32,
    /// A célula mais antiga da linhagem (menor id): é dela o genoma.
    pub celula: u64,
    pub geracao: u32,
    pub sensores: u32,
    /// Hexadecimal, como em `experimento.genoma` das baterias.
    pub genoma: String,
}

fn mil(valor: f64) -> f32 {
    ((valor * 1000.0).round() / 1000.0) as f32
}

/// Percentis por posição mais próxima; tudo zero sem células.
fn faixa(mut valores: Vec<f32>) -> [f32; 5] {
    if valores.is_empty() {
        return [0.0; 5];
    }
    valores.sort_unstable_by(f32::total_cmp);
    let ultimo = (valores.len() - 1) as f32;
    [0.10, 0.25, 0.50, 0.75, 0.90].map(|p| mil(valores[(p * ultimo).round() as usize] as f64))
}

/// Células de cada nó da árvore, do maior para o menor (empate: menor nó).
/// Célula ainda sem nó fica de fora.
fn por_linhagem(world: &World) -> Vec<(u32, Vec<&Organism>)> {
    let mut nos: HashMap<u32, Vec<&Organism>> = HashMap::new();
    for o in world.organisms.iter().filter(|o| o.lineage_node != u32::MAX) {
        nos.entry(o.lineage_node).or_default().push(o);
    }
    let mut lista: Vec<_> = nos.into_iter().collect();
    lista.sort_unstable_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    lista
}

impl Retrato {
    pub fn de(world: &World) -> Self {
        let n = world.organisms.len();
        let lidos = |o: &Organism| o.brain.external_reads().count_ones();
        let mut contagem = [0u32; EXTERNAL_SLOT_COUNT];
        for o in &world.organisms {
            let mascara = o.brain.external_reads();
            for (slot, total) in contagem.iter_mut().enumerate() {
                *total += mascara >> slot & 1;
            }
        }
        let mut linhagens = [PerfilDaLinhagem::default(); LINHAGENS_NO_RETRATO];
        for (vaga, (no, celulas)) in linhagens.iter_mut().zip(por_linhagem(world)) {
            let media = |f: &dyn Fn(&Organism) -> f64| mil(celulas.iter().map(|o| f(o)).sum::<f64>() / celulas.len() as f64);
            let ligado = |v: f32| (v > BEHAVIOR_ACTIVE_THRESHOLD) as u8 as f64;
            *vaga = PerfilDaLinhagem {
                no,
                vivas: celulas.len() as u32,
                sensores: media(&|o| lidos(o) as f64),
                cacando: media(&|o| ligado(o.motors.phagocytose)),
                dividindo: media(&|o| ligado(o.motors.reproduce)),
                energia: media(&|o| o.energy as f64),
            };
        }
        // Uma entrada por colônia: tamanho e se tem membrana.
        let mut colonias: HashMap<u32, (u32, bool)> = HashMap::new();
        for fito in &world.food {
            let c = colonias.entry(fito.colony).or_default();
            c.0 += 1;
            c.1 |= fito.in_membrane_colony();
        }
        Self {
            vegetarianos: PerfilDaEspecie::de(world, Species::Vegetarian),
            canibais: PerfilDaEspecie::de(world, Species::Cannibal),
            sensores: contagem.map(|c| if n == 0 { 0.0 } else { mil(c as f64 / n as f64) }),
            faixa_sensores: faixa(world.organisms.iter().map(|o| lidos(o) as f32).collect()),
            faixa_nos: faixa(world.organisms.iter().map(|o| o.brain.active_node_count() as f32).collect()),
            faixa_energia: faixa(world.organisms.iter().map(|o| o.energy).collect()),
            linhagens,
            colonias: colonias.len() as u32,
            colonias_com_membrana: colonias.values().filter(|c| c.1).count() as u32,
            maior_colonia: colonias.values().map(|c| c.0).max().unwrap_or(0),
            valor_do_fito: if world.food.is_empty() {
                0.0
            } else {
                mil(world.food.iter().map(|f| f.stock.max(0.0) as f64).sum::<f64>() / world.food.len() as f64)
            },
        }
    }
}

/// O genoma da célula mais antiga de cada uma das maiores linhagens.
pub fn fotografar_genomas(world: &World) -> Vec<FotoDoGenoma> {
    por_linhagem(world)
        .into_iter()
        .take(GENOMAS_POR_FOTO)
        .filter_map(|(no, celulas)| {
            let antiga = celulas.iter().min_by_key(|o| o.id)?;
            Some(FotoDoGenoma {
                tick: world.tick,
                no,
                codigo: world.genealogy.nodes.get(&no).map(|n| n.code()).unwrap_or_default(),
                vivas: celulas.len() as u32,
                celula: antiga.id,
                geracao: antiga.generation,
                sensores: antiga.brain.external_reads().count_ones(),
                genoma: crate::laboratorio::bateria::genoma_em_hex(&antiga.genome),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laboratorio::placa::{corrente_da_placa, Placa, PlacaSpec};
    use crate::laboratorio::regras::EnvSettings;
    use crate::simulation::genome::Genome;

    #[test]
    fn faixa_de_valores_conhecidos() {
        assert_eq!(faixa(vec![]), [0.0; 5]);
        assert_eq!(faixa((0..=100).rev().map(|v| v as f32).collect()), [10.0, 25.0, 50.0, 75.0, 90.0]);
    }

    #[test]
    fn retrato_concorda_com_o_mundo() {
        let spec = PlacaSpec { env: EnvSettings::default(), seed: "11".into(), rotulo: String::new(), agenda: Vec::new() };
        let mut p = Placa::nova_com_intervalo(spec, &Genome::baseline(), 5, 20, 250);
        let flow = corrente_da_placa();
        for _ in 0..300 {
            p.passo(&flow);
        }
        let r = Retrato::de(&p.world);
        assert_eq!(r, Retrato::de(&p.world), "medir de novo dá o mesmo");
        assert!(!p.world.organisms.is_empty());
        // A soma das frações é a média de sensores lidos por célula.
        let media = p.world.organisms.iter().map(|o| o.brain.external_reads().count_ones() as f32).sum::<f32>()
            / p.world.organisms.len() as f32;
        assert!((r.sensores.iter().sum::<f32>() - media).abs() < 0.05);
        assert!(r.faixa_energia.windows(2).all(|w| w[0] <= w[1]));
        assert!(r.linhagens.iter().map(|l| l.vivas as usize).sum::<usize>() <= p.world.organisms.len());
        assert_eq!(r.colonias as usize, p.world.phytoplankton_colony_stats().0);
        let fotos = fotografar_genomas(&p.world);
        assert!(!fotos.is_empty());
        assert!(crate::laboratorio::bateria::genoma_de_hex(&fotos[0].genoma).is_ok());
    }

    #[test]
    fn mundo_vazio_nao_quebra() {
        let world = World::new_with_map(1, 0, crate::environment::map::MapDefinition::empty());
        assert_eq!(Retrato::de(&world).faixa_sensores, [0.0; 5]);
        assert!(fotografar_genomas(&world).is_empty());
    }
}
