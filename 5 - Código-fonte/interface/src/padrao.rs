//! Condições de abertura (V8.0.1).
//!
//! O programa abre com o mapa, as células, a biologia e a física que o Bruno
//! montou na run de 29/11 (gravação 2026-11-29T23-04-00Z, estado final, e
//! mapa "SETUP DREAM 2"). Os arquivos ficam em `src/padrao/` e entram no
//! executável, então valem para todas as versões seguintes.
//!
//! Campos que não existem no arquivo (parâmetros mais novos que a run) ficam
//! com o padrão de `EnvSettings::default()`.
//!
//! V14.1.0: a abertura traz as duas espécies e as regras em que elas
//! conviveram nos testes (fito farto, divisão mais cara). As da run de 29/11
//! sustentam poucos vegetais para um carnívoro. O mapa continua o mesmo.
//! Os números são os mesmos de `ESPECIES` em `ui/especies.js`.
//!
//! V13.0.0: um preset global da biblioteca pode ser marcado para a abertura
//! (ver `biblioteca.rs`); sem marcação, abre com este padrão de fábrica.

use new_gods_unlimited::environment::map::MapDefinition;
use serde_json::Value;

use crate::arquivos::PresetDeMapa;
use crate::engine::{EnvSettings, InitSettings};

const ABERTURA: &str = include_str!("padrao/abertura.json");
const MAPA: &str = include_str!("padrao/mapa.ngumapa");

/// Pasta de dados (para achar o preset global de abertura).
static PASTA_DADOS: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub fn definir_pasta_de_dados(base: std::path::PathBuf) {
    let _ = PASTA_DADOS.set(base);
}

fn fabrica_json() -> Option<Value> {
    serde_json::from_str(ABERTURA).ok()
}

/// V13.0.0: o padrão de fábrica (a run de 29/11), sem preset nenhum.
pub fn env_de_fabrica() -> EnvSettings {
    mesclar(EnvSettings::default(), fabrica_json().as_ref().and_then(|a| a.get("env"))).sanitized()
}

pub fn init_de_fabrica() -> InitSettings {
    mesclar(InitSettings::default(), fabrica_json().as_ref().and_then(|a| a.get("init")))
}

pub fn mapa_de_fabrica() -> MapDefinition {
    serde_json::from_str::<PresetDeMapa>(MAPA)
        .ok()
        .and_then(|preset| preset.mapa().ok())
        .unwrap_or_default()
}

/// O `EnvSettings` de fábrica em JSON, e as condições iniciais de fábrica.
pub fn fabrica_em_json() -> (serde_json::Map<String, Value>, Value) {
    let env = match serde_json::to_value(env_de_fabrica()) {
        Ok(Value::Object(m)) => m,
        _ => serde_json::Map::new(),
    };
    (env, serde_json::to_value(init_de_fabrica()).unwrap_or(Value::Null))
}

/// V13.0.0: a cadeia do preset global marcado para a abertura, se houver e se
/// der para ler. As marcações antigas (V9.1 a V12, em `Presets/`) não valem mais.
fn abertura() -> Option<crate::biblioteca::Resolvido> {
    let base = PASTA_DADOS.get()?;
    let nome = crate::biblioteca::abertura(base)?;
    let (env, init) = fabrica_em_json();
    crate::biblioteca::resolver(base, crate::biblioteca::GLOBAL, &nome, &env, &init).ok()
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
    let fabrica = env_de_fabrica();
    match abertura() {
        Some(r) => mesclar(fabrica, Some(&Value::Object(r.env))).sanitized(),
        None => fabrica,
    }
}

pub fn init() -> InitSettings {
    let fabrica = init_de_fabrica();
    match abertura().and_then(|r| r.init) {
        Some(init) => mesclar(fabrica.clone(), Some(&init)).com_as_especies(&fabrica),
        None => fabrica,
    }
}

pub fn mapa() -> MapDefinition {
    let mut mapa = mapa_de_fabrica();
    let (Some(r), Some(base)) = (abertura(), PASTA_DADOS.get()) else { return mapa };
    if let Some(paredes) = r.construcao.and_then(|a| crate::embutidos::ler_construcao(base, &a).ok()).and_then(|p| p.paredes().ok()) {
        let _ = mapa.set_wall_values(&paredes);
    }
    if let Some(malha) = r.sol.and_then(|a| crate::embutidos::ler_sol(base, &a).ok()).and_then(|p| p.malha().ok()) {
        let _ = mapa.set_sunlight_values(&malha);
    }
    mapa
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abertura_traz_as_duas_especies() {
        let env = env();
        assert_eq!(env.flow_preset, "Redemoinho");
        assert!((env.limit - 5_000.0).abs() < 0.5);
        assert!((env.min_repro - 600.0).abs() < 0.5);
        assert!((env.cannibal_upkeep - 0.15).abs() < 1e-4);
        assert!((env.cannibal_after - 1_000.0).abs() < 0.5);
        let init = init();
        assert_eq!(init.seed, "847291530");
        assert_eq!((init.cells, init.neural.as_str(), init.invasora.as_str()), (400, "vegetariano", "canibal"));
        assert!((init.invasora_fracao - 0.1).abs() < 1e-6);
        let mapa = mapa();
        assert!(mapa.wall_values().iter().any(|&v| v != 0));
    }

    #[test]
    fn preset_de_antes_das_especies_vira_a_mistura_de_fabrica() {
        let fabrica = init_de_fabrica();
        let antigo = InitSettings { neural: "baseline".into(), invasora: String::new(), cells: 50, ..fabrica.clone() };
        let novo = antigo.com_as_especies(&fabrica);
        assert_eq!((novo.cells, novo.neural.as_str(), novo.invasora.as_str()), (50, "vegetariano", "canibal"));
        let so_vegetal = InitSettings { invasora: String::new(), ..fabrica.clone() };
        assert_eq!(so_vegetal.clone().com_as_especies(&fabrica).invasora, "");
    }
}
