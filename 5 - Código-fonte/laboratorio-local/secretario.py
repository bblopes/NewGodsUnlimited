#!/usr/bin/env python3
"""Secretário do laboratório do NGU (V13.6.6; modo contínuo na V13.6.10). Roda no WSL do PC.

Executa o Manual do Hermes: abre o dia, roda as filas de baterias, para de
começar coisa nova às 18h30, chama o Claude quando uma fila termina e fecha o
dia às 19h. Guarda tudo em arquivo para o Lopes auditar. Só biblioteca padrão.

    secretario.py abrir        07h30 (timer)
    secretario.py abrir --continuo [--parar-em HH:MM]
                               V13.6.10: jornada sem horário de expediente, que atravessa a
                               meia-noite e fecha sozinha em parar_em (padrão 06:30) com o
                               relatório da manhã. O fechar das 19h não a encerra.
    secretario.py ciclo        a cada 5 min (timer): confere, fecha filas, começa as próximas
    secretario.py fechar       19h00 (timer)
    secretario.py estado       mostra o dia

Pasta de trabalho: $NGU_LAB (padrão ~/laboratorio). Configuração opcional em
<lab>/secretario.json (ver CONFIG_PADRAO).
"""
import datetime as dt
import glob
import json
import os
import shutil
import signal
import subprocess
import sys
import time

LAB = os.path.expanduser(os.environ.get("NGU_LAB", "~/laboratorio"))

CONFIG_PADRAO = {
    "abertura": "07:30",
    "ultimo_inicio": "18:30",      # nada começa depois disto
    "encerramento": "19:00",       # o que ainda roda é encerrado com log parcial
    "paralelo": 2,                 # baterias ao mesmo tempo
    "threads_por_bateria": 0,      # 0 = núcleos ÷ paralelo
    # V13.6.8: as baterias rodam no ngu-placa.exe do Windows (sem o teto de RAM do WSL),
    # disparado daqui pela interoperabilidade do WSL. Com um binário Linux, roda no WSL.
    "ngu_placa": "/mnt/jarvis/laboratorio/bin/ngu-placa.exe",
    "execucoes": "/mnt/jarvis/laboratorio/execucoes",
    "reservar_nucleos": 2,         # núcleos deixados para o Windows e o resto
    "claude": "claude",
    "claude_max_turns": 40,
    # V13.6.10: o Claude não usa git; quem faz commit e push (só na branch laboratorio) é o secretário.
    "claude_ferramentas": "Read,Write,Edit,Glob,Grep,Bash(python3:*),Bash(ls:*),Bash(cat:*),Bash(git status:*),Bash(git log:*),Bash(git diff:*)",
    "teto_tokens_dia": 2_000_000,  # entrada + saída (sem cache)
    "espelho": "/mnt/c/Jarvis/laboratorio/relatorios",
    "git": True,                   # commit e push na branch laboratorio, se a pasta for um clone
    "margem_estimativa": 1.3,
    # V13.6.10: modo contínuo (abrir --continuo)
    "parar_em": "06:30",           # encerramento da jornada contínua (próxima vez que o relógio passar)
    "continuo_ultimo_inicio_min": 30,  # nada começa nos últimos N min antes de parar_em
    "teto_tokens_continuo": 800_000,   # teto da jornada contínua (entrada + saída, sem cache)
    "max_chamadas_claude": 12,     # por jornada contínua (0 = sem limite)
    "us_por_placa_tick_padrao": {"1000": 1500, "1500": 2000, "2000": 3000},
}

# --------------------------------------------------------------------------
# utilidades


def agora():
    return dt.datetime.now().astimezone()


def data_de_hoje():
    return agora().strftime("%Y-%m-%d")


def hoje():
    """A jornada em curso: a data em que ela abriu (V13.6.10). Uma jornada contínua
    aberta às 21h do dia 19 continua sendo "2026-12-19" depois da meia-noite."""
    try:
        with open(p("dias", "ATUAL"), encoding="utf-8") as f:
            d = f.read().strip()
        if d:
            return d
    except FileNotFoundError:
        pass
    return data_de_hoje()


def p(*partes):
    return os.path.join(LAB, *partes)


def ler_json(caminho, padrao=None):
    try:
        with open(caminho, encoding="utf-8") as f:
            return json.load(f)
    except (FileNotFoundError, json.JSONDecodeError):
        return padrao


def gravar_json(caminho, dados):
    os.makedirs(os.path.dirname(caminho), exist_ok=True)
    tmp = caminho + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(dados, f, ensure_ascii=False, indent=2)
    os.replace(tmp, caminho)


def gravar_texto(caminho, texto):
    os.makedirs(os.path.dirname(caminho), exist_ok=True)
    with open(caminho, "w", encoding="utf-8") as f:
        f.write(texto)


def acrescentar(caminho, linha):
    os.makedirs(os.path.dirname(caminho), exist_ok=True)
    with open(caminho, "a", encoding="utf-8") as f:
        f.write(json.dumps(linha, ensure_ascii=False) + "\n")


def config():
    c = dict(CONFIG_PADRAO)
    c.update(ler_json(p("secretario.json"), {}) or {})
    return c


def hora_hoje(hhmm):
    h, m = (int(x) for x in hhmm.split(":"))
    return agora().replace(hour=h, minute=m, second=0, microsecond=0)


def diario(evento, **dados):
    acrescentar(p("hermes", "diario.jsonl"), {"hora": agora().isoformat(timespec="seconds"), "evento": evento, **dados})


def aviso(nome, texto):
    """Aviso para o Lopes. O Hermes (Telegram) lê a pasta avisos/ e manda."""
    caminho = p("avisos", f"{hoje()}-{nome}.md")
    os.makedirs(os.path.dirname(caminho), exist_ok=True)
    with open(caminho, "w", encoding="utf-8") as f:
        f.write(texto)
    diario("aviso", nome=nome, arquivo=os.path.relpath(caminho, LAB))


def vivo(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    # processo zumbi conta como terminado
    try:
        with open(f"/proc/{pid}/stat") as f:
            return f.read().split()[2] != "Z"
    except OSError:
        return True


def estado_do_dia():
    return ler_json(p("dias", hoje(), "estado.json"), None)


def continuo(est):
    return bool(est) and est.get("modo") == "continuo"


def proxima(hhmm, depois_de):
    """Próxima vez que o relógio marca hhmm depois de `depois_de` (atravessa a meia-noite)."""
    h, m = (int(x) for x in hhmm.split(":"))
    t = depois_de.replace(hour=h, minute=m, second=0, microsecond=0)
    return t if t > depois_de else t + dt.timedelta(days=1)


def limites(cfg, est):
    """(último início, encerramento) da jornada em curso."""
    if continuo(est):
        fim = dt.datetime.fromisoformat(est["parar_em"])
        return fim - dt.timedelta(minutes=cfg["continuo_ultimo_inicio_min"]), fim
    return hora_hoje(cfg["ultimo_inicio"]), hora_hoje(cfg["encerramento"])


def gravar_estado(e):
    gravar_json(p("dias", hoje(), "estado.json"), e)


# --------------------------------------------------------------------------
# tempo


def estimar_min(bateria_id, cfg, nucleos_bateria):
    """Minutos previstos: mediana do histórico local (mesmo lado de placa) ou o padrão."""
    b = ler_json(p("baterias", bateria_id + ".json"), {}) or {}
    exp = b.get("experimento", {})
    placas = len(exp.get("placas", [])) or 1
    lado = str(int(exp.get("lado") or 1000))
    ticks = (b.get("conclusao") or {}).get("ate_tick") or 100_000
    hist = []
    for l in open(p("registro", "tempos.jsonl"), encoding="utf-8") if os.path.exists(p("registro", "tempos.jsonl")) else []:
        try:
            d = json.loads(l)
        except json.JSONDecodeError:
            continue
        if str(d.get("lado")) == lado and d.get("maquina") == maquina(cfg) and d.get("us_por_placa_tick"):
            # normaliza para 1 núcleo
            hist.append(d["us_por_placa_tick"] * (d.get("nucleos") or 1))
    if hist:
        hist.sort()
        us_1nucleo = hist[len(hist) // 2]
    else:
        # o padrão foi medido no GitHub com 4 núcleos
        us_1nucleo = cfg["us_por_placa_tick_padrao"].get(lado, 2000) * 4
    seg = us_1nucleo * placas * ticks / 1e6 / max(1, min(nucleos_bateria, placas))
    return round(seg / 60 * cfg["margem_estimativa"], 1)


def nucleos_por_bateria(cfg):
    livres = max(1, (os.cpu_count() or 2) - cfg.get("reservar_nucleos", 0))
    return cfg["threads_por_bateria"] or max(1, livres // max(1, cfg["paralelo"]))


def no_windows(cfg):
    return cfg["ngu_placa"].lower().endswith(".exe")


def maquina(cfg):
    return "windows-local" if no_windows(cfg) else "pc-local"


def pasta_execucoes(cfg):
    return cfg.get("execucoes") or p("execucoes")


def caminho_para_exe(caminho, cfg):
    """O .exe do Windows recebe caminhos do Windows (wslpath -w)."""
    if not no_windows(cfg):
        return caminho
    try:
        return subprocess.run(["wslpath", "-w", caminho], capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return caminho


# --------------------------------------------------------------------------
# filas e baterias


def filas_pendentes():
    """Filas do plano do dia, na ordem; depois qualquer fila nova em filas/ ainda não rodada."""
    plano = ler_json(p("plano-do-dia.json"), {}) or {}
    ordem = [f for f in plano.get("filas", [])]
    for arq in sorted(glob.glob(p("filas", "F-*.json"))):
        fid = os.path.basename(arq)[:-5]
        if fid not in ordem:
            ordem.append(fid)
    feitas = set()
    for arq in glob.glob(p("filas", "estado", "*.json")):
        e = ler_json(arq, {}) or {}
        if e.get("status") in ("fechada", "pulada_hoje", "rodando"):
            if e.get("status") != "pulada_hoje" or e.get("dia") == hoje():
                feitas.add(os.path.basename(arq)[:-5])
    return [f for f in ordem if f not in feitas and os.path.exists(p("filas", f + ".json"))]


def iniciar_bateria(fila, bat, cfg, nucleos, limite_min):
    os.makedirs(pasta_execucoes(cfg), exist_ok=True)
    os.makedirs(p("dias", hoje(), "saidas"), exist_ok=True)
    marca = f"fila={fila['id']} rodada={fila.get('rodada', '')} bateria={bat}"
    onde = "Windows" if no_windows(cfg) else "WSL"
    args = [cfg["ngu_placa"], "rodar", caminho_para_exe(p("baterias", bat + ".json"), cfg),
            "--saida", caminho_para_exe(pasta_execucoes(cfg), cfg),
            "--threads", str(nucleos), "--limite-min", str(max(1, int(limite_min))),
            "--nota", f"PC local ({onde}, {nucleos} threads) · {marca}"]
    saida = open(p("dias", hoje(), "saidas", f"{fila['id']}-{bat}.txt"), "w", encoding="utf-8")
    proc = subprocess.Popen(args, stdout=saida, stderr=subprocess.STDOUT, cwd=LAB, start_new_session=True)
    diario("bateria_inicio", fila=fila["id"], bateria=bat, pid=proc.pid, threads=nucleos, limite_min=int(limite_min))
    return {"bateria": bat, "pid": proc.pid, "inicio": agora().isoformat(timespec="seconds"),
            "threads": nucleos, "marca": marca, "status": "rodando"}


def achar_log(marca, cfg):
    escolhido = None
    for m in glob.glob(os.path.join(pasta_execucoes(cfg), "*", "manifesto.json")):
        d = ler_json(m, {}) or {}
        if marca in (d.get("nota") or ""):
            escolhido = os.path.dirname(m)
    return escolhido


def registrar_tempo(item, pasta, cfg):
    man = ler_json(os.path.join(pasta, "manifesto.json"), {}) or {}
    b = ler_json(p("baterias", item["bateria"] + ".json"), {}) or {}
    placas = len(man.get("placas", [])) or 1
    ticks = man.get("ticks") or 0
    seg = man.get("segundos") or 0
    acrescentar(p("registro", "tempos.jsonl"), {
        "dia": hoje(), "bateria": item["bateria"], "maquina": maquina(cfg), "nucleos": item["threads"],
        "placas": placas, "lado": int((b.get("experimento") or {}).get("lado") or 0), "ticks": ticks,
        "segundos": round(seg), "encerrado_por": man.get("encerrado_por"),
        "us_por_placa_tick": round(seg / (placas * ticks) * 1e6 * item["threads"] / max(1, min(item["threads"], placas)), 1) if ticks else None,
    })


def fechar_fila(fila, est_fila, cfg):
    rodada = fila.get("rodada") or fila["id"]
    logs, faltando = [], []
    for item in est_fila["baterias"]:
        pasta = achar_log(item["marca"], cfg)
        if pasta:
            rel = os.path.relpath(pasta, LAB)
            if rel.startswith(".."):
                # saída no Windows: cópia em ~/laboratorio/execucoes para ir à branch laboratorio
                destino = p("execucoes", os.path.basename(pasta))
                if not os.path.exists(destino):
                    shutil.copytree(pasta, destino)
                rel = os.path.relpath(destino, LAB)
            logs.append({"bateria": item["bateria"], "pasta": rel})
            registrar_tempo(item, pasta, cfg)
        else:
            faltando.append(item["bateria"])
    destino = p("rodadas", rodada)
    os.makedirs(destino, exist_ok=True)
    with open(os.path.join(destino, "RODADA.md"), "w", encoding="utf-8") as f:
        f.write(f"# Rodada {rodada}\n\nFila {fila['id']} no PC local · fechada em {agora().isoformat(timespec='seconds')}\n\n")
        for l in logs:
            resumo = os.path.join(LAB, l["pasta"], "RESUMO.md")
            if os.path.exists(resumo):
                f.write(open(resumo, encoding="utf-8").read() + f"\n\nLog: `{l['pasta']}`\n\n")
        for b in faltando:
            f.write(f"## ❌ {b}\n\nSem log (o processo caiu antes de gravar).\n\n")
    gravar_json(os.path.join(destino, "PRONTO.json"), {
        "formato": 1, "rodada": rodada, "fila": fila["id"], "maquina": maquina(cfg),
        "commit": fila.get("commit"), "resultado": "success" if not faltando else "failure",
        "inicio": est_fila["inicio"], "fim": agora().isoformat(timespec="seconds"),
        "previsto_min": est_fila.get("previsto_min"),
        "real_min": round((agora() - dt.datetime.fromisoformat(est_fila["inicio"])).total_seconds() / 60, 1),
        "baterias": [i["bateria"] for i in est_fila["baterias"]], "logs": logs, "faltando": faltando,
    })
    est_fila["status"] = "fechada"
    est_fila["fim"] = agora().isoformat(timespec="seconds")
    diario("fila_fechada", fila=fila["id"], rodada=rodada, faltando=faltando)
    return rodada


# --------------------------------------------------------------------------
# Claude


def tokens_do_dia(com_chamadas=False):
    """Tokens da jornada em curso (desde a abertura); sem jornada, os do dia."""
    est = estado_do_dia() or {}
    desde = est.get("aberto")
    total, chamadas = 0, 0
    for l in open(p("hermes", "tokens.jsonl"), encoding="utf-8") if os.path.exists(p("hermes", "tokens.jsonl")) else []:
        try:
            d = json.loads(l)
        except json.JSONDecodeError:
            continue
        if desde and d.get("hora", "") >= desde or not desde and d.get("hora", "").startswith(hoje()):
            total += (d.get("tokens_entrada") or 0) + (d.get("tokens_saida") or 0)
            chamadas += 1
    return (total, chamadas) if com_chamadas else total


def chamar_claude(motivo, pauta, prompt, cfg, fila=None):
    if motivo != "fechamento" and os.path.exists(p("dias", hoje(), "COTA_ESGOTADA")):
        diario("claude_pulado", motivo=motivo, por="cota_esgotada")
        return None
    est = estado_do_dia()
    teto = cfg["teto_tokens_continuo"] if continuo(est) else cfg["teto_tokens_dia"]
    gasto, chamadas = tokens_do_dia(com_chamadas=True)
    # o fechamento sempre tem direito à sua chamada
    if motivo != "fechamento" and gasto >= teto:
        open(p("dias", hoje(), "COTA_ESGOTADA"), "w").close()
        diario("cota_esgotada", por="teto_tokens", teto=teto, gasto=gasto)
        return None
    if motivo != "fechamento" and continuo(est) and cfg["max_chamadas_claude"] and chamadas >= cfg["max_chamadas_claude"]:
        diario("claude_pulado", motivo=motivo, por="max_chamadas_claude", chamadas=chamadas)
        return None
    acrescentar(p("hermes", "conversa.jsonl"), {"hora": agora().isoformat(timespec="seconds"), "sentido": "secretario->claude",
                                                "motivo": motivo, "pauta": pauta, "texto": prompt})
    args = [cfg["claude"], "-p", prompt, "--output-format", "json",
            "--max-turns", str(cfg["claude_max_turns"]), "--allowedTools", cfg["claude_ferramentas"]]
    inicio = time.time()
    try:
        r = subprocess.run(args, cwd=LAB, capture_output=True, text=True, timeout=45 * 60)
        saida = json.loads(r.stdout or "{}")
    except (subprocess.TimeoutExpired, json.JSONDecodeError, FileNotFoundError) as e:
        diario("claude_erro", motivo=motivo, erro=str(e)[:300])
        return None
    texto = saida.get("result") or ""
    u = saida.get("usage") or {}
    if saida.get("is_error") and any(k in texto.lower() for k in ("limit", "quota", "cota")):
        open(p("dias", hoje(), "COTA_ESGOTADA"), "w").close()
        diario("cota_esgotada", por="claude", texto=texto[:300])
    acrescentar(p("hermes", "tokens.jsonl"), {
        "hora": agora().isoformat(timespec="seconds"), "sentido": "secretario->claude", "pauta": pauta,
        "motivo": motivo, "fila": fila, "tokens_entrada": u.get("input_tokens"), "tokens_saida": u.get("output_tokens"),
        "cache_leitura": u.get("cache_read_input_tokens"), "cache_escrita": u.get("cache_creation_input_tokens"),
        "custo_equivalente_usd": saida.get("total_cost_usd"), "cota": "assinatura",
        "turnos": saida.get("num_turns"), "segundos": round(time.time() - inicio), "sessao": saida.get("session_id"),
    })
    acrescentar(p("hermes", "conversa.jsonl"), {"hora": agora().isoformat(timespec="seconds"), "sentido": "claude->secretario",
                                                "motivo": motivo, "pauta": pauta, "texto": texto[:4000]})
    diario("claude_respondeu", motivo=motivo, turnos=saida.get("num_turns"))
    return texto


PROMPT_FILA = """Você é o Claude do laboratório do NGU, chamado pelo secretário no PC do Lopes.
A fila {fila} (rodada {rodada}) fechou às {hora}. Resultado: {resultado}. Previsto {prev} min, real {real} min.
Sobram {sobra} min até {ultimo} (nada começa depois disso).

Leia, nesta pasta: hermes/MANUAL_DO_HERMES.md, docs/LABORATORIO_ASSINCRONO.md, rodadas/{rodada}/,
o estudo em estudos/ e a taxonomia em taxonomia/.
Faça, nesta ordem:
1. Escreva relatorios/{rodada}.md no formato do LABORATORIO_ASSINCRONO.md.
2. Preencha veredito, selo e resultado no bloco taxonomia das baterias e rode taxonomia/classificar.py.
3. Rode python3 -I scripts/registrar_mundos.py . {rodada}.
4. Se a regra do estudo pedir outra rodada e ela couber no tempo que sobra, escreva as baterias novas em baterias/
   e a fila nova em filas/F-XXXX.json (com rodada, pauta, baterias e estimativa_min). O secretário começa sozinho.
Não mexa no motor, no app nem em baterias já rodadas. Responda em até 5 linhas: o que viu e o que vem agora."""

PROMPT_FECHAMENTO = """Você é o Claude do laboratório do NGU, chamado pelo secretário no PC do Lopes.
Fechamento da jornada {dia} ({janela}). Filas rodadas: {filas}. Tokens da jornada: {tokens}.
Leia hermes/diario.jsonl e hermes/tokens.jsonl (só as linhas desta jornada), relatorios/ e registro/.
Escreva {arquivo} em capítulos, um por pauta: milestone, o que rodou, o que vi, o que mudo e por quê,
fronteira do equilíbrio (mudança × controle, mundos que sobreviveram), quanto a pauta gastou de token.
Feche com "Próxima jornada": as filas que você deixou prontas em filas/ e o plano-do-dia.json.
Comece o relatório com um parágrafo para o Lopes ler ao acordar: o que a jornada respondeu, em 3 frases.
Responda com a primeira frase do relatório."""


# --------------------------------------------------------------------------
# comandos


def cmd_abrir(cfg, modo_continuo=False, parar_em=None):
    est = estado_do_dia()
    if est and est.get("aberto") and not est.get("fechado"):
        _, fim = limites(cfg, est)
        if agora() < fim:
            print(f"jornada {hoje()} já aberta (fecha em {fim.isoformat(timespec='minutes')})"); return
        cmd_fechar(cfg)  # jornada que passou da hora e ficou aberta
    if not modo_continuo and est and est.get("fechado") and hoje() == data_de_hoje() and not continuo(est):
        print("dia já aberto e fechado"); return
    # a jornada contínua tem pasta própria (AAAA-MM-DD-noite): não pisa no expediente do mesmo dia
    gravar_texto(p("dias", "ATUAL"), data_de_hoje() + ("-noite" if modo_continuo else ""))
    with open(p("EXPEDIENTE.lock"), "w") as f:
        f.write(agora().isoformat(timespec="seconds"))
    # relatório de um dia anterior que não saiu no fechamento
    for marca in glob.glob(p("dias", "*", "RELATORIO_PENDENTE")):
        dia = os.path.basename(os.path.dirname(marca))
        if dia == data_de_hoje() or dia == hoje():
            continue
        arq = f"relatorios/{'NOITE' if dia.endswith('-noite') else 'DIA'}-{dia[:10]}.md"
        chamar_claude("relatorio_atrasado", "dia", PROMPT_FECHAMENTO.format(
            dia=dia, filas="ver hermes/diario.jsonl", tokens="ver hermes/tokens.jsonl", arquivo=arq,
            janela="ver hermes/diario.jsonl"), cfg)
        if os.path.exists(p(arq)):
            os.remove(marca)
            diario("relatorio_atrasado_feito", dia=dia)
    plano = ler_json(p("plano-do-dia.json"), {}) or {}
    pend = filas_pendentes()
    novo = {"dia": hoje(), "aberto": agora().isoformat(timespec="seconds"), "filas": {}, "fechado": None,
            "modo": "continuo" if modo_continuo else "expediente"}
    if modo_continuo:
        novo["parar_em"] = proxima(parar_em or cfg["parar_em"], agora()).isoformat(timespec="seconds")
    gravar_estado(novo)
    diario("abertura", filas=pend, nucleos=os.cpu_count(), paralelo=cfg["paralelo"], modo=novo["modo"],
           parar_em=novo.get("parar_em"))
    titulo = "Iniciamos a jornada contínua" if modo_continuo else "Iniciamos o dia"
    linhas = [f"# {titulo} · {hoje()}", "", plano.get("resumo", "")]
    for f in pend:
        fila = ler_json(p("filas", f + ".json"), {}) or {}
        linhas.append(f"- {f} · {fila.get('pauta', '')} · {', '.join(fila.get('baterias', []))}")
    if not pend:
        linhas.append("Nenhuma fila pronta. O Claude monta a primeira quando for chamado.")
    ult, fim = limites(cfg, novo)
    linhas.append(f"\nÚltimo início às {ult.strftime('%H:%M')}, encerramento às {fim.strftime('%H:%M')}"
                  + (" (relatório da manhã logo depois)." if modo_continuo else "."))
    aviso("abertura", "\n".join(linhas) + "\n")
    cmd_ciclo(cfg)


def cmd_ciclo(cfg):
    est = estado_do_dia()
    if not est or not est.get("aberto") or est.get("fechado"):
        return
    n = agora()
    # 1. baterias que terminaram; filas que fecharam
    for fid, ef in est["filas"].items():
        if ef["status"] != "rodando":
            continue
        for item in ef["baterias"]:
            if item["status"] == "rodando" and not vivo(item["pid"]):
                item["status"] = "terminou"
                item["fim"] = n.isoformat(timespec="seconds")
                diario("bateria_fim", fila=fid, bateria=item["bateria"])
        pendentes = [b for b in ef["fila_baterias"] if b not in [i["bateria"] for i in ef["baterias"]]]
        rodando = [i for i in ef["baterias"] if i["status"] == "rodando"]
        if not rodando and not pendentes:
            fila = ler_json(p("filas", fid + ".json"), {}) or {}
            fila["id"] = fid
            rodada = fechar_fila(fila, ef, cfg)
            gravar_json(p("filas", "estado", fid + ".json"), {"status": "fechada", "dia": hoje(), "rodada": rodada})
            gravar_estado(est)
            sincronizar(cfg)
            pr = ler_json(p("rodadas", rodada, "PRONTO.json"), {})
            ult, _ = limites(cfg, est)
            sobra = max(0, int((ult - agora()).total_seconds() // 60))
            chamar_claude("fila_fechou", fila.get("pauta", "?"), PROMPT_FILA.format(
                fila=fid, rodada=rodada, hora=agora().strftime("%H:%M"), resultado=pr.get("resultado"),
                prev=pr.get("previsto_min"), real=pr.get("real_min"), sobra=sobra, ultimo=ult.strftime("%H:%M")), cfg, fid)
            sincronizar(cfg)
    gravar_estado(est)
    # 2. encerramento forçado (a jornada contínua fecha sozinha; o expediente, pelo timer das 19h)
    ult, fim = limites(cfg, est)
    if n >= fim:
        if continuo(est):
            cmd_fechar(cfg, forcar=True)
        return
    # 3. vagas: continuar filas abertas, depois abrir a próxima que caiba
    nuc = nucleos_por_bateria(cfg)
    rodando_total = sum(1 for ef in est["filas"].values() for i in ef["baterias"] if i["status"] == "rodando")
    vagas = cfg["paralelo"] - rodando_total
    limite_fim = fim - dt.timedelta(minutes=5)
    for fid, ef in est["filas"].items():
        if ef["status"] != "rodando":
            continue
        for bat in ef["fila_baterias"]:
            if vagas <= 0 or n >= ult:
                break
            if bat in [i["bateria"] for i in ef["baterias"]]:
                continue
            fila = ler_json(p("filas", fid + ".json"), {}) or {}
            fila["id"] = fid
            lim = (limite_fim - agora()).total_seconds() / 60
            ef["baterias"].append(iniciar_bateria(fila, bat, cfg, nuc, lim))
            vagas -= 1
    for fid in filas_pendentes():
        if vagas <= 0 or n >= ult:
            break
        fila = ler_json(p("filas", fid + ".json"), {}) or {}
        fila["id"] = fid
        bats = fila.get("baterias", [])
        faltam = [b for b in bats if not os.path.exists(p("baterias", b + ".json"))]
        if faltam:
            diario("fila_invalida", fila=fid, faltam=faltam)
            gravar_json(p("filas", "estado", fid + ".json"), {"status": "pulada_hoje", "dia": hoje(), "motivo": f"faltam {faltam}"})
            continue
        # estimativa: baterias em ondas de `paralelo`
        est_min = [estimar_min(b, cfg, nuc) for b in bats]
        ondas = [est_min[i:i + cfg["paralelo"]] for i in range(0, len(est_min), cfg["paralelo"])]
        previsto = round(sum(max(o) for o in ondas), 1) if ondas else 0
        if agora() + dt.timedelta(minutes=previsto) > ult:
            diario("fila_nao_cabe", fila=fid, previsto_min=previsto)
            gravar_json(p("filas", "estado", fid + ".json"), {"status": "pulada_hoje", "dia": hoje(), "previsto_min": previsto})
            continue
        ef = {"status": "rodando", "inicio": agora().isoformat(timespec="seconds"), "previsto_min": previsto,
              "fila_baterias": bats, "baterias": []}
        est["filas"][fid] = ef
        gravar_json(p("filas", "estado", fid + ".json"), {"status": "rodando", "dia": hoje()})
        diario("fila_inicio", fila=fid, rodada=fila.get("rodada"), previsto_min=previsto, baterias=bats)
        for bat in bats:
            if vagas <= 0:
                break
            lim = (limite_fim - agora()).total_seconds() / 60
            ef["baterias"].append(iniciar_bateria(fila, bat, cfg, nuc, lim))
            vagas -= 1
    gravar_estado(est)


def cmd_fechar(cfg, forcar=False):
    est = estado_do_dia()
    if not est or est.get("fechado"):
        return
    if continuo(est) and not forcar and agora() < limites(cfg, est)[1]:
        diario("fechar_ignorado", por="jornada_continua", parar_em=est.get("parar_em"))
        return
    # o que ainda roda: SIGINT para o ngu-placa gravar o log parcial; depois fecha as filas
    for ef in est["filas"].values():
        for i in ef["baterias"]:
            if i["status"] == "rodando" and vivo(i["pid"]):
                try:
                    os.killpg(i["pid"], signal.SIGINT)
                except OSError:
                    pass
                diario("bateria_interrompida", bateria=i["bateria"], por="encerramento")
    time.sleep(20)
    cmd_ciclo_fechamento(est, cfg)
    filas = list(est["filas"].keys())
    noite = continuo(est)
    rel = f"relatorios/{'NOITE' if noite else 'DIA'}-{hoje()[:10]}.md"
    janela = f"{est['aberto'][:16]} até {agora().isoformat(timespec='minutes')}"
    texto = chamar_claude("fechamento", "dia", PROMPT_FECHAMENTO.format(
        dia=hoje(), filas=", ".join(filas) or "nenhuma", tokens=tokens_do_dia(), arquivo=rel, janela=janela), cfg)
    est["fechado"] = agora().isoformat(timespec="seconds")
    gravar_estado(est)
    try:
        os.remove(p("EXPEDIENTE.lock"))
    except FileNotFoundError:
        pass
    nome = "relatorio-da-manha" if noite else "fechamento"
    titulo = "Relatório da manhã" if noite else "Fechamos o dia"
    if texto is None or not os.path.exists(p(rel)):
        aviso(nome, f"# {titulo} · {hoje()}\n\nO relatório sai na próxima abertura "
                    f"(o Claude não respondeu a tempo ou a cota acabou). Filas: {', '.join(filas) or 'nenhuma'}.\n")
        open(p("dias", hoje(), "RELATORIO_PENDENTE"), "w").close()
    else:
        aviso(nome, f"# {titulo} · {hoje()}\n\n{texto.strip()}\n\nRelatório: {rel}\n")
    diario("fechamento", filas=filas, tokens=tokens_do_dia(), modo=est.get("modo"))
    sincronizar(cfg)
    try:
        os.remove(p("dias", "ATUAL"))
    except FileNotFoundError:
        pass


def cmd_ciclo_fechamento(est, cfg):
    for ef in est["filas"].values():
        for i in ef["baterias"]:
            if i["status"] == "rodando":
                i["status"] = "terminou"
    for fid, ef in est["filas"].items():
        if ef["status"] == "rodando":
            fila = ler_json(p("filas", fid + ".json"), {}) or {}
            fila["id"] = fid
            # baterias que nem começaram ficam para amanhã
            ef["fila_baterias"] = [i["bateria"] for i in ef["baterias"]]
            rodada = fechar_fila(fila, ef, cfg)
            gravar_json(p("filas", "estado", fid + ".json"), {"status": "fechada", "dia": hoje(), "rodada": rodada, "parcial": True})
    gravar_estado(est)


def sincronizar(cfg):
    """Espelho dos relatórios no Windows e, se for um clone, commit + push na branch laboratorio."""
    esp = cfg.get("espelho")
    if esp and os.path.isdir(os.path.dirname(esp.rstrip("/"))):
        os.makedirs(esp, exist_ok=True)
        for arq in glob.glob(p("relatorios", "*.md")) + glob.glob(p("avisos", "*.md")):
            shutil.copy2(arq, esp)
    if cfg.get("git") and os.path.isdir(p(".git")):
        def g(*a):
            return subprocess.run(["git", *a], cwd=LAB, capture_output=True, text=True)
        g("add", "-A", "rodadas", "relatorios", "registro", "execucoes", "baterias", "filas", "taxonomia", "hermes", "avisos")
        if g("diff", "--cached", "--quiet").returncode != 0:
            g("commit", "-q", "-m", f"Secretário: {agora().isoformat(timespec='minutes')}")
            g("push", "-q", "origin", "HEAD:laboratorio")


def cmd_estado(cfg):
    est = estado_do_dia() or {}
    print(json.dumps(est, ensure_ascii=False, indent=2))
    print("pendentes:", filas_pendentes())
    print("tokens hoje:", tokens_do_dia())


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in ("abrir", "ciclo", "fechar", "estado"):
        print(__doc__); return 1
    cfg = config()
    # V13.6.7: piso de 1 bateria por vez quando a máquina tem poucos núcleos.
    if (os.cpu_count() or 1) < 4:
        cfg["paralelo"] = 1
    os.makedirs(LAB, exist_ok=True)
    lock = p(".secretario.lock")
    import fcntl
    with open(lock, "w") as f:
        try:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return 0  # outro ciclo ainda está rodando
        if sys.argv[1] == "abrir":
            a = sys.argv[2:]
            parar = a[a.index("--parar-em") + 1] if "--parar-em" in a else None
            cmd_abrir(cfg, modo_continuo="--continuo" in a, parar_em=parar)
        else:
            {"ciclo": cmd_ciclo, "fechar": cmd_fechar, "estado": cmd_estado}[sys.argv[1]](cfg)
    return 0


if __name__ == "__main__":
    sys.exit(main())
