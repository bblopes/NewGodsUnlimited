//! Banco de indivíduos salvos.
//!
//! Fica num JSON na pasta de dados do aplicativo no Windows
//! (`%APPDATA%\com.bblopes.newgodsunlimited\banco_de_individuos.json`), fora
//! das pastas de versão. Assim qualquer versão nova da interface encontra os
//! indivíduos salvos pelas anteriores. O genoma é guardado em hexadecimal junto
//! com o tamanho do formato, para que versões futuras possam migrá-lo.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use new_gods_unlimited::simulation::genome::{Genome, GENOME_BYTES, PRE_MUTATOR_GENOME_BYTES, PRE_NEURON_GENOME_BYTES};

/// 1: topologia de 56 slots (até a V4). 2: 57 slots, com o sensor de idade
/// no slot 26 (V5.0.0). O formato 1 é migrado ao abrir, com cópia de segurança.
/// 3: 59 slots, com o contato com membrana no slot 27 e o motor Queimar (V6.0.4).
/// 4: 62 slots, com a claridade do sol nos slots 28–30 (V13.2.0).
pub const FORMATO_DO_BANCO: u32 = 4;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IndividuoSalvo {
    pub id: String,
    pub nome: String,
    /// Segundos desde 1970 (UTC).
    pub criado_em: u64,
    pub origem: String,
    pub geracao: u32,
    pub cor: String,
    /// Tamanho em bytes do formato de genoma em que foi salvo.
    pub bytes_do_genoma: usize,
    pub genoma: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DadosDoBanco {
    pub formato: u32,
    pub individuos: Vec<IndividuoSalvo>,
}

pub struct Banco {
    caminho: Option<PathBuf>,
    pub dados: DadosDoBanco,
    pub erro: Option<String>,
}

impl Banco {
    pub fn abrir(caminho: Option<PathBuf>) -> Self {
        let mut banco = Self {
            caminho,
            dados: DadosDoBanco {
                formato: FORMATO_DO_BANCO,
                individuos: Vec::new(),
            },
            erro: None,
        };
        if let Some(caminho) = &banco.caminho {
            match fs::read_to_string(caminho) {
                Ok(texto) => match serde_json::from_str::<DadosDoBanco>(&texto) {
                    Ok(dados) => {
                        banco.dados = dados;
                        if banco.dados.formato < FORMATO_DO_BANCO {
                            banco.migrar_para_sensor_de_idade();
                        }
                    }
                    Err(erro) => {
                        // Nunca sobrescreve um banco que não conseguiu ler.
                        let copia = caminho.with_extension("json.ilegivel");
                        let _ = fs::copy(caminho, &copia);
                        banco.erro = Some(format!(
                            "não foi possível ler o banco ({erro}); uma cópia foi guardada em {}",
                            copia.display()
                        ));
                    }
                },
                Err(erro) if erro.kind() == io::ErrorKind::NotFound => {}
                Err(erro) => banco.erro = Some(format!("não foi possível abrir o banco: {erro}")),
            }
        }
        banco
    }

    /// Leva cada genoma salvo para a topologia atual (idade, membrana e,
    /// desde a V13.2.0, claridade do sol). Antes de
    /// regravar, guarda o arquivo antigo como `banco_de_individuos.v1.json`.
    /// A fiação efetiva de cada indivíduo continua exatamente a mesma.
    fn migrar_para_sensor_de_idade(&mut self) {
        let Some(caminho) = self.caminho.clone() else {
            return;
        };
        let formato_antigo = self.dados.formato;
        for individuo in &mut self.dados.individuos {
            if individuo.bytes_do_genoma != GENOME_BYTES
                && individuo.bytes_do_genoma != PRE_MUTATOR_GENOME_BYTES
                && individuo.bytes_do_genoma != PRE_NEURON_GENOME_BYTES
            {
                continue;
            }
            if let Some(genoma) = genoma_cru(individuo) {
                // Formato 1: abre o sensor de idade; até o 2: abre o contato
                // com membrana e o motor Queimar (V6.0.4); até o 3: abre a
                // claridade do sol (V13.2.0).
                let base = if formato_antigo < 2 { genoma.with_age_sensor_slot() } else { genoma };
                let base = if formato_antigo < 3 { base.with_membrane_slots() } else { base };
                let mut migrado = base.with_light_slots();
                // V9.0.0: com a topologia já atual, dobra a atividade antiga.
                migrado.fold_legacy_activity();
                individuo.genoma = hex_do_genoma(&migrado);
                individuo.bytes_do_genoma = GENOME_BYTES;
                individuo.cor = migrado.genetic_hex();
            }
        }
        self.dados.formato = FORMATO_DO_BANCO;
        let copia = caminho.with_extension(format!("v{formato_antigo}.json"));
        if let Err(erro) = fs::copy(&caminho, &copia) {
            self.erro = Some(format!(
                "banco migrado só nesta sessão: não foi possível guardar a cópia antiga ({erro})"
            ));
            return;
        }
        if let Err(erro) = self.gravar() {
            self.erro = Some(format!("banco migrado só nesta sessão: {erro}"));
        }
    }

    pub fn caminho_texto(&self) -> String {
        self.caminho
            .as_ref()
            .map(|caminho| caminho.display().to_string())
            .unwrap_or_else(|| "(sem pasta de dados)".to_owned())
    }

    fn gravar(&self) -> io::Result<()> {
        let Some(caminho) = &self.caminho else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "sem pasta de dados"));
        };
        if let Some(pasta) = caminho.parent() {
            fs::create_dir_all(pasta)?;
        }
        let texto = serde_json::to_string_pretty(&self.dados)
            .map_err(|erro| io::Error::new(io::ErrorKind::InvalidData, erro))?;
        // Grava num temporário e troca, para nunca deixar o banco pela metade.
        let temporario = caminho.with_extension("json.tmp");
        fs::write(&temporario, texto)?;
        fs::rename(&temporario, caminho)
    }

    pub fn adicionar(
        &mut self,
        nome: String,
        origem: String,
        geracao: u32,
        genome: &Genome,
    ) -> io::Result<IndividuoSalvo> {
        let agora = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duracao| duracao.as_millis() as u64)
            .unwrap_or(0);
        let mut id = format!("i{agora}");
        while self.dados.individuos.iter().any(|individuo| individuo.id == id) {
            id.push('x');
        }
        let individuo = IndividuoSalvo {
            id,
            nome,
            criado_em: agora / 1000,
            origem,
            geracao,
            cor: genome.genetic_hex(),
            bytes_do_genoma: GENOME_BYTES,
            genoma: hex_do_genoma(genome),
        };
        self.dados.formato = FORMATO_DO_BANCO;
        self.dados.individuos.push(individuo.clone());
        if let Err(erro) = self.gravar() {
            self.dados.individuos.pop();
            return Err(erro);
        }
        Ok(individuo)
    }

    pub fn remover(&mut self, id: &str) -> io::Result<bool> {
        let antes = self.dados.individuos.len();
        let removidos: Vec<IndividuoSalvo> = self
            .dados
            .individuos
            .iter()
            .filter(|individuo| individuo.id == id)
            .cloned()
            .collect();
        self.dados.individuos.retain(|individuo| individuo.id != id);
        if self.dados.individuos.len() == antes {
            return Ok(false);
        }
        if let Err(erro) = self.gravar() {
            self.dados.individuos.extend(removidos);
            return Err(erro);
        }
        Ok(true)
    }

    pub fn buscar(&self, id: &str) -> Option<&IndividuoSalvo> {
        self.dados.individuos.iter().find(|individuo| individuo.id == id)
    }
}

fn hex_do_genoma(genome: &Genome) -> String {
    genome.bytes().iter().map(|byte| format!("{byte:02x}")).collect()
}

fn bytes_do_hex<const N: usize>(hex: &str) -> Option<[u8; N]> {
    if hex.len() != N * 2 {
        return None;
    }
    let mut bytes = [0u8; N];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some(bytes)
}

/// Genoma como foi salvo: na topologia da época e sem dobrar a regra antiga
/// de atividade (quem chama acerta a topologia e depois dobra).
fn genoma_cru(individuo: &IndividuoSalvo) -> Option<Genome> {
    match individuo.bytes_do_genoma {
        // V9.0.0: indivíduos salvos até a V8 têm 157 bytes (sem mutadores).
        PRE_MUTATOR_GENOME_BYTES => bytes_do_hex(&individuo.genoma).map(Genome::from_pre_mutator_bytes),
        // V9.1.0: indivíduos da V9.0.0 têm 207 bytes (sem genes de neurônio).
        PRE_NEURON_GENOME_BYTES => bytes_do_hex(&individuo.genoma).map(Genome::from_pre_neuron_bytes),
        GENOME_BYTES => bytes_do_hex(&individuo.genoma).map(Genome::from_bytes),
        _ => None,
    }
}

/// Reconstrói o genoma salvo, já na topologia atual. Ao abrir, o banco é
/// migrado para o formato atual; um indivíduo de tamanho antigo que ainda
/// apareça vem de um banco de formato 3 (59 slots).
pub fn genoma_de(individuo: &IndividuoSalvo) -> Option<Genome> {
    let genoma = genoma_cru(individuo)?;
    if individuo.bytes_do_genoma == GENOME_BYTES {
        return Some(genoma);
    }
    let mut genoma = genoma.with_light_slots();
    genoma.fold_legacy_activity();
    Some(genoma)
}

#[cfg(test)]
mod tests {
    use super::*;
    use new_gods_unlimited::simulation::brain::{INTERNAL_START, MEMBRANE_SENSOR_SLOT, MOTOR_START};

    /// V13.2.0: um banco de formato 3 (59 slots) abre a claridade do sol ao
    /// abrir, guarda a cópia antiga e mantém a fiação efetiva.
    #[test]
    fn banco_de_formato_3_abre_a_claridade() {
        let pasta = std::env::temp_dir().join(format!("ngu-banco-luz-{}", std::process::id()));
        let _ = fs::create_dir_all(&pasta);
        let caminho = pasta.join("banco_de_individuos.json");
        // Topologia de 59 slots: Mb(27) -> I0(28) -> esquerda(47).
        let mut antigo = Genome::baseline();
        for registro in 0..64 {
            antigo.write_record(registro, 0, 0, 0, false);
        }
        antigo.write_record(0, 27, 28, 8, true);
        antigo.write_record(1, 28, 47, 8, true);
        let dados = DadosDoBanco {
            formato: 3,
            individuos: vec![IndividuoSalvo {
                id: "i1".into(),
                nome: "antigo".into(),
                criado_em: 0,
                origem: "teste".into(),
                geracao: 1,
                cor: antigo.genetic_hex(),
                bytes_do_genoma: GENOME_BYTES,
                genoma: hex_do_genoma(&antigo),
            }],
        };
        fs::write(&caminho, serde_json::to_string(&dados).unwrap()).unwrap();
        let banco = Banco::abrir(Some(caminho.clone()));
        assert_eq!(banco.dados.formato, FORMATO_DO_BANCO);
        let genoma = genoma_de(&banco.dados.individuos[0]).unwrap();
        let ligacoes = genoma.decode_connections();
        assert!(ligacoes.iter().any(|c| c.source == MEMBRANE_SENSOR_SLOT && c.destination == INTERNAL_START));
        assert!(ligacoes.iter().any(|c| c.source == INTERNAL_START && c.destination == MOTOR_START));
        assert!(caminho.with_extension("v3.json").exists(), "cópia do banco antigo");
        // Abrir de novo não migra outra vez.
        let reaberto = Banco::abrir(Some(caminho));
        assert_eq!(reaberto.dados.individuos[0].genoma, banco.dados.individuos[0].genoma);
        let _ = fs::remove_dir_all(&pasta);
    }
}
