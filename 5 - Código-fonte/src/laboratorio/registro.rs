//! Log de execução de uma bateria.
//!
//! Ao encerrar um experimento (no .exe ou no `ngu-placa`), tudo vira uma
//! pasta de arquivos de texto, legíveis por gente e pelo Claude:
//!
//! ```text
//! 2026-12-12T18-40-05Z-h4-divisao-cara/
//!   manifesto.json        programa, versão, início, fim, ticks e hash de cada placa
//!   bateria.json          a bateria exatamente como rodou (com o genoma)
//!   eventos.jsonl         o que aconteceu durante a execução (montar, rodar, regras…)
//!   placas/01/indicadores.jsonl   uma linha por amostra
//!   placas/01/genomas.jsonl       genomas das maiores linhagens (V13.6.12)
//!   RESUMO.md             a tabela para ler primeiro
//! ```

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::laboratorio::bateria::Bateria;
use crate::laboratorio::placa::{Indicadores, Placa};
use crate::simulation::world::BEHAVIOR_MOTORS;

/// Versão do formato do log.
pub const FORMATO_DO_LOG: u32 = 1;

/// Uma linha de `eventos.jsonl`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Evento {
    pub tick: u64,
    /// Milissegundos desde 1970 (UTC).
    pub unix_ms: u128,
    pub tipo: String,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub dados: Value,
}

impl Evento {
    pub fn novo(tick: u64, tipo: &str, dados: Value) -> Self {
        Self { tick, unix_ms: agora_unix_ms(), tipo: tipo.to_owned(), dados }
    }
}

/// Quem rodou e como terminou.
#[derive(Clone, Debug)]
pub struct Execucao {
    /// "interface" ou "ngu-placa".
    pub programa: String,
    pub versao: String,
    pub inicio_unix_ms: u128,
    /// "conclusao" (chegou ao ponto de conclusão), "pessoa" (alguém clicou
    /// Encerrar) ou "claude".
    pub encerrado_por: String,
    /// V13.4.0: o que a pessoa escreveu ao encerrar (pode ficar vazio).
    pub nota: String,
}

/// Grava o log numa pasta nova dentro de `base` e devolve o caminho dela.
pub fn gravar(base: &Path, bateria: &Bateria, placas: &[Placa], eventos: &[Evento], execucao: &Execucao) -> io::Result<PathBuf> {
    let fim = agora_unix_ms();
    let nome = format!("{}-{}", carimbo_de_pasta(execucao.inicio_unix_ms), slug(&bateria.nome));
    let mut pasta = base.join(&nome);
    let mut n = 2;
    while pasta.exists() {
        pasta = base.join(format!("{nome}-{n}"));
        n += 1;
    }
    fs::create_dir_all(pasta.join("placas"))?;

    fs::write(pasta.join("bateria.json"), bateria.texto())?;

    let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
    let manifesto = json!({
        "formato": FORMATO_DO_LOG,
        "programa": execucao.programa,
        "versao": execucao.versao,
        "bateria": bateria.nome,
        "bateria_id": bateria.id,
        "origem": bateria.origem,
        "nota": execucao.nota,
        "deriva_de": bateria.deriva_de,
        "tese": bateria.tese,
        "inicio": carimbo_utc(execucao.inicio_unix_ms),
        "fim": carimbo_utc(fim),
        "segundos": (fim.saturating_sub(execucao.inicio_unix_ms)) as f64 / 1000.0,
        "ticks": tick,
        "encerrado_por": execucao.encerrado_por,
        "motores": BEHAVIOR_MOTORS,
        "placas": placas.iter().enumerate().map(|(i, p)| json!({
            "indice": i + 1,
            "rotulo": p.rotulo,
            "seed": p.seed,
            "tick": p.world.tick,
            "hash": p.hash_do_estado(),
            "amostras": p.amostras.len(),
        })).collect::<Vec<_>>(),
    });
    fs::write(pasta.join("manifesto.json"), serde_json::to_string_pretty(&manifesto).unwrap_or_default())?;

    let mut ev = BufWriter::new(File::create(pasta.join("eventos.jsonl"))?);
    for e in eventos {
        writeln!(ev, "{}", serde_json::to_string(e).unwrap_or_default())?;
    }
    ev.flush()?;

    for (i, p) in placas.iter().enumerate() {
        let dir = pasta.join("placas").join(format!("{:02}", i + 1));
        fs::create_dir_all(&dir)?;
        let mut f = BufWriter::new(File::create(dir.join("indicadores.jsonl"))?);
        for a in &p.amostras {
            writeln!(f, "{}", serde_json::to_string(a).unwrap_or_default())?;
        }
        f.flush()?;
        if !p.genomas.is_empty() {
            let mut g = BufWriter::new(File::create(dir.join("genomas.jsonl"))?);
            for foto in &p.genomas {
                writeln!(g, "{}", serde_json::to_string(foto).unwrap_or_default())?;
            }
            g.flush()?;
        }
    }

    fs::write(pasta.join("RESUMO.md"), resumo_md(bateria, placas, execucao, fim))?;
    Ok(pasta)
}

/// Lê de volta os indicadores de uma placa de um log.
pub fn ler_indicadores(arquivo: &Path) -> io::Result<Vec<Indicadores>> {
    let texto = fs::read_to_string(arquivo)?;
    Ok(texto.lines().filter(|l| !l.trim().is_empty()).filter_map(|l| serde_json::from_str(l).ok()).collect())
}

fn resumo_md(bateria: &Bateria, placas: &[Placa], execucao: &Execucao, fim: u128) -> String {
    let mut s = String::new();
    if bateria.id.is_empty() {
        s += &format!("# {}\n\n", bateria.nome);
    } else {
        s += &format!("# {} · {}\n\n", bateria.id, bateria.nome);
    }
    if let Some(d) = &bateria.deriva_de {
        s += &format!("Variação de **{d}**.\n\n");
    }
    if !bateria.pergunta.is_empty() {
        s += &format!("**Pergunta:** {}\n\n", bateria.pergunta);
    }
    if !bateria.previsao.is_empty() {
        s += &format!("**Previsão:** {}\n\n", bateria.previsao);
    }
    if !bateria.premissas.is_empty() {
        s += "**O que esta bateria assume:**\n\n";
        for p in &bateria.premissas {
            s += &format!("- {p}\n");
        }
        s += "\n";
    }
    if !execucao.nota.trim().is_empty() {
        s += &format!("**Nota de quem encerrou:** {}\n\n", execucao.nota.trim());
    }
    let tick = placas.first().map(|p| p.world.tick).unwrap_or(0);
    s += &format!(
        "Rodou no **{} {}**, de {} a {}, até o tick **{}**. Encerrada por: {}.\n\n",
        execucao.programa,
        execucao.versao,
        carimbo_utc(execucao.inicio_unix_ms),
        carimbo_utc(fim),
        tick,
        match execucao.encerrado_por.as_str() {
            "conclusao" => "conclusão",
            "pessoa" => "você",
            outro => outro,
        }
    );
    if let Some(inv) = &bateria.experimento.invasora {
        s += &format!("Fundadoras: {:.0}% são **{}**; as outras, **{}**.\n\n", inv.fracao * 100.0, inv.neural, bateria.experimento.neural);
        for (i, p) in placas.iter().enumerate() {
            let parte = p.amostras.last().and_then(|a| a.invasoras).unwrap_or(0.0);
            s += &format!("- Placa {}: {:.0}% das vivas descendem dela no fim\n", i + 1, parte * 100.0);
        }
        s += "\n";
    }
    for (i, spec) in bateria.experimento.placas.iter().enumerate() {
        for m in &spec.agenda {
            s += &format!("- Placa {}, tick {}: muda {}\n", i + 1, m.tick, serde_json::Value::Object(m.regras.clone()));
        }
    }
    if bateria.experimento.placas.iter().any(|p| !p.agenda.is_empty()) {
        s += "\n";
    }
    s += "Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.\n\n";
    s += "| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |\n";
    s += "|---|---|---|---|---|---|---|---|---|---|\n";
    for (i, p) in placas.iter().enumerate() {
        let primeira = p.amostras.get(1).or(p.amostras.first()).cloned().unwrap_or_default();
        let ultima = p.amostras.last().cloned().unwrap_or_default();
        let nome = if p.rotulo.is_empty() { format!("{}", i + 1) } else { format!("{} · {}", i + 1, p.rotulo) };
        s += &format!(
            "| {} | {} | {} | {} ({} / {} / {}) | {:.0} | {} | {:.1} → {:.1} | {:.1} → {:.1} | {:.0}% → {:.0}% | `{}` |\n",
            nome,
            ultima.vivas,
            ultima.nascimentos,
            ultima.mortes,
            ultima.mortes_fome,
            ultima.mortes_idade,
            ultima.mortes_fagocitose,
            ultima.idade_media,
            ultima.geracao_max,
            primeira.sensores_lidos,
            ultima.sensores_lidos,
            primeira.nos_ativos,
            ultima.nos_ativos,
            primeira.motores[1] * 100.0,
            ultima.motores[1] * 100.0,
            p.hash_do_estado(),
        );
    }
    s
}

pub fn agora_unix_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

/// `2026-12-12T18:40:05Z`.
pub fn carimbo_utc(unix_ms: u128) -> String {
    let segundos = (unix_ms / 1000) as i64;
    let (a, m, d) = data_civil(segundos.div_euclid(86_400));
    let s = segundos.rem_euclid(86_400);
    format!("{a:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", s / 3600, (s / 60) % 60, s % 60)
}

fn carimbo_de_pasta(unix_ms: u128) -> String {
    carimbo_utc(unix_ms).replace(':', "-")
}

/// Dias desde 1970-01-01 para (ano, mês, dia) — algoritmo de Howard Hinnant.
fn data_civil(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Nome de pasta seguro: minúsculas, sem acento, hífens.
pub fn slug(texto: &str) -> String {
    let mut s = String::new();
    for c in texto.chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'ê' | 'è' | 'É' | 'Ê' => 'e',
            'í' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ü' | 'Ú' => 'u',
            'ç' | 'Ç' => 'c',
            c => c.to_ascii_lowercase(),
        };
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s = s.trim_end_matches('-').chars().take(60).collect::<String>();
    if s.is_empty() { "bateria".into() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laboratorio::bateria::{exemplo, rodar_ate};

    #[test]
    fn carimbo_conhecido() {
        assert_eq!(carimbo_utc(1_765_564_805_000), "2025-12-12T18:40:05Z");
    }

    #[test]
    fn slug_sem_acento() {
        assert_eq!(slug("H4 · divisão cara!"), "h4-divisao-cara");
    }

    #[test]
    fn log_vai_e_volta() {
        let b = exemplo();
        let g = b.genoma().unwrap();
        let mut placas = b.montar(&g).unwrap();
        rodar_ate(&mut placas, 2_000, |_| true);
        let base = std::env::temp_dir().join(format!("ngu-log-{}", std::process::id()));
        let exec = Execucao {
            programa: "teste".into(),
            versao: "0".into(),
            inicio_unix_ms: agora_unix_ms(),
            encerrado_por: "conclusao".into(),
            nota: String::new(),
        };
        let pasta = gravar(&base, &b, &placas, &[Evento::novo(0, "montar", Value::Null)], &exec).unwrap();
        let lidos = ler_indicadores(&pasta.join("placas/01/indicadores.jsonl")).unwrap();
        assert_eq!(lidos, placas[0].amostras);
        let m: Value = serde_json::from_str(&fs::read_to_string(pasta.join("manifesto.json")).unwrap()).unwrap();
        assert_eq!(m["placas"][2]["hash"], placas[2].hash_do_estado());
        assert!(fs::read_to_string(pasta.join("RESUMO.md")).unwrap().contains("| 3 · Placa 3 |"));
        let _ = fs::remove_dir_all(&base);
    }
}
