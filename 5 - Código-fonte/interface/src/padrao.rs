//! Condições de abertura (V8.0.1).
//!
//! O programa abre com o mapa, as células, a biologia e a física que o Bruno
//! montou na run de 29/11 (gravação 2026-11-29T23-04-00Z, estado final, e
//! mapa "SETUP DREAM 2"). Os arquivos ficam em `src/padrao/` e entram no
//! executável, então valem para todas as versões seguintes.
//!
//! Campos que não existem no arquivo (parâmetros mais novos que a run) ficam
//! com o padrão de `EnvSettings::default()`.

use new_gods_unlimited::environment::map::MapDefinition;
use serde_json::Value;

use crate::arquivos::PresetDeMapa;
use crate::engine::{EnvSettings, InitSettings};

const ABERTURA: &str = include_str!("padrao/abertura.json");
const MAPA: &str = include_str!("padrao/mapa.ngumapa");

fn abertura() -> Option<Value> {
    serde_json::from_str(ABERTURA).ok()
}

/// Sobrepõe os campos de `parcial` aos do padrão do código.
fn mesclar<T: serde::Serialize + serde::de::DeserializeOwned>(base: T, parcial: Option<&Value>) -> T {
    let Some(Value::Object(campos)) = parcial else {
        return base;
    };
    let Ok(Value::Object(mut alvo)) = serde_json::to_value(&base) else {
        return base;
    };
    for (chave, valor) in campos {
        if alvo.contains_key(chave) {
            alvo.insert(chave.clone(), valor.clone());
        }
    }
    serde_json::from_value(Value::Object(alvo)).unwrap_or(base)
}

pub fn env() -> EnvSettings {
    mesclar(EnvSettings::default(), abertura().as_ref().and_then(|a| a.get("env"))).sanitized()
}

pub fn init() -> InitSettings {
    mesclar(InitSettings::default(), abertura().as_ref().and_then(|a| a.get("init")))
}

pub fn mapa() -> MapDefinition {
    serde_json::from_str::<PresetDeMapa>(MAPA)
        .ok()
        .and_then(|preset| preset.mapa().ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abertura_usa_a_run_de_29_11() {
        let env = env();
        assert_eq!(env.flow_preset, "Redemoinho");
        assert!((env.limit - 20_000.0).abs() < 0.5);
        assert!((env.min_repro - 800.0).abs() < 0.5);
        assert!((env.sun_basal - 0.1).abs() < 1e-4);
        let init = init();
        assert_eq!(init.seed, "847291530");
        assert_eq!(init.cells, 20);
        let mapa = mapa();
        assert!(mapa.wall_values().iter().any(|&v| v != 0));
    }
}
