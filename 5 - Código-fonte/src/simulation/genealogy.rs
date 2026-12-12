//! V10.0.0: genealogia das células.
//!
//! Cada célula sabe quem é a mãe (`parent_id`) e em que **nó** da árvore
//! está. Um nó é um trecho de descendência com a mesma **amarração**: o
//! conjunto das ligações que funcionam (origem → destino, com o sinal do
//! peso). A filha herda o nó da mãe enquanto a amarração dela for igual à do
//! fundador do nó; quando ganha ou perde ligações (pelo menos
//! `sensitivity`), abre um nó novo, filho do nó da mãe.
//!
//! Nada aqui usa sorteio nem entra no checkpoint do mundo: a simulação e o
//! hash do estado ficam exatamente iguais. A genealogia vai num bloco
//! separado no fim da run salva (`write_to` / `read_from`).

use std::collections::BTreeMap;
use std::io::{self, Read, Write};

use crate::simulation::brain::DecodedConnection;
use crate::simulation::genome::{Genome, GENOME_BYTES};

/// Célula ainda sem nó (recém-inserida, carregada de save antigo...).
pub const NO_NODE: u32 = u32::MAX;
/// Nó extinto, sem nós-filhos e que nunca passou disso some da tabela
/// (vira só uma contagem no nó-pai). Evita milhares de nós de uma célula só.
pub const PRUNE_PEAK: u32 = 5;
const MAGIC: &[u8; 8] = b"NGUGEN01";

/// Uma ligação da amarração: origem, destino e sinal do peso (+1/−1).
pub type Wire = (u8, u8, i8);

/// Amarração canônica: pares únicos e ordenados. Registros repetidos do
/// mesmo par somam o peso (é o que a rede faz).
pub fn wiring_of(connections: &[DecodedConnection]) -> Vec<Wire> {
    let mut sums: BTreeMap<(u8, u8), f32> = BTreeMap::new();
    for connection in connections {
        *sums
            .entry((connection.source as u8, connection.destination as u8))
            .or_insert(0.0) += connection.weight;
    }
    sums.into_iter()
        .filter(|(_, weight)| *weight != 0.0)
        .map(|((source, destination), weight)| (source, destination, if weight > 0.0 { 1 } else { -1 }))
        .collect()
}

/// V13.2.0: amarração da topologia de 59 slots → atual (internos e
/// motores andam +3 para abrir Lz, Lzx e Lzy). A ordem canônica se mantém,
/// porque o deslocamento é monótono.
fn wiring_with_light_slots(wiring: &[Wire]) -> Vec<Wire> {
    wiring
        .iter()
        .map(|&(source, destination, sign)| {
            (
                Genome::light_slot_remap(source as usize) as u8,
                Genome::light_slot_remap(destination as usize) as u8,
                sign,
            )
        })
        .collect()
}

/// Quantas ligações uma amarração tem e a outra não (diferença simétrica).
pub fn wiring_distance(left: &[Wire], right: &[Wire]) -> usize {
    let (mut i, mut j, mut distance) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        match left[i].cmp(&right[j]) {
            std::cmp::Ordering::Equal => {
                i += 1;
                j += 1;
            }
            std::cmp::Ordering::Less => {
                distance += 1;
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                distance += 1;
                j += 1;
            }
        }
    }
    distance + (left.len() - i) + (right.len() - j)
}

#[derive(Clone)]
pub struct LineageNode {
    pub id: u32,
    pub parent: Option<u32>,
    /// Número da linhagem (1, 2, ...): o fundador raiz.
    pub lineage: u32,
    /// Posição dentro da linhagem: 0 = fundador; o código fica "L.k".
    pub sequence: u32,
    pub opened_tick: u64,
    pub opened_generation: u32,
    pub max_generation: u32,
    pub founder_id: u64,
    pub founder_genome: Genome,
    pub wiring: Vec<Wire>,
    pub alive: u32,
    pub peak: u32,
    pub births: u64,
    pub extinct_tick: Option<u64>,
    /// Nós-filhos que ainda estão na tabela.
    pub children: u32,
    /// Nós-filhos pequenos que morreram e saíram da tabela.
    pub pruned_children: u32,
    /// Próximo número de sequência (só usado no fundador da linhagem).
    next_sequence: u32,
}

impl LineageNode {
    pub fn code(&self) -> String {
        if self.sequence == 0 {
            format!("{}", self.lineage)
        } else {
            format!("{}.{}", self.lineage, self.sequence)
        }
    }

    /// "N gerações nessa amarração".
    pub fn generations(&self) -> u32 {
        self.max_generation.saturating_sub(self.opened_generation)
    }
}

#[derive(Clone)]
pub struct Genealogy {
    pub nodes: BTreeMap<u32, LineageNode>,
    pub next_node_id: u32,
    pub next_lineage: u32,
    /// Quantas ligações diferentes abrem um nó novo (1 a 3).
    pub sensitivity: u32,
    /// Nós pequenos extintos removidos da tabela, no total.
    pub pruned_total: u64,
}

impl Default for Genealogy {
    fn default() -> Self {
        Self {
            nodes: BTreeMap::new(),
            next_node_id: 1,
            next_lineage: 1,
            sensitivity: 1,
            pruned_total: 0,
        }
    }
}

impl Genealogy {
    /// V13.2.0: migra uma genealogia gravada com a topologia de 59 slots.
    pub fn open_light_slots(&mut self) {
        for node in self.nodes.values_mut() {
            node.founder_genome = node.founder_genome.with_light_slots();
            node.wiring = wiring_with_light_slots(&node.wiring);
        }
    }

    pub fn set_sensitivity(&mut self, value: u32) {
        self.sensitivity = value.clamp(1, 3);
    }

    /// Abre a raiz de uma linhagem nova para uma célula sem mãe conhecida.
    pub fn open_founder(
        &mut self,
        organism_id: u64,
        genome: &Genome,
        wiring: Vec<Wire>,
        generation: u32,
        tick: u64,
    ) -> u32 {
        let id = self.next_node_id;
        self.next_node_id += 1;
        let lineage = self.next_lineage;
        self.next_lineage += 1;
        self.nodes.insert(
            id,
            LineageNode {
                id,
                parent: None,
                lineage,
                sequence: 0,
                opened_tick: tick,
                opened_generation: generation,
                max_generation: generation,
                founder_id: organism_id,
                founder_genome: genome.clone(),
                wiring,
                alive: 0,
                peak: 0,
                births: 0,
                extinct_tick: None,
                children: 0,
                pruned_children: 0,
                next_sequence: 1,
            },
        );
        id
    }

    /// Nascimento: devolve o nó da filha (o da mãe ou um novo).
    pub fn register_birth(
        &mut self,
        parent_node: u32,
        child_id: u64,
        child_genome: &Genome,
        child_wiring: Vec<Wire>,
        generation: u32,
        tick: u64,
    ) -> u32 {
        let sensitivity = self.sensitivity as usize;
        let Some(node) = self.nodes.get_mut(&parent_node) else {
            return self.open_founder(child_id, child_genome, child_wiring, generation, tick);
        };
        node.births += 1;
        if wiring_distance(&node.wiring, &child_wiring) < sensitivity {
            node.max_generation = node.max_generation.max(generation);
            return parent_node;
        }
        node.children += 1;
        let lineage = node.lineage;
        let root = self
            .nodes
            .values_mut()
            .find(|candidate| candidate.lineage == lineage && candidate.sequence == 0);
        let sequence = match root {
            Some(root) => {
                let value = root.next_sequence;
                root.next_sequence += 1;
                value
            }
            None => 1,
        };
        let id = self.next_node_id;
        self.next_node_id += 1;
        self.nodes.insert(
            id,
            LineageNode {
                id,
                parent: Some(parent_node),
                lineage,
                sequence,
                opened_tick: tick,
                opened_generation: generation,
                max_generation: generation,
                founder_id: child_id,
                founder_genome: child_genome.clone(),
                wiring: child_wiring,
                alive: 0,
                peak: 0,
                births: 0,
                extinct_tick: None,
                children: 0,
                pruned_children: 0,
                next_sequence: 1,
            },
        );
        id
    }

    /// Recontagem das vivas por nó (uma passada nas células), pico,
    /// extinção e poda dos nós pequenos sem descendência.
    pub fn refresh(&mut self, nodes_of_living: impl Iterator<Item = u32>, tick: u64) {
        for node in self.nodes.values_mut() {
            node.alive = 0;
        }
        for id in nodes_of_living {
            if let Some(node) = self.nodes.get_mut(&id) {
                node.alive += 1;
            }
        }
        let mut prune: Vec<u32> = Vec::new();
        for node in self.nodes.values_mut() {
            node.peak = node.peak.max(node.alive);
            if node.alive == 0 {
                if node.extinct_tick.is_none() {
                    node.extinct_tick = Some(tick);
                }
                if node.children == 0 && node.peak < PRUNE_PEAK && node.parent.is_some() {
                    prune.push(node.id);
                }
            } else {
                node.extinct_tick = None;
            }
        }
        // Poda em cascata: um pai pequeno e extinto que fica sem filhos sai também.
        while let Some(id) = prune.pop() {
            let Some(node) = self.nodes.remove(&id) else { continue };
            self.pruned_total += 1;
            if let Some(parent_id) = node.parent {
                if let Some(parent) = self.nodes.get_mut(&parent_id) {
                    parent.children = parent.children.saturating_sub(1);
                    parent.pruned_children += 1 + node.pruned_children;
                    if parent.children == 0
                        && parent.alive == 0
                        && parent.peak < PRUNE_PEAK
                        && parent.parent.is_some()
                    {
                        prune.push(parent_id);
                    }
                }
            }
        }
    }

    pub fn write_to(
        &self,
        writer: &mut impl Write,
        organisms: &[(u64, u64, u32, u64)],
    ) -> io::Result<()> {
        writer.write_all(MAGIC)?;
        writer.write_all(&self.next_node_id.to_le_bytes())?;
        writer.write_all(&self.next_lineage.to_le_bytes())?;
        writer.write_all(&self.sensitivity.to_le_bytes())?;
        writer.write_all(&self.pruned_total.to_le_bytes())?;
        writer.write_all(&(self.nodes.len() as u32).to_le_bytes())?;
        for node in self.nodes.values() {
            writer.write_all(&node.id.to_le_bytes())?;
            writer.write_all(&node.parent.unwrap_or(NO_NODE).to_le_bytes())?;
            writer.write_all(&node.lineage.to_le_bytes())?;
            writer.write_all(&node.sequence.to_le_bytes())?;
            writer.write_all(&node.opened_tick.to_le_bytes())?;
            writer.write_all(&node.opened_generation.to_le_bytes())?;
            writer.write_all(&node.max_generation.to_le_bytes())?;
            writer.write_all(&node.founder_id.to_le_bytes())?;
            writer.write_all(node.founder_genome.bytes())?;
            writer.write_all(&(node.wiring.len() as u16).to_le_bytes())?;
            for (source, destination, sign) in &node.wiring {
                writer.write_all(&[*source, *destination, *sign as u8])?;
            }
            writer.write_all(&node.peak.to_le_bytes())?;
            writer.write_all(&node.births.to_le_bytes())?;
            writer.write_all(&node.extinct_tick.unwrap_or(u64::MAX).to_le_bytes())?;
            writer.write_all(&node.children.to_le_bytes())?;
            writer.write_all(&node.pruned_children.to_le_bytes())?;
            writer.write_all(&node.next_sequence.to_le_bytes())?;
        }
        writer.write_all(&(organisms.len() as u32).to_le_bytes())?;
        for (id, parent, node, birth) in organisms {
            writer.write_all(&id.to_le_bytes())?;
            writer.write_all(&parent.to_le_bytes())?;
            writer.write_all(&node.to_le_bytes())?;
            writer.write_all(&birth.to_le_bytes())?;
        }
        Ok(())
    }

    /// Lê o bloco. Devolve a genealogia e (id, mãe, nó, nascimento) por célula.
    pub fn read_from(reader: &mut impl Read) -> io::Result<(Self, Vec<(u64, u64, u32, u64)>)> {
        let mut magic = [0u8; 8];
        reader.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "sem bloco de genealogia"));
        }
        let mut genealogy = Genealogy {
            next_node_id: read_u32(reader)?,
            next_lineage: read_u32(reader)?,
            sensitivity: read_u32(reader)?.clamp(1, 3),
            pruned_total: read_u64(reader)?,
            nodes: BTreeMap::new(),
        };
        let count = read_u32(reader)?;
        for _ in 0..count {
            let id = read_u32(reader)?;
            let parent = read_u32(reader)?;
            let lineage = read_u32(reader)?;
            let sequence = read_u32(reader)?;
            let opened_tick = read_u64(reader)?;
            let opened_generation = read_u32(reader)?;
            let max_generation = read_u32(reader)?;
            let founder_id = read_u64(reader)?;
            let mut bits = [0u8; GENOME_BYTES];
            reader.read_exact(&mut bits)?;
            let wires = read_u16(reader)?;
            let mut wiring = Vec::with_capacity(wires as usize);
            for _ in 0..wires {
                let mut triple = [0u8; 3];
                reader.read_exact(&mut triple)?;
                wiring.push((triple[0], triple[1], triple[2] as i8));
            }
            let peak = read_u32(reader)?;
            let births = read_u64(reader)?;
            let extinct = read_u64(reader)?;
            let children = read_u32(reader)?;
            let pruned_children = read_u32(reader)?;
            let next_sequence = read_u32(reader)?;
            genealogy.nodes.insert(
                id,
                LineageNode {
                    id,
                    parent: (parent != NO_NODE).then_some(parent),
                    lineage,
                    sequence,
                    opened_tick,
                    opened_generation,
                    max_generation,
                    founder_id,
                    founder_genome: Genome::from_bytes(bits),
                    wiring,
                    alive: 0,
                    peak,
                    births,
                    extinct_tick: (extinct != u64::MAX).then_some(extinct),
                    children,
                    pruned_children,
                    next_sequence,
                },
            );
        }
        let cells = read_u32(reader)?;
        let mut organisms = Vec::with_capacity(cells as usize);
        for _ in 0..cells {
            organisms.push((read_u64(reader)?, read_u64(reader)?, read_u32(reader)?, read_u64(reader)?));
        }
        Ok((genealogy, organisms))
    }
}

fn read_u16(reader: &mut impl Read) -> io::Result<u16> {
    let mut bytes = [0u8; 2];
    reader.read_exact(&mut bytes)?;
    Ok(u16::from_le_bytes(bytes))
}

fn read_u32(reader: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0u8; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_u64(reader: &mut impl Read) -> io::Result<u64> {
    let mut bytes = [0u8; 8];
    reader.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connection(source: usize, destination: usize, weight: f32) -> DecodedConnection {
        DecodedConnection { source, destination, weight }
    }

    #[test]
    fn amarracao_soma_repetidos_e_ignora_peso_zero() {
        let wiring = wiring_of(&[
            connection(3, 50, 0.5),
            connection(3, 50, 0.25),
            connection(4, 51, 0.5),
            connection(4, 51, -0.5),
            connection(6, 52, -1.0),
        ]);
        assert_eq!(wiring, vec![(3, 50, 1), (6, 52, -1)]);
    }

    #[test]
    fn distancia_conta_ganhos_e_perdas() {
        let a = vec![(1, 50, 1), (2, 51, 1), (3, 52, -1)];
        let b = vec![(1, 50, 1), (3, 52, 1), (4, 53, 1)];
        assert_eq!(wiring_distance(&a, &a), 0);
        // perde (2,51,+) e (3,52,−); ganha (3,52,+) e (4,53,+).
        assert_eq!(wiring_distance(&a, &b), 4);
    }

    #[test]
    fn filha_igual_fica_no_no_e_diferente_abre_outro() {
        let genome = Genome::from_bytes([0; GENOME_BYTES]);
        let mut genealogy = Genealogy::default();
        let root = genealogy.open_founder(1, &genome, vec![(1, 50, 1)], 0, 0);
        let same = genealogy.register_birth(root, 2, &genome, vec![(1, 50, 1)], 1, 10);
        assert_eq!(same, root);
        let new = genealogy.register_birth(root, 3, &genome, vec![(1, 50, 1), (2, 51, 1)], 1, 11);
        assert_ne!(new, root);
        let node = &genealogy.nodes[&new];
        assert_eq!(node.parent, Some(root));
        assert_eq!(node.code(), "1.1");
        assert_eq!(genealogy.nodes[&root].children, 1);
        // Sensibilidade 2: uma ligação a mais não basta.
        genealogy.set_sensitivity(2);
        let still = genealogy.register_birth(root, 4, &genome, vec![(1, 50, 1), (9, 55, 1)], 1, 12);
        assert_eq!(still, root);
    }

    #[test]
    fn no_pequeno_extinto_sai_da_tabela() {
        let genome = Genome::from_bytes([0; GENOME_BYTES]);
        let mut genealogy = Genealogy::default();
        let root = genealogy.open_founder(1, &genome, vec![], 0, 0);
        let small = genealogy.register_birth(root, 2, &genome, vec![(1, 50, 1)], 1, 1);
        genealogy.refresh([root, small].into_iter(), 2);
        assert!(genealogy.nodes.contains_key(&small));
        genealogy.refresh([root].into_iter(), 3);
        assert!(!genealogy.nodes.contains_key(&small));
        assert_eq!(genealogy.nodes[&root].pruned_children, 1);
        assert_eq!(genealogy.nodes[&root].children, 0);
    }

    #[test]
    fn ida_e_volta_no_bloco() {
        let genome = Genome::from_bytes([0; GENOME_BYTES]);
        let mut genealogy = Genealogy::default();
        let root = genealogy.open_founder(1, &genome, vec![(1, 50, 1)], 0, 0);
        let child = genealogy.register_birth(root, 2, &genome, vec![(2, 51, -1)], 1, 5);
        genealogy.refresh([root, child, child].into_iter(), 6);
        let mut bytes = Vec::new();
        genealogy.write_to(&mut bytes, &[(2, 1, child, 5)]).unwrap();
        let (back, cells) = Genealogy::read_from(&mut bytes.as_slice()).unwrap();
        assert_eq!(cells, vec![(2, 1, child, 5)]);
        assert_eq!(back.nodes.len(), 2);
        assert_eq!(back.nodes[&child].wiring, vec![(2, 51, -1)]);
        assert_eq!(back.nodes[&child].peak, 2);
        assert_eq!(back.next_node_id, genealogy.next_node_id);
    }
}
