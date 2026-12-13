//! V13.5.0: Claude no controle. A fila de roteiros do Claude no disco.
//!
//! ```text
//! 4 - Dados/Laboratorio/Fila/
//!   R-0001.json            um roteiro por arquivo (o Claude grava)
//!   falas.jsonl            falas soltas do Claude durante um roteiro
//!   estado/R-0001.json     como está cada roteiro (o programa grava)
//!   estado/R-0001.lock     quem pegou o roteiro (só um .exe aberto pega)
//! ```
//!
//! O programa não abre porta de rede: ele só lê e grava arquivos desta pasta.
//! Os passos do roteiro são interpretados pela interface (ui/controle.js),
//! que usa os mesmos caminhos dos botões para a pessoa ver tudo acontecendo.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use new_gods_unlimited::laboratorio::registro::{agora_unix_ms, carimbo_utc};

pub const FORMATO_DO_ROTEIRO: u32 = 1;

pub fn pasta_fila(laboratorio: &Path) -> PathBuf {
    laboratorio.join("Fila")
}

fn pasta_estado(fila: &Path) -> PathBuf {
    fila.join("estado")
}

/// Um roteiro como o Claude escreve. Os passos ficam em JSON livre e quem
/// os entende é a interface; aqui só se confere o básico.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Roteiro {
    #[serde(default)]
    pub formato: u32,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub titulo: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub passos: Vec<serde_json::Value>,
    /// Preenchido na leitura: nome do arquivo na pasta.
    #[serde(default)]
    pub arquivo: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct EstadoDoRoteiro {
    /// pendente, rodando, assumido, feito, recusado, cancelado, erro.
    pub estado: String,
    #[serde(default)]
    pub passo: usize,
    #[serde(default)]
    pub total: usize,
    #[serde(default)]
    pub tick: u64,
    #[serde(default)]
    pub mensagem: String,
    #[serde(default)]
    pub log: String,
    #[serde(default)]
    pub instancia: u32,
    #[serde(default)]
    pub atualizado: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fala {
    #[serde(default)]
    pub roteiro: String,
    pub texto: String,
    #[serde(default)]
    pub quando: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct LeituraDaFila {
    pub pasta: String,
    pub instancia: u32,
    pub roteiros: Vec<Roteiro>,
    pub estados: BTreeMap<String, EstadoDoRoteiro>,
    /// Quantas linhas `falas.jsonl` tem no total e as últimas 50.
    pub falas_total: usize,
    pub falas: Vec<Fala>,
    pub erros: Vec<String>,
}

pub fn instancia() -> u32 {
    std::process::id()
}

fn id_valido(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub fn ler_roteiro(texto: &str) -> Result<Roteiro, String> {
    let r: Roteiro = serde_json::from_str(texto).map_err(|e| e.to_string())?;
    if r.formato > FORMATO_DO_ROTEIRO {
        return Err(format!("formato {} é mais novo que este programa ({FORMATO_DO_ROTEIRO})", r.formato));
    }
    if r.passos.is_empty() {
        return Err("roteiro sem passos".into());
    }
    if r.passos.iter().any(|p| p.get("tipo").and_then(|t| t.as_str()).is_none()) {
        return Err("todo passo precisa de \"tipo\"".into());
    }
    Ok(r)
}

/// Lê a fila inteira (roteiros, estados e falas). Pasta ausente = fila vazia.
pub fn ler(fila: &Path) -> LeituraDaFila {
    let mut out = LeituraDaFila { pasta: fila.display().to_string(), instancia: instancia(), ..Default::default() };
    if let Ok(entradas) = fs::read_dir(fila) {
        for e in entradas.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let arquivo = p.file_name().and_then(|s| s.to_str()).unwrap_or_default().to_owned();
            match fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| ler_roteiro(&t)) {
                Ok(mut r) => {
                    if r.id.is_empty() {
                        r.id = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned();
                    }
                    if !id_valido(&r.id) {
                        out.erros.push(format!("{arquivo}: id inválido (use letras, números, - e _)"));
                        continue;
                    }
                    r.arquivo = arquivo;
                    out.roteiros.push(r);
                }
                Err(err) => out.erros.push(format!("{arquivo}: {err}")),
            }
        }
    }
    out.roteiros.sort_by(|a, b| a.arquivo.cmp(&b.arquivo));
    if let Ok(entradas) = fs::read_dir(pasta_estado(fila)) {
        for e in entradas.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let Some(id) = p.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else { continue };
            if let Ok(est) = fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<EstadoDoRoteiro>(&t).map_err(|e| e.to_string())) {
                out.estados.insert(id, est);
            }
        }
    }
    if let Ok(texto) = fs::read_to_string(fila.join("falas.jsonl")) {
        let linhas: Vec<&str> = texto.lines().filter(|l| !l.trim().is_empty()).collect();
        out.falas_total = linhas.len();
        out.falas = linhas[linhas.len().saturating_sub(50)..]
            .iter()
            .filter_map(|l| serde_json::from_str::<Fala>(l).ok())
            .collect();
    }
    out
}

/// Pega o roteiro para esta instância. Devolve `false` se outro .exe aberto
/// já pegou (o arquivo de trava existe e não é desta instância).
pub fn reservar(fila: &Path, id: &str) -> io::Result<bool> {
    if !id_valido(id) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "id inválido"));
    }
    let pasta = pasta_estado(fila);
    fs::create_dir_all(&pasta)?;
    let trava = pasta.join(format!("{id}.lock"));
    match fs::OpenOptions::new().write(true).create_new(true).open(&trava) {
        Ok(mut f) => {
            write!(f, "{}", instancia())?;
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let dono = fs::read_to_string(&trava).unwrap_or_default();
            Ok(dono.trim() == instancia().to_string())
        }
        Err(e) => Err(e),
    }
}

/// Grava o estado do roteiro (arquivo temporário + renomear, para o Claude
/// nunca ler um JSON pela metade).
pub fn gravar_estado(fila: &Path, id: &str, mut estado: EstadoDoRoteiro) -> io::Result<EstadoDoRoteiro> {
    if !id_valido(id) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "id inválido"));
    }
    let pasta = pasta_estado(fila);
    fs::create_dir_all(&pasta)?;
    estado.instancia = instancia();
    estado.atualizado = carimbo_utc(agora_unix_ms());
    let texto = serde_json::to_string_pretty(&estado).map_err(io::Error::other)?;
    let tmp = pasta.join(format!("{id}.json.tmp"));
    fs::write(&tmp, texto)?;
    fs::rename(&tmp, pasta.join(format!("{id}.json")))?;
    Ok(estado)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta_de_teste(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("ngu-fila-{nome}-{}", instancia()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn le_roteiros_em_ordem_e_ignora_os_quebrados() {
        let fila = pasta_de_teste("ler");
        fs::write(fila.join("R-0002.json"), r#"{"formato":1,"titulo":"segundo","passos":[{"tipo":"rodar"}]}"#).unwrap();
        fs::write(fila.join("R-0001.json"), r#"{"formato":1,"id":"R-0001","passos":[{"tipo":"carregar","bateria":"BAT-0001"}]}"#).unwrap();
        fs::write(fila.join("R-0003.json"), r#"{"formato":1,"passos":[]}"#).unwrap();
        fs::write(fila.join("R-0004.json"), r#"{"formato":9,"passos":[{"tipo":"rodar"}]}"#).unwrap();
        fs::write(fila.join("falas.jsonl"), "{\"roteiro\":\"R-0001\",\"texto\":\"oi\"}\n\n").unwrap();
        let l = ler(&fila);
        assert_eq!(l.roteiros.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["R-0001", "R-0002"]);
        assert_eq!(l.roteiros[1].arquivo, "R-0002.json");
        assert_eq!(l.erros.len(), 2);
        assert_eq!(l.falas_total, 1);
        assert_eq!(l.falas[0].texto, "oi");
        let _ = fs::remove_dir_all(&fila);
    }

    #[test]
    fn estado_e_reserva() {
        let fila = pasta_de_teste("estado");
        assert!(reservar(&fila, "R-0001").unwrap());
        // A mesma instância continua dona.
        assert!(reservar(&fila, "R-0001").unwrap());
        // Outra instância (outro pid na trava) não pega.
        fs::write(pasta_estado(&fila).join("R-0002.lock"), "1").unwrap();
        assert!(!reservar(&fila, "R-0002").unwrap());
        let e = EstadoDoRoteiro { estado: "rodando".into(), passo: 2, total: 6, tick: 50, ..Default::default() };
        gravar_estado(&fila, "R-0001", e).unwrap();
        let l = ler(&fila);
        assert_eq!(l.estados["R-0001"].estado, "rodando");
        assert_eq!(l.estados["R-0001"].passo, 2);
        assert!(gravar_estado(&fila, "../fora", EstadoDoRoteiro::default()).is_err());
        let _ = fs::remove_dir_all(&fila);
    }
}
