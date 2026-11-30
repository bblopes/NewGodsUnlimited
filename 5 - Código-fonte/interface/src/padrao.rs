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

/// V9.1.0: pasta de dados (para achar o preset "abrir com este").
static PASTA_DADOS: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub fn definir_pasta_de_dados(base: std::path::PathBuf) {
    let _ = PASTA_DADOS.set(base);
}

/// V9.1.0: o preset global marcado como "abrir com este", se houver e se
/// puder ser lido.
fn preset_marcado() -> Option<crate::arquivos::PresetDeParametros> {
    let base = PASTA_DADOS.get()?;
    let arquivo = crate::arquivos::preset_de_abertura(base)?;
    crate::arquivos::ler_preset_de_parametros(base, crate::arquivos::SECAO_GLOBAL, &arquivo).ok()
}

fn abertura() -> Option<Value> {
    let mut base: Value = match preset_marcado() {
        Some(preset) => serde_json::json!({ "env": preset.env, "init": preset.init }),
        None => serde_json::from_str(ABERTURA).ok()?,
    };
    // V9.4.0: o "Padrão de abertura" de cada seção vence o global.
    if let Some(pasta) = PASTA_DADOS.get() {
        for secao in crate::arquivos::SECOES_DE_PRESET {
            let Some(arquivo) = crate::arquivos::preset_de_abertura_da_secao(pasta, secao) else { continue };
            let Ok(preset) = crate::arquivos::ler_preset_de_parametros(pasta, secao, &arquivo) else { continue };
            let Some(origem) = preset.env.as_object() else { continue };
            if !base.get("env").map_or(false, Value::is_object) {
                base["env"] = serde_json::json!({});
            }
            if let Some(destino) = base.get_mut("env").and_then(Value::as_object_mut) {
                for (chave, valor) in origem {
                    destino.insert(chave.clone(), valor.clone());
                }
            }
        }
    }
    Some(base)
}

/// Sobrepõe os campos de `parcial` aos do padrão do código.
pub fn mesclar<T: serde::Serialize + serde::de::DeserializeOwned>(base: T, parcial: Option<&Value>) -> T {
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
    if let Some(mapa) = preset_marcado().and_then(|preset| preset.mapa).and_then(|mapa| mapa.mapa().ok()) {
        return mapa;
    }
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
