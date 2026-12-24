//! Fundadoras misturadas (V13.7.0): um mundo que começa com duas linhagens.
//!
//! Serve para perguntas de invasão: 95% de canibais e 5% de reprodutoras, por
//! exemplo, e ver quem toma o mundo. Vale para a Placa de Petri, o `ngu-placa`
//! e o Sandbox. Sem invasora, a lista é a de sempre: o mesmo genoma repetido.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::simulation::genome::Genome;
use crate::simulation::world::World;

/// A segunda fundadora de uma bateria. `genoma` (hexadecimal) vale mais que
/// `neural`, como na célula principal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Invasora {
    pub neural: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genoma: Option<String>,
    /// Parte das fundadoras que é invasora (0 a 1).
    pub fracao: f32,
}

/// Quem funda o mundo, na ordem em que as células entram.
#[derive(Clone)]
pub struct Fundadoras {
    pub genomas: Vec<Genome>,
    /// Residente e invasora, quando há as duas.
    pub par: Option<(Genome, Genome)>,
}

impl Fundadoras {
    pub fn iguais(genoma: &Genome, quantas: usize) -> Self {
        Self { genomas: vec![genoma.clone(); quantas.max(1)], par: None }
    }

    /// Sempre entra pelo menos uma de cada, e as invasoras se espalham pela
    /// lista: ninguém começa com o canto da placa só para si.
    pub fn com_invasora(residente: &Genome, invasora: &Genome, fracao: f32, quantas: usize) -> Self {
        let n = quantas.max(2);
        let k = ((n as f32 * fracao.clamp(0.0, 1.0)).round() as usize).clamp(1, n - 1);
        let genomas = (0..n)
            .map(|i| if (i + 1) * k / n > i * k / n { invasora.clone() } else { residente.clone() })
            .collect();
        Self { genomas, par: Some((residente.clone(), invasora.clone())) }
    }

    /// Parte das células vivas que descende da invasora. `None` sem invasora.
    pub fn fracao_invasora(&self, world: &World) -> Option<f32> {
        self.par.as_ref().map(|(residente, invasora)| fracao_invasora(world, residente, invasora))
    }
}

/// Sobe a árvore de cada célula até a fundadora e vê a qual das duas ela se
/// parece mais. Pela semelhança, e não por igualdade, porque no Sandbox cada
/// fundadora nasce com uma rodada de mutação. Só lê o mundo.
pub fn fracao_invasora(world: &World, residente: &Genome, invasora: &Genome) -> f32 {
    let distancia = |a: &Genome, b: &Genome| a.bytes().iter().zip(b.bytes()).map(|(x, y)| (x ^ y).count_ones()).sum::<u32>();
    let e_invasora = |origem: &Genome| distancia(origem, invasora) < distancia(origem, residente);
    let mut da_invasora: HashMap<u32, bool> = HashMap::new();
    let mut invasoras = 0usize;
    for o in &world.organisms {
        invasoras += match world.genealogy.nodes.get(&o.lineage_node) {
            // Célula que acabou de entrar ainda não tem nó: vale o genoma dela.
            None => e_invasora(&o.genome),
            Some(no) => *da_invasora.entry(no.id).or_insert_with(|| {
                let mut no = no;
                while let Some(acima) = no.parent.and_then(|p| world.genealogy.nodes.get(&p)) {
                    no = acima;
                }
                e_invasora(&no.founder_genome)
            }),
        } as usize;
    }
    invasoras as f32 / world.organisms.len().max(1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mistura_na_proporcao_pedida_e_espalhada() {
        let (a, b) = (Genome::food_gradient_ideal(), Genome::baseline_automutation());
        let quais = |fracao, n| {
            Fundadoras::com_invasora(&a, &b, fracao, n).genomas.iter().map(|g| g.bytes() == b.bytes()).collect::<Vec<_>>()
        };
        let v = quais(0.05, 40);
        assert_eq!((v.len(), v.iter().filter(|x| **x).count()), (40, 2));
        assert!(v[19] && v[39], "uma em cada metade");
        assert_eq!(quais(0.5, 4), [false, true, false, true]);
        assert_eq!(quais(0.0, 10).iter().filter(|x| **x).count(), 1, "pelo menos uma");
        assert_eq!(quais(1.0, 10).iter().filter(|x| **x).count(), 9, "nunca todas");
    }
}
