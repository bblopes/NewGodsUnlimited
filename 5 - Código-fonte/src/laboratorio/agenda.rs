//! Agenda (V13.7.0): regras do mundo que mudam sozinhas num tick marcado.
//!
//! Cada mudança diz só os campos de [`EnvSettings`] que mudam. Vale para a
//! Placa de Petri, o `ngu-placa` e o Sandbox. Uma mudança marcada para o tick
//! T entra depois de T ticks completos, antes do seguinte.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::laboratorio::regras::EnvSettings;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mudanca {
    pub tick: u64,
    /// Campo de `EnvSettings` → valor novo.
    pub regras: Map<String, Value>,
}

impl Mudanca {
    /// As regras depois desta mudança.
    pub fn aplicada(&self, env: &EnvSettings) -> Result<EnvSettings, String> {
        let Ok(Value::Object(mut campos)) = serde_json::to_value(env) else {
            return Err("regras ilegíveis".into());
        };
        for (campo, valor) in &self.regras {
            if campos.insert(campo.clone(), valor.clone()).is_none() {
                return Err(format!("agenda, tick {}: não existe a regra \"{campo}\"", self.tick));
            }
        }
        serde_json::from_value::<EnvSettings>(Value::Object(campos))
            .map(EnvSettings::sanitized)
            .map_err(|e| format!("agenda, tick {}: {e}", self.tick))
    }
}

/// Confere todas as mudanças e devolve a agenda na ordem dos ticks.
pub fn conferida(mut agenda: Vec<Mudanca>, env: &EnvSettings) -> Result<Vec<Mudanca>, String> {
    agenda.sort_by_key(|m| m.tick);
    agenda.iter().try_fold(env.clone(), |env, m| m.aplicada(&env))?;
    Ok(agenda)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mudanca(tick: u64, texto: &str) -> Mudanca {
        Mudanca { tick, regras: serde_json::from_str(texto).unwrap() }
    }

    #[test]
    fn muda_so_o_campo_pedido() {
        let env = EnvSettings::default();
        let nova = mudanca(10, r#"{"dc_phago": 3.0}"#).aplicada(&env).unwrap();
        assert_eq!(nova.dc_phago, 3.0);
        let volta = EnvSettings { dc_phago: env.dc_phago, ..nova };
        assert_eq!(serde_json::to_value(volta).unwrap(), serde_json::to_value(env.sanitized()).unwrap());
    }

    #[test]
    fn recusa_regra_errada_e_ordena() {
        let env = EnvSettings::default();
        assert!(conferida(vec![mudanca(1, r#"{"nao_existe": 1}"#)], &env).is_err());
        assert!(conferida(vec![mudanca(1, r#"{"dc_phago": "caro"}"#)], &env).is_err());
        let ordem = conferida(vec![mudanca(9, r#"{"dc_phago": 1}"#), mudanca(3, r#"{"dc_phago": 2}"#)], &env).unwrap();
        assert_eq!(ordem.iter().map(|m| m.tick).collect::<Vec<_>>(), [3, 9]);
    }
}
