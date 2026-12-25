//! Biblioteca de presets (V13.0.0).
//!
//! Três níveis, cada um apontando pelo nome para o nível de baixo:
//!
//! ```text
//! simulacao (global)  → celulas, fito_biomassa, mundo        + condições iniciais
//! celulas             → reproducao, decisoes, corpo, genoma
//! fito_biomassa       → fito, membrana, biomassa
//! mundo               → corrente, sol, interacoes, construcao
//! ```
//!
//! Os presets locais guardam só as chaves do motor (`EnvSettings`) do seu
//! tipo. Sol e Construção continuam nos arquivos `.ngusol` e `.nguconst`
//! (pastas `Sol/` e `Construção/`); os outros ficam em
//! `4 - Dados/Biblioteca de presets/<tipo>/<nome>.ngupreset`.
//!
//! "Padrão de fábrica" existe em todo tipo e não é um arquivo: é a abertura
//! embutida no programa (`padrao/abertura.json`). Carregar um preset local
//! parte sempre do padrão de fábrica do tipo, então o resultado não depende do
//! que estava carregado antes.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::arquivos::{caminho_seguro, nome_de_arquivo};
use crate::embutidos;

pub const FABRICA: &str = "Padrão de fábrica";
pub const GLOBAL: &str = "simulacao";
pub const SOL: &str = "sol";
pub const CONSTRUCAO: &str = "construcao";
pub const EXTENSAO: &str = "ngupreset";

/// Tipos que guardam só parâmetros do motor.
pub const LOCAIS: [&str; 9] = [
    "reproducao", "decisoes", "corpo", "genoma", "fito", "membrana", "biomassa", "corrente", "interacoes",
];

/// Presets gerais e as partes de cada um.
pub const GERAIS: [(&str, &[&str]); 3] = [
    ("celulas", &["reproducao", "decisoes", "corpo", "genoma"]),
    ("fito_biomassa", &["fito", "membrana", "biomassa"]),
    ("mundo", &["corrente", SOL, "interacoes", CONSTRUCAO]),
];

pub const PARTES_DO_GLOBAL: [&str; 3] = ["celulas", "fito_biomassa", "mundo"];

/// A que tipo local pertence cada chave do motor. Pressão (`pressure_*`,
/// `stab_*`) fica fora da biblioteca, menos as Estações (`pressure_wave_*`),
/// que vão com o sol (V13.6.2).
pub fn tipo_da_chave(chave: &str) -> Option<&'static str> {
    Some(match chave {
        "min_repro" | "limit" | "dc_division" | "food_energy" | "cannibal_repro" => "reproducao",
        "mental" | "burn_intensity" | "burn_cost" => "decisoes",
        "mutators_on" => "genoma",
        "emission" | "lifetime" => "fito",
        _ if chave.starts_with("dc_") || chave == "prey_value" || chave.starts_with("cannibal_") => "decisoes",
        _ if chave.starts_with("move_") => "corpo",
        _ if chave.starts_with("phyto_") || chave.starts_with("red_") => "fito",
        _ if chave.starts_with("membrane_") => "membrana",
        _ if chave.starts_with("biomass_") => "biomassa",
        _ if chave.starts_with("flow_") => "corrente",
        _ if chave.starts_with("sun_") => SOL,
        // V13.6.2: as Estações são um modificador do sol e moram no preset dele.
        _ if chave.starts_with("pressure_wave") => SOL,
        _ if chave.starts_with("ac_") => "interacoes",
        _ => return None,
    })
}

pub fn partes_de(tipo: &str) -> &'static [&'static str] {
    if tipo == GLOBAL {
        return &PARTES_DO_GLOBAL;
    }
    GERAIS.iter().find(|(nome, _)| *nome == tipo).map(|(_, partes)| *partes).unwrap_or(&[])
}

pub fn tipo_valido(tipo: &str) -> bool {
    tipo == GLOBAL || tipo == SOL || tipo == CONSTRUCAO || LOCAIS.contains(&tipo) || GERAIS.iter().any(|(g, _)| *g == tipo)
}

fn invalido(texto: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, texto.to_owned())
}

/// Um preset de parâmetros, geral ou global.
#[derive(Clone, Serialize, Deserialize)]
pub struct Preset {
    pub formato: u32,
    pub tipo: String,
    pub nome: String,
    /// "meu" ou "petri" (o de fábrica não é arquivo).
    #[serde(default = "meu")]
    pub origem: String,
    /// Locais: só as chaves do tipo.
    #[serde(default)]
    pub env: Map<String, Value>,
    /// Gerais e global: tipo da parte → nome do preset.
    #[serde(default)]
    pub partes: BTreeMap<String, String>,
    /// Só o global: condições iniciais.
    #[serde(default)]
    pub init: Option<Value>,
    /// Preset por diferença (Placa de Petri): parte deste preset do mesmo
    /// tipo e troca só as chaves de `env`.
    #[serde(default)]
    pub base: Option<String>,
}

fn meu() -> String {
    "meu".to_owned()
}

pub fn pasta(base: &Path) -> PathBuf {
    base.join("Biblioteca de presets")
}

/// Pasta e extensão dos arquivos de um tipo.
fn lugar(base: &Path, tipo: &str) -> (PathBuf, &'static str) {
    match tipo {
        SOL => (embutidos::pasta_sol(base), embutidos::EXTENSAO_SOL),
        CONSTRUCAO => (embutidos::pasta_construcao(base), embutidos::EXTENSAO_CONSTRUCAO),
        _ => (pasta(base).join(tipo), EXTENSAO),
    }
}

pub fn arquivo_de(tipo: &str, nome: &str) -> String {
    let (_, extensao) = lugar(Path::new(""), tipo);
    format!("{}.{extensao}", nome_de_arquivo(nome))
}

fn caminho(base: &Path, tipo: &str, nome: &str) -> io::Result<PathBuf> {
    let (pasta, _) = lugar(base, tipo);
    caminho_seguro(&pasta, &arquivo_de(tipo, nome))
}

/// Nomes de fábrica de Sol e Construção (arquivos gerados pelo programa).
pub fn de_fabrica(tipo: &str, nome: &str) -> bool {
    nome == FABRICA || embutidos::nomes_embutidos(tipo).iter().any(|n| n == nome)
}

/// Só as chaves do tipo, tiradas de um objeto com o `EnvSettings` inteiro.
pub fn filtrar(env: &Map<String, Value>, tipo: &str) -> Map<String, Value> {
    env.iter().filter(|(chave, _)| tipo_da_chave(chave) == Some(tipo)).map(|(c, v)| (c.clone(), v.clone())).collect()
}

pub fn ler(base: &Path, tipo: &str, nome: &str) -> io::Result<Preset> {
    let texto = fs::read_to_string(caminho(base, tipo, nome)?)?;
    serde_json::from_str(&texto).map_err(io::Error::other)
}

/// O preset de fábrica de um tipo de parâmetros, geral ou global.
pub fn fabrica(tipo: &str, env: &Map<String, Value>, init: &Value) -> Preset {
    Preset {
        formato: 2,
        tipo: tipo.to_owned(),
        nome: FABRICA.to_owned(),
        origem: "fabrica".to_owned(),
        env: if LOCAIS.contains(&tipo) || tipo == SOL { filtrar(env, tipo) } else { Map::new() },
        partes: partes_de(tipo).iter().map(|p| ((*p).to_owned(), FABRICA.to_owned())).collect(),
        init: (tipo == GLOBAL).then(|| init.clone()),
        base: None,
    }
}

/// Salva um preset de parâmetros, geral ou global. Devolve o nome do arquivo.
pub fn salvar(base: &Path, mut preset: Preset) -> io::Result<String> {
    if !tipo_valido(&preset.tipo) || preset.tipo == SOL || preset.tipo == CONSTRUCAO {
        return Err(invalido("tipo de preset desconhecido"));
    }
    preset.nome = preset.nome.trim().to_owned();
    if preset.nome.is_empty() || preset.nome == FABRICA {
        return Err(invalido("escolha outro nome (o padrão de fábrica não pode ser substituído)"));
    }
    preset.formato = 2;
    if LOCAIS.contains(&preset.tipo.as_str()) {
        preset.env = filtrar(&preset.env, &preset.tipo);
        preset.partes.clear();
        preset.init = None;
    } else {
        preset.env.clear();
        let validas = partes_de(&preset.tipo);
        preset.partes.retain(|parte, _| validas.contains(&parte.as_str()));
        if preset.tipo != GLOBAL {
            preset.init = None;
        }
    }
    let (pasta, _) = lugar(base, &preset.tipo);
    fs::create_dir_all(&pasta)?;
    let arquivo = arquivo_de(&preset.tipo, &preset.nome);
    let texto = serde_json::to_string_pretty(&preset).map_err(io::Error::other)?;
    fs::write(caminho_seguro(&pasta, &arquivo)?, texto)?;
    Ok(arquivo)
}

pub fn apagar(base: &Path, tipo: &str, nome: &str) -> io::Result<()> {
    if !tipo_valido(tipo) || de_fabrica(tipo, nome) {
        return Err(invalido("preset de fábrica não pode ser apagado"));
    }
    fs::remove_file(caminho(base, tipo, nome)?)?;
    if tipo == GLOBAL && abertura(base).as_deref() == Some(nome) {
        marcar_abertura(base, None)?;
    }
    Ok(())
}

/// Copia (ou renomeia) um arquivo trocando o campo `nome`.
fn copiar(base: &Path, tipo: &str, nome: &str, novo: &str, mover: bool) -> io::Result<()> {
    let novo = novo.trim();
    if !tipo_valido(tipo) || novo.is_empty() || novo == FABRICA || de_fabrica(tipo, novo) {
        return Err(invalido("escolha outro nome"));
    }
    if mover && de_fabrica(tipo, nome) {
        return Err(invalido("preset de fábrica não pode ser renomeado"));
    }
    let destino = caminho(base, tipo, novo)?;
    if destino.exists() {
        return Err(invalido("já existe um preset com esse nome"));
    }
    let mut valor: Value = serde_json::from_str(&fs::read_to_string(caminho(base, tipo, nome)?)?).map_err(io::Error::other)?;
    valor["nome"] = Value::String(novo.to_owned());
    if !mover && valor.get("origem").is_some() {
        valor["origem"] = Value::String("meu".to_owned());
    }
    fs::write(&destino, serde_json::to_string_pretty(&valor).map_err(io::Error::other)?)?;
    if mover {
        fs::remove_file(caminho(base, tipo, nome)?)?;
        atualizar_referencias(base, tipo, nome, novo);
        if tipo == GLOBAL && abertura(base).as_deref() == Some(nome) {
            marcar_abertura(base, Some(novo))?;
        }
    }
    Ok(())
}

pub fn duplicar(base: &Path, tipo: &str, nome: &str, novo: &str) -> io::Result<()> {
    copiar(base, tipo, nome, novo, false)
}

pub fn renomear(base: &Path, tipo: &str, nome: &str, novo: &str) -> io::Result<()> {
    copiar(base, tipo, nome, novo, true)
}

/// Quem apontava para `nome` passa a apontar para `novo`.
fn atualizar_referencias(base: &Path, tipo: &str, nome: &str, novo: &str) {
    let donos: Vec<&str> = GERAIS.iter().map(|(g, _)| *g).chain(std::iter::once(GLOBAL)).collect();
    for dono in donos {
        if !partes_de(dono).contains(&tipo) {
            continue;
        }
        let (pasta_dono, _) = lugar(base, dono);
        let Ok(entradas) = fs::read_dir(&pasta_dono) else { continue };
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            let Ok(texto) = fs::read_to_string(&caminho) else { continue };
            let Ok(mut preset) = serde_json::from_str::<Preset>(&texto) else { continue };
            if preset.partes.get(tipo).map(String::as_str) == Some(nome) {
                preset.partes.insert(tipo.to_owned(), novo.to_owned());
                if let Ok(texto) = serde_json::to_string_pretty(&preset) {
                    let _ = fs::write(&caminho, texto);
                }
            }
        }
    }
}

fn arquivo_de_abertura(base: &Path) -> PathBuf {
    pasta(base).join("abertura.txt")
}

/// Nome do preset global com que o programa abre.
pub fn abertura(base: &Path) -> Option<String> {
    let nome = fs::read_to_string(arquivo_de_abertura(base)).ok()?.trim().to_owned();
    (!nome.is_empty()).then_some(nome)
}

pub fn marcar_abertura(base: &Path, nome: Option<&str>) -> io::Result<()> {
    match nome {
        Some(nome) => {
            fs::create_dir_all(pasta(base))?;
            fs::write(arquivo_de_abertura(base), nome)
        }
        None => match fs::remove_file(arquivo_de_abertura(base)) {
            Err(erro) if erro.kind() != io::ErrorKind::NotFound => Err(erro),
            _ => Ok(()),
        },
    }
}

/// O que carregar um preset (com toda a cadeia abaixo dele) faz.
#[derive(Default)]
pub struct Resolvido {
    /// Chaves do motor de todos os tipos locais da cadeia.
    pub env: Map<String, Value>,
    pub init: Option<Value>,
    /// Arquivo `.ngusol` e `.nguconst` a aplicar no mapa.
    pub sol: Option<String>,
    pub construcao: Option<String>,
}

/// Resolve a cadeia a partir de `tipo`/`nome`. `fabrica_env` é o
/// `EnvSettings` de fábrica inteiro, em JSON.
pub fn resolver(base: &Path, tipo: &str, nome: &str, fabrica_env: &Map<String, Value>, fabrica_init: &Value) -> io::Result<Resolvido> {
    let mut saida = Resolvido::default();
    resolver_em(base, tipo, nome, fabrica_env, fabrica_init, &mut saida, 0)?;
    Ok(saida)
}

fn resolver_em(
    base: &Path,
    tipo: &str,
    nome: &str,
    fabrica_env: &Map<String, Value>,
    fabrica_init: &Value,
    saida: &mut Resolvido,
    profundidade: u32,
) -> io::Result<()> {
    if profundidade > 4 || !tipo_valido(tipo) {
        return Err(invalido("preset inválido"));
    }
    match tipo {
        SOL => {
            let arquivo = arquivo_de(SOL, nome);
            let preset = embutidos::ler_sol(base, &arquivo)?;
            saida.env.insert("sun_intensity".into(), serde_json::json!(preset.sun_intensity));
            saida.env.insert("sun_basal".into(), serde_json::json!(preset.sun_basal));
            saida.env.insert("sun_threshold".into(), serde_json::json!(preset.sun_threshold));
            saida.sol = Some(arquivo);
        }
        CONSTRUCAO => {
            let arquivo = arquivo_de(CONSTRUCAO, nome);
            embutidos::ler_construcao(base, &arquivo)?;
            saida.construcao = Some(arquivo);
        }
        _ if LOCAIS.contains(&tipo) => {
            // Parte do padrão de fábrica do tipo; um preset com `base` parte da base.
            let mut env = filtrar(fabrica_env, tipo);
            let mut cadeia = Vec::new();
            let mut atual = nome.to_owned();
            while atual != FABRICA && cadeia.len() < 8 {
                let preset = ler(base, tipo, &atual)?;
                let proximo = preset.base.clone();
                cadeia.push(preset);
                match proximo {
                    Some(b) if !b.is_empty() => atual = b,
                    _ => break,
                }
            }
            for preset in cadeia.iter().rev() {
                for (chave, valor) in filtrar(&preset.env, tipo) {
                    env.insert(chave, valor);
                }
            }
            saida.env.extend(env);
        }
        _ => {
            let preset = if nome == FABRICA { fabrica(tipo, fabrica_env, fabrica_init) } else { ler(base, tipo, nome)? };
            for parte in partes_de(tipo) {
                let nome_parte = preset.partes.get(*parte).cloned().unwrap_or_else(|| FABRICA.to_owned());
                resolver_em(base, parte, &nome_parte, fabrica_env, fabrica_init, saida, profundidade + 1)?;
            }
            if tipo == GLOBAL {
                saida.init = Some(preset.init.clone().unwrap_or_else(|| fabrica_init.clone()));
            }
        }
    }
    Ok(())
}

/// Um item da lista que a interface mostra.
#[derive(Clone, Serialize)]
pub struct Item {
    pub nome: String,
    pub origem: String,
    pub modified: u64,
    pub env: Map<String, Value>,
    pub partes: BTreeMap<String, String>,
    pub init: Option<Value>,
    pub base: Option<String>,
}

#[derive(Clone, Default, Serialize)]
pub struct Biblioteca {
    pub pasta: String,
    pub abertura: Option<String>,
    /// `EnvSettings` de fábrica inteiro e as condições iniciais de fábrica.
    pub fabrica: Map<String, Value>,
    pub fabrica_init: Value,
    pub tipos: BTreeMap<String, Vec<Item>>,
}

fn modificado(caminho: &Path) -> u64 {
    fs::metadata(caminho)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn arquivos_da_pasta(pasta: &Path, extensao: &str) -> Vec<PathBuf> {
    let Ok(entradas) = fs::read_dir(pasta) else { return Vec::new() };
    entradas
        .flatten()
        .map(|e| e.path())
        .filter(|c| c.extension().and_then(|e| e.to_str()) == Some(extensao))
        .collect()
}

pub fn listar(base: &Path, fabrica_env: &Map<String, Value>, fabrica_init: &Value) -> Biblioteca {
    let mut tipos = BTreeMap::new();
    let todos: Vec<&str> = LOCAIS
        .iter()
        .copied()
        .chain([SOL, CONSTRUCAO])
        .chain(GERAIS.iter().map(|(g, _)| *g))
        .chain(std::iter::once(GLOBAL))
        .collect();
    for tipo in todos {
        let mut itens = Vec::new();
        match tipo {
            SOL | CONSTRUCAO => {
                let (pasta_tipo, extensao) = lugar(base, tipo);
                for caminho in arquivos_da_pasta(&pasta_tipo, extensao) {
                    let Some(nome) = caminho.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else { continue };
                    let mut env = Map::new();
                    if tipo == SOL {
                        if let Ok(texto) = fs::read_to_string(&caminho) {
                            if let Ok(valor) = serde_json::from_str::<Value>(&texto) {
                                for chave in ["sun_intensity", "sun_basal", "sun_threshold"] {
                                    if let Some(v) = valor.get(chave) {
                                        env.insert(chave.to_owned(), v.clone());
                                    }
                                }
                            }
                        }
                    }
                    itens.push(Item {
                        origem: if de_fabrica(tipo, &nome) { "fabrica" } else { "meu" }.to_owned(),
                        modified: modificado(&caminho),
                        nome,
                        env,
                        partes: BTreeMap::new(),
                        init: None,
                        base: None,
                    });
                }
            }
            _ => {
                let f = fabrica(tipo, fabrica_env, fabrica_init);
                itens.push(Item { nome: f.nome, origem: f.origem, modified: 0, env: f.env, partes: f.partes, init: f.init, base: None });
                let (pasta_tipo, extensao) = lugar(base, tipo);
                for caminho in arquivos_da_pasta(&pasta_tipo, extensao) {
                    let Ok(texto) = fs::read_to_string(&caminho) else { continue };
                    let Ok(preset) = serde_json::from_str::<Preset>(&texto) else { continue };
                    if preset.nome == FABRICA {
                        continue;
                    }
                    itens.push(Item {
                        modified: modificado(&caminho),
                        nome: preset.nome,
                        origem: preset.origem,
                        env: preset.env,
                        partes: preset.partes,
                        init: preset.init,
                        base: preset.base,
                    });
                }
            }
        }
        // Fábrica primeiro, depois os mais novos.
        itens.sort_by(|a, b| (a.nome != FABRICA).cmp(&(b.nome != FABRICA)).then(b.modified.cmp(&a.modified)));
        tipos.insert(tipo.to_owned(), itens);
    }
    Biblioteca {
        pasta: pasta(base).display().to_string(),
        abertura: abertura(base),
        fabrica: fabrica_env.clone(),
        fabrica_init: fabrica_init.clone(),
        tipos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta = std::env::temp_dir().join(format!("ngu-biblioteca-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    fn fabrica_env() -> Map<String, Value> {
        match serde_json::to_value(crate::padrao::env_de_fabrica()).unwrap() {
            Value::Object(m) => m,
            _ => unreachable!(),
        }
    }

    #[test]
    fn toda_chave_do_motor_tem_tipo_menos_pressao() {
        for chave in fabrica_env().keys() {
            let pressao = (chave.starts_with("pressure_") && !chave.starts_with("pressure_wave")) || chave.starts_with("stab_");
            assert_eq!(tipo_da_chave(chave).is_none(), pressao, "{chave}");
        }
    }

    #[test]
    fn local_parte_da_fabrica_e_cadeia_resolve() {
        let base = pasta_temporaria("cadeia");
        embutidos::garantir_embutidos(&base);
        let fab = fabrica_env();
        let init = serde_json::to_value(crate::padrao::init_de_fabrica()).unwrap();
        let mut env = Map::new();
        env.insert("dc_fatigue".into(), serde_json::json!(2.5));
        env.insert("min_repro".into(), serde_json::json!(1.0)); // de outro tipo: sai
        salvar(&base, Preset { formato: 2, tipo: "decisoes".into(), nome: "A1".into(), origem: "meu".into(), env, partes: BTreeMap::new(), init: None, base: None }).unwrap();
        let mut partes = BTreeMap::new();
        partes.insert("decisoes".to_owned(), "A1".to_owned());
        salvar(&base, Preset { formato: 2, tipo: "celulas".into(), nome: "Geral".into(), origem: "meu".into(), env: Map::new(), partes, init: None, base: None }).unwrap();
        let mut partes = BTreeMap::new();
        partes.insert("celulas".to_owned(), "Geral".to_owned());
        salvar(&base, Preset { formato: 2, tipo: GLOBAL.into(), nome: "Tudo".into(), origem: "meu".into(), env: Map::new(), partes, init: None, base: None }).unwrap();

        let r = resolver(&base, GLOBAL, "Tudo", &fab, &init).unwrap();
        assert_eq!(r.env["dc_fatigue"], serde_json::json!(2.5));
        assert_eq!(r.env["min_repro"], fab["min_repro"]);
        assert_eq!(r.env["membrane_max"], fab["membrane_max"]);
        assert!(r.sol.is_some() && r.construcao.is_some());
        assert_eq!(r.init, Some(init.clone()));

        renomear(&base, "decisoes", "A1", "A2").unwrap();
        assert_eq!(ler(&base, "celulas", "Geral").unwrap().partes["decisoes"], "A2");
        marcar_abertura(&base, Some("Tudo")).unwrap();
        renomear(&base, GLOBAL, "Tudo", "Tudo 2").unwrap();
        assert_eq!(abertura(&base).as_deref(), Some("Tudo 2"));
        assert!(apagar(&base, "decisoes", FABRICA).is_err());
        let lista = listar(&base, &fab, &init);
        assert_eq!(lista.tipos["decisoes"][0].nome, FABRICA);
        assert_eq!(lista.tipos["decisoes"].len(), 2);
        let _ = fs::remove_dir_all(&base);
    }
}
