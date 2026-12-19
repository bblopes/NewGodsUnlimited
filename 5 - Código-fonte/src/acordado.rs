//! V13.6.5: pede ao Windows para não suspender nem hibernar enquanto uma
//! simulação calcula (Placa de Petri, roteiro do Claude, `ngu-placa`).
//!
//! O pedido vale para o thread que chama `SetThreadExecutionState` e cai
//! sozinho quando o thread termina. Por isso cada laço que calcula segura o
//! próprio pedido: a Placa no thread dela, o `ngu-placa` no thread principal.
//! No WSL (Linux dentro do Windows) o `ngu-placa` pede pelo `powershell.exe`.
//! Em Linux comum não faz nada.
//!
//! Para conferir no Windows: `powercfg /requests` mostra o programa na linha
//! SYSTEM enquanto ele segura (e em DISPLAY quando a tela também é pedida).

/// Liga ou desliga o pedido do thread atual. `tela` também impede que a tela
/// apague; sem ela o PC fica acordado e a tela pode desligar.
#[cfg(target_os = "windows")]
pub fn manter_acordado(ligado: bool, tela: bool) {
    const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
    const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
    const ES_AWAYMODE_REQUIRED: u32 = 0x0000_0040;
    const ES_CONTINUOUS: u32 = 0x8000_0000;

    unsafe extern "system" {
        fn SetThreadExecutionState(execution_state: u32) -> u32;
    }

    let mut estado = ES_CONTINUOUS;
    if ligado {
        estado |= ES_SYSTEM_REQUIRED | ES_AWAYMODE_REQUIRED;
        if tela {
            estado |= ES_DISPLAY_REQUIRED;
        }
    }
    // SAFETY: chamada simples da kernel32, sem ponteiros.
    let anterior = unsafe { SetThreadExecutionState(estado) };
    if anterior == 0 && ligado {
        // Sem modo ausente no plano de energia: tenta sem ele.
        unsafe {
            SetThreadExecutionState(estado & !ES_AWAYMODE_REQUIRED);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn manter_acordado(_ligado: bool, _tela: bool) {}

/// Segura o PC acordado enquanto existir; solta ao sair do escopo.
///
/// No Linux de dentro do Windows (WSL) o pedido precisa ser feito do lado do
/// Windows: abre um `powershell.exe` que segura o PC e fica lendo a entrada;
/// quando o `ngu-placa` termina (ou cai), a entrada fecha e o PowerShell sai,
/// soltando o pedido. Em Linux comum não faz nada.
pub struct Segurar {
    #[allow(dead_code)]
    ajudante: Option<std::process::Child>,
}

impl Segurar {
    pub fn sistema() -> Self {
        manter_acordado(true, false);
        Segurar { ajudante: ajudante_wsl() }
    }
}

impl Drop for Segurar {
    fn drop(&mut self) {
        manter_acordado(false, false);
        if let Some(mut filho) = self.ajudante.take() {
            drop(filho.stdin.take());
            let _ = filho.kill();
            let _ = filho.wait();
        }
    }
}

/// Estamos no WSL? (o kernel do WSL se identifica como "microsoft")
pub fn no_wsl() -> bool {
    cfg!(target_os = "linux")
        && std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .map(|r| r.to_lowercase().contains("microsoft"))
            .unwrap_or(false)
}

/// ES_CONTINUOUS | ES_AWAYMODE_REQUIRED | ES_SYSTEM_REQUIRED, em decimal
/// (o PowerShell lê 0x8000_0041 como número negativo).
const SCRIPT_WSL: &str = "$t = Add-Type -MemberDefinition '[DllImport(\"kernel32.dll\")] public static extern uint SetThreadExecutionState(uint e);' -Name Acordado -Namespace Ngu -PassThru; \
if ($t::SetThreadExecutionState([uint32]2147483713) -eq 0) { [void]$t::SetThreadExecutionState([uint32]2147483649) }; \
[void][Console]::In.ReadToEnd()";

fn ajudante_wsl() -> Option<std::process::Child> {
    // V13.6.8: desligado por padrão. As baterias do expediente rodam no
    // ngu-placa.exe do Windows, e o Hermes/secretário não toca o host.
    // Para religar: NGU_ACORDADO_WSL=1.
    if !no_wsl() || std::env::var("NGU_ACORDADO_WSL").as_deref() != Ok("1") {
        return None;
    }
    std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT_WSL])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()
}

/// Reinício do Windows Update pendente? Um programa comum não consegue barrar
/// o reinício; o que dá para fazer é avisar antes de uma noite de baterias.
#[cfg(target_os = "windows")]
pub fn reinicio_pendente() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    [
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired",
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending",
    ]
    .iter()
    .any(|chave| {
        std::process::Command::new("reg")
            .args(["query", chave])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|s| s.status.success())
            .unwrap_or(false)
    })
}

#[cfg(not(target_os = "windows"))]
pub fn reinicio_pendente() -> bool {
    false
}
