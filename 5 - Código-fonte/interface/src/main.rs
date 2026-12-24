// Sem janela de console no executável de produção.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arquivos;
mod baterias;
mod biblioteca;
mod embutidos;
mod banco;
mod controle;
mod engine;
mod gravador;
mod padrao;
mod pressao;
mod petri;

use engine::{
    AsciiFrame, Engine, EngineInfo, Frame, Genetics, IndividualView, MapData, NeuralCatalog, TelemetryBatch,
    UiCommand,
};
use tauri::{Manager, State};

#[tauri::command]
fn info() -> EngineInfo {
    Engine::info()
}

#[tauri::command]
async fn frame(engine: State<'_, Engine>) -> Result<Frame, String> {
    Ok(engine.frame())
}

#[tauri::command]
async fn telemetry(
    engine: State<'_, Engine>,
    from: usize,
    epoch: u64,
) -> Result<TelemetryBatch, String> {
    Ok(engine.telemetry(from, epoch))
}

#[tauri::command]
async fn map_data(engine: State<'_, Engine>) -> Result<MapData, String> {
    Ok(engine.map_data())
}

#[tauri::command]
async fn flow_vectors(
    engine: State<'_, Engine>,
    columns: usize,
    rows: usize,
) -> Result<Vec<f32>, String> {
    Ok(engine.flow_vectors(columns, rows))
}

/// V12.0.3: janela visível em casas de caractere (só leitura do último frame).
#[tauri::command]
async fn ascii_frame(
    engine: State<'_, Engine>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    cols: usize,
    rows: usize,
) -> Result<AsciiFrame, String> {
    Ok(engine.ascii_frame([x0, y0, x1, y1], cols, rows))
}

#[tauri::command]
async fn genetics(engine: State<'_, Engine>) -> Result<Option<Genetics>, String> {
    Ok(engine.genetics())
}

#[tauri::command]
async fn neural_catalog(engine: State<'_, Engine>) -> Result<NeuralCatalog, String> {
    Ok(engine.neural_catalog())
}

#[tauri::command]
async fn individual_view(
    engine: State<'_, Engine>,
    key: String,
) -> Result<Option<IndividualView>, String> {
    Ok(engine.individual_view(&key))
}

#[tauri::command]
async fn storage(engine: State<'_, Engine>) -> Result<arquivos::Armazenamento, String> {
    Ok(engine.storage())
}

/// V13.1.0: monta as placas do experimento (o genoma vem do banco do Sandbox).
#[tauri::command]
async fn petri_montar(
    engine: State<'_, Engine>,
    petri: State<'_, petri::Petri>,
    experimento: petri::Experimento,
) -> Result<(), String> {
    // V13.3.1: o genoma embutido na bateria vale mais que a chave do banco.
    let genoma = match &experimento.genoma {
        Some(hex) => new_gods_unlimited::laboratorio::bateria::genoma_de_hex(hex)?,
        None => engine
            .genoma_para_placa(&experimento.neural)
            .ok_or_else(|| format!("indivíduo não encontrado: {}", experimento.neural))?,
    };
    petri.montar(experimento, genoma);
    Ok(())
}

/// V13.4.0: carrega uma bateria (pausada). O genoma embutido vale mais que a chave.
#[tauri::command]
async fn petri_carregar(
    engine: State<'_, Engine>,
    petri: State<'_, petri::Petri>,
    mut bateria: new_gods_unlimited::laboratorio::bateria::Bateria,
) -> Result<(), String> {
    let genoma = match &bateria.experimento.genoma {
        Some(hex) => new_gods_unlimited::laboratorio::bateria::genoma_de_hex(hex)?,
        None => engine
            .genoma_para_placa(&bateria.experimento.neural)
            .ok_or_else(|| format!("indivíduo não encontrado: {}", bateria.experimento.neural))?,
    };
    if bateria.experimento.placas.is_empty() {
        return Err("a bateria não tem placas".into());
    }
    // V13.7.0: a invasora também pode ser do banco; o genoma vai no log.
    if let Some(inv) = bateria.experimento.invasora.as_mut().filter(|inv| inv.genoma.is_none()) {
        let g = engine.genoma_para_placa(&inv.neural).ok_or_else(|| format!("invasora não encontrada: {}", inv.neural))?;
        inv.genoma = Some(new_gods_unlimited::laboratorio::bateria::genoma_em_hex(&g));
    }
    bateria.conferir(&genoma)?;
    petri.carregar(bateria, genoma);
    Ok(())
}

/// V13.4.0: Encerrar experimento. Grava o log e devolve a pasta dele.
#[tauri::command]
async fn petri_encerrar(petri: State<'_, petri::Petri>, nota: String, por: Option<String>) -> Result<String, String> {
    petri.encerrar(nota, por.unwrap_or_else(|| "pessoa".into()))
}

#[tauri::command]
async fn baterias_listar(petri: State<'_, petri::Petri>) -> Result<baterias::ListaDeBaterias, String> {
    Ok(baterias::listar(&petri.laboratorio))
}

/// `nova`: ganha id novo e vira do usuário (bateria nova ou variação).
#[tauri::command]
async fn bateria_salvar(
    petri: State<'_, petri::Petri>,
    bateria: new_gods_unlimited::laboratorio::bateria::Bateria,
    nova: bool,
) -> Result<new_gods_unlimited::laboratorio::bateria::Bateria, String> {
    baterias::salvar(&petri.laboratorio, bateria, nova)
}

#[tauri::command]
async fn bateria_apagar(petri: State<'_, petri::Petri>, id: String) -> Result<(), String> {
    baterias::apagar(&petri.laboratorio, &id).map_err(|e| e.to_string())
}

/// O RESUMO.md de um log (para a janela do log na tela).
#[tauri::command]
async fn execucao_resumo(petri: State<'_, petri::Petri>, pasta: String) -> Result<String, String> {
    let pasta = std::path::PathBuf::from(pasta);
    let execucoes = baterias::pasta_execucoes(&petri.laboratorio);
    if !pasta.starts_with(&execucoes) {
        return Err("fora da pasta de execuções".into());
    }
    std::fs::read_to_string(pasta.join("RESUMO.md")).map_err(|e| e.to_string())
}

#[tauri::command]
async fn petri_comando(petri: State<'_, petri::Petri>, cmd: petri::PetriComando) -> Result<(), String> {
    petri.comando(cmd);
    Ok(())
}

#[tauri::command]
async fn petri_quadro(petri: State<'_, petri::Petri>) -> Result<petri::PetriQuadro, String> {
    Ok(petri.quadro())
}

#[tauri::command]
async fn petri_demografia(
    petri: State<'_, petri::Petri>,
    versao: u64,
    desde: usize,
) -> Result<petri::PetriDemografia, String> {
    Ok(petri.demografia(versao, desde))
}

/// V13.5.0: anota no log da bateria em curso (Claude no controle, Assumir…).
#[tauri::command]
async fn petri_evento(petri: State<'_, petri::Petri>, tipo: String, dados: serde_json::Value) -> Result<(), String> {
    petri.evento(tipo, dados);
    Ok(())
}

/// V13.5.0: a fila de roteiros do Claude (`4 - Dados/Laboratorio/Fila`).
#[tauri::command]
async fn fila_ler(petri: State<'_, petri::Petri>) -> Result<controle::LeituraDaFila, String> {
    Ok(controle::ler(&controle::pasta_fila(&petri.laboratorio)))
}

/// Pega o roteiro para este .exe. `false`: outro .exe aberto já pegou.
#[tauri::command]
async fn fila_reservar(petri: State<'_, petri::Petri>, id: String) -> Result<bool, String> {
    controle::reservar(&controle::pasta_fila(&petri.laboratorio), &id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn fila_estado(
    petri: State<'_, petri::Petri>,
    id: String,
    estado: controle::EstadoDoRoteiro,
) -> Result<controle::EstadoDoRoteiro, String> {
    controle::gravar_estado(&controle::pasta_fila(&petri.laboratorio), &id, estado).map_err(|e| e.to_string())
}

#[tauri::command]
async fn command(engine: State<'_, Engine>, cmd: UiCommand) -> Result<(), String> {
    engine.send(cmd);
    Ok(())
}

/// Onde ficam as gravações do gravador de sessão.
///
/// Se o executável estiver dentro da pasta do projeto (ex.:
/// `ECOSSYSTEM/2 - Versões de teste/V2 …/X.exe`), usa `4 - Dados/Gravações`,
/// para que tudo fique no HD junto do projeto. Senão, a pasta de dados do app.
fn pasta_de_gravacoes(dados_do_app: Option<std::path::PathBuf>) -> std::path::PathBuf {
    if let Ok(executavel) = std::env::current_exe() {
        for pasta in executavel.ancestors().skip(1).take(5) {
            let dados = pasta.join("4 - Dados");
            if dados.is_dir() {
                return dados.join("Gravações");
            }
        }
    }
    dados_do_app
        .map(|pasta| pasta.join("gravacoes"))
        .unwrap_or_else(|| std::path::PathBuf::from("gravacoes"))
}

/// V13.4.0: `4 - Dados/Laboratorio` (baterias e logs), ao lado das gravações.
fn pasta_do_laboratorio(dados_do_app: Option<std::path::PathBuf>) -> std::path::PathBuf {
    if let Ok(executavel) = std::env::current_exe() {
        for pasta in executavel.ancestors().skip(1).take(5) {
            let dados = pasta.join("4 - Dados");
            if dados.is_dir() {
                return dados.join("Laboratorio");
            }
        }
    }
    dados_do_app
        .map(|pasta| pasta.join("laboratorio"))
        .unwrap_or_else(|| std::path::PathBuf::from("laboratorio"))
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // O banco de indivíduos fica na pasta de dados do aplicativo, fora
            // das pastas de versão, para sobreviver a qualquer versão nova.
            let dados_do_app = app.path().app_data_dir().ok();
            let caminho = dados_do_app
                .as_ref()
                .map(|pasta| pasta.join("banco_de_individuos.json"));
            app.manage(Engine::start(caminho, pasta_de_gravacoes(dados_do_app.clone())));
            app.manage(petri::Petri::iniciar(pasta_do_laboratorio(dados_do_app)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            info,
            frame,
            telemetry,
            map_data,
            flow_vectors,
            ascii_frame,
            genetics,
            neural_catalog,
            individual_view,
            storage,
            petri_montar,
            petri_comando,
            petri_quadro,
            petri_demografia,
            petri_carregar,
            petri_encerrar,
            baterias_listar,
            bateria_salvar,
            bateria_apagar,
            execucao_resumo,
            petri_evento,
            fila_ler,
            fila_reservar,
            fila_estado,
            command
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o New Gods Unlimited");
}
