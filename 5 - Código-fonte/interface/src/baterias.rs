//! V13.4.0: baterias da Placa de Petri guardadas no disco.
//!
//! ```text
//! 4 - Dados/Laboratorio/
//!   Baterias/BAT-0001.json     uma bateria por arquivo, nomeada pelo id
//!   Execucoes/<data>-<nome>/   um log por experimento encerrado
//! ```
//!
//! O id é sequencial e não depende do nome: a próxima bateria, de quem quer
//! que seja (você ou o Claude), pega o maior número da pasta + 1. A bateria
//! do Claude não pode ser sobrescrita pelo programa: para mudar, salva-se uma
//! variação, que ganha id novo e origem "usuario".

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

use new_gods_unlimited::laboratorio::bateria::{id_de, numero_do_id, Bateria, ORIGEM_CLAUDE, ORIGEM_USUARIO};
use new_gods_unlimited::laboratorio::registro::{agora_unix_ms, carimbo_utc};

pub fn pasta_baterias(base: &Path) -> PathBuf {
    base.join("Baterias")
}

pub fn pasta_execucoes(base: &Path) -> PathBuf {
    base.join("Execucoes")
}

/// Uma execução encerrada (resumo do manifesto do log).
#[derive(Clone, Debug, Default, Serialize)]
pub struct ExecucaoListada {
    pub pasta: String,
    pub bateria_id: String,
    pub inicio: String,
    pub ticks: u64,
    pub encerrado_por: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ListaDeBaterias {
    pub pasta: String,
    pub baterias: Vec<Bateria>,
    pub execucoes: Vec<ExecucaoListada>,
    /// Arquivos que não deu para ler (nome e motivo).
    pub erros: Vec<String>,
}

pub fn listar(base: &Path) -> ListaDeBaterias {
    let pasta = pasta_baterias(base);
    let mut lista = ListaDeBaterias { pasta: pasta.display().to_string(), ..Default::default() };
    if let Ok(entradas) = fs::read_dir(&pasta) {
        for e in entradas.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            match fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| Bateria::ler(&t)) {
                Ok(mut b) => {
                    if b.id.is_empty() {
                        b.id = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned();
                    }
                    lista.baterias.push(b);
                }
                Err(err) => lista.erros.push(format!("{}: {err}", p.display())),
            }
        }
    }
    lista.baterias.sort_by_key(|b| (numero_do_id(&b.id).unwrap_or(u32::MAX), b.nome.clone()));
    if let Ok(entradas) = fs::read_dir(pasta_execucoes(base)) {
        for e in entradas.flatten() {
            let Ok(texto) = fs::read_to_string(e.path().join("manifesto.json")) else { continue };
            let Ok(m) = serde_json::from_str::<serde_json::Value>(&texto) else { continue };
            lista.execucoes.push(ExecucaoListada {
                pasta: e.path().display().to_string(),
                bateria_id: m["bateria_id"].as_str().unwrap_or_default().to_owned(),
                inicio: m["inicio"].as_str().unwrap_or_default().to_owned(),
                ticks: m["ticks"].as_u64().unwrap_or(0),
                encerrado_por: m["encerrado_por"].as_str().unwrap_or_default().to_owned(),
            });
        }
    }
    lista.execucoes.sort_by(|a, b| b.inicio.cmp(&a.inicio));
    lista
}

/// Arquivo que guarda o maior número já usado, para um id apagado nunca
/// voltar (os logs citam a bateria pelo id).
const CONTADOR: &str = "ultimo-id.txt";

fn proximo_id(base: &Path) -> String {
    let pasta = pasta_baterias(base);
    let na_pasta = fs::read_dir(&pasta)
        .map(|it| {
            it.flatten()
                .filter_map(|e| e.path().file_stem().and_then(|s| s.to_str()).and_then(numero_do_id))
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    let no_contador = fs::read_to_string(pasta.join(CONTADOR))
        .ok()
        .and_then(|t| t.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let n = na_pasta.max(no_contador) + 1;
    let _ = fs::write(pasta.join(CONTADOR), n.to_string());
    id_de(n)
}

fn caminho(base: &Path, id: &str) -> PathBuf {
    pasta_baterias(base).join(format!("{id}.json"))
}

/// Salva a bateria. `nova`: ganha um id novo (bateria nova ou variação).
/// Sem `nova`, sobrescreve a do mesmo id, exceto se ela for do Claude.
pub fn salvar(base: &Path, mut b: Bateria, nova: bool) -> Result<Bateria, String> {
    fs::create_dir_all(pasta_baterias(base)).map_err(|e| e.to_string())?;
    let agora = carimbo_utc(agora_unix_ms());
    if nova || b.id.is_empty() {
        b.id = proximo_id(base);
        b.origem = ORIGEM_USUARIO.into();
        b.criada = agora.clone();
    } else if let Ok(t) = fs::read_to_string(caminho(base, &b.id)) {
        if Bateria::ler(&t).map(|x| x.origem == ORIGEM_CLAUDE).unwrap_or(false) {
            return Err("bateria do Claude: salve como variação".into());
        }
        b.origem = ORIGEM_USUARIO.into();
    }
    b.modificada = agora;
    if b.nome.trim().is_empty() {
        b.nome = b.id.clone();
    }
    let destino = caminho(base, &b.id);
    if nova && destino.exists() {
        return Err(format!("já existe {}", destino.display()));
    }
    fs::write(&destino, b.texto()).map_err(|e| e.to_string())?;
    Ok(b)
}

pub fn apagar(base: &Path, id: &str) -> io::Result<()> {
    fs::remove_file(caminho(base, id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use new_gods_unlimited::laboratorio::bateria::exemplo;

    fn pasta(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("ngu-bat-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        p
    }

    #[test]
    fn ids_sobem_e_variacao_ganha_id_novo() {
        let base = pasta("ids");
        let a = salvar(&base, exemplo(), true).unwrap();
        assert_eq!(a.id, "BAT-0001");
        let mut v = a.clone();
        v.deriva_de = Some(a.id.clone());
        let v = salvar(&base, v, true).unwrap();
        assert_eq!(v.id, "BAT-0002");
        let l = listar(&base);
        assert_eq!(l.baterias.len(), 2);
        assert_eq!(l.baterias[1].deriva_de.as_deref(), Some("BAT-0001"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn bateria_do_claude_nao_e_sobrescrita() {
        let base = pasta("claude");
        fs::create_dir_all(pasta_baterias(&base)).unwrap();
        let mut b = exemplo();
        b.id = "BAT-0005".into();
        b.origem = ORIGEM_CLAUDE.into();
        fs::write(caminho(&base, "BAT-0005"), b.texto()).unwrap();
        assert!(salvar(&base, b.clone(), false).is_err());
        let v = salvar(&base, b, true).unwrap();
        assert_eq!(v.id, "BAT-0006");
        assert_eq!(v.origem, ORIGEM_USUARIO);
        // Apagar a última não devolve o número dela.
        apagar(&base, "BAT-0006").unwrap();
        let w = salvar(&base, exemplo(), true).unwrap();
        assert_eq!(w.id, "BAT-0007");
        let _ = fs::remove_dir_all(&base);
    }
}
