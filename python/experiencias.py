"""Sugestões para o atendimento e formatação do histórico profissional."""

import re
from dataclasses import dataclass

PRESETS = {
    "Auxiliar de cozinha": (
        "Lavagem, corte e porcionamento de ingredientes antes do preparo das refeições.",
        "Higienização de utensílios e bancadas ao final do serviço para deixar a cozinha pronta para o próximo uso.",
        "Organização de recipientes e alimentos de acordo com a ordem de preparo ou distribuição.",
    ),
    "Auxiliar de limpeza": (
        "Limpeza de pisos, superfícies e sanitários para preparar os ambientes para o próximo uso.",
        "Separação de materiais de limpeza por tipo de superfície e guarda dos produtos após o serviço.",
        "Recolhimento de resíduos e organização do local após eventos ou durante a rotina de limpeza.",
    ),
    "Atendimento e vendas": (
        "Atendimento ao público com informações sobre produtos, preços ou disponibilidade.",
        "Reposição e organização dos itens expostos para facilitar a escolha dos clientes.",
        "Separação dos itens de cada pedido e conferência antes da entrega ou retirada.",
    ),
    "Estoque e logística": (
        "Conferência de tipos e quantidades dos itens recebidos a partir de listas ou pedidos.",
        "Separação e identificação de lotes para facilitar a localização e a retirada dos materiais.",
        "Apoio na movimentação dos itens entre a área de recebimento, o estoque e a área de retirada.",
    ),
    "Ajudante de obras": (
        "Separação e movimentação dos insumos conforme a etapa da obra ou da reforma.",
        "Preparo de materiais sob orientação da equipe responsável e disponibilização no local de uso.",
        "Organização de ferramentas e limpeza do espaço ao fim do serviço.",
    ),
    "Cuidados e apoio domiciliar": (
        "Acompanhamento em atividades da rotina, como caminhadas curtas ou deslocamentos dentro de casa.",
        "Separação de roupas e itens de uso diário para facilitar a organização da rotina.",
        "Preparo e organização das refeições conforme as preferências e os horários combinados.",
    ),
    "Indústria e produção": (
        "Separação de componentes por tipo e organização dos materiais antes da montagem.",
        "Montagem de kits e embalagem de produtos de acordo com as instruções da equipe.",
        "Conferência visual de peças e etiquetas antes de encaminhar os itens para a embalagem.",
    ),
    "Serviços gerais": (
        "Organização de mesas, cadeiras e materiais para preparar os espaços para atividades ou eventos.",
        "Separação dos materiais por sala ou atividade e conferência dos itens ao final do uso.",
        "Apoio na conservação das áreas de uso comum e guarda dos materiais para o próximo atendimento.",
    ),
    "Recepção e apoio administrativo": (
        "Recepção de visitantes e orientação sobre horários, locais ou pessoas responsáveis pelo atendimento.",
        "Atendimento de ligações e registro de recados para a equipe que daria continuidade.",
        "Organização de documentos, inscrições ou agendamentos para facilitar a consulta da equipe.",
    ),
    "Jardinagem e áreas verdes": (
        "Preparo da terra e dos canteiros antes do plantio de mudas.",
        "Rega e acompanhamento das plantas conforme a rotina de manutenção do espaço.",
        "Limpeza e guarda de ferramentas para o próximo dia de trabalho ou mutirão.",
    ),
    "Coleta e triagem de recicláveis": (
        "Coleta e separação de papel, plástico, vidro ou metal por tipo para preparar lotes de recicláveis.",
        "Identificação e organização dos lotes na área de retirada para facilitar a conferência.",
        "Preparação dos materiais para encaminhamento a pontos de coleta ou cooperativas, conforme a rotina do local.",
    ),
}

CONTEXTOS = (
    "Trabalho por conta própria",
    "Trabalho eventual (bico)",
    "Cooperativa ou associação",
    "Atividade comunitária",
    "Voluntariado",
    "Apoio familiar",
    "Emprego formal",
)

MESES = (
    "Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho",
    "Julho", "Agosto", "Setembro", "Outubro", "Novembro", "Dezembro",
)
ABREVIACOES = tuple(mes[:3].lower() for mes in MESES)
MES = "|".join(sorted({*ABREVIACOES, *(mes.lower() for mes in MESES)}, key=len, reverse=True))
DATA = rf"(?:(?:{MES}|0[1-9]|1[0-2])\.?\s*/\s*)?[1-9][0-9]{{3}}"
INTERVALO = re.compile(rf"({DATA})\s*(?:-|–|—|\ba\b|\baté\b)\s*({DATA}|atual)", re.I)
DATA_AVULSA = re.compile(rf"(?:(início em|até|desde)\s+)?({DATA})", re.I)
CONTEXTO_CONHECIDO = {item.casefold() for item in (*CONTEXTOS, "Trabalho informal")}


def componentes_data(valor):
    mes, separador, ano = valor.lower().partition("/")
    if not separador:
        return int(mes), None
    mes = mes.strip().rstrip(".")
    indice = int(mes) if mes.isdigit() else ABREVIACOES.index(mes[:3]) + 1
    return int(ano), indice


def data_exibida(data):
    ano, mes = data
    return f"{ABREVIACOES[mes - 1]}/{ano}" if mes else str(ano)


def normalizar_periodo(periodo):
    periodo = periodo.strip()
    intervalo = INTERVALO.fullmatch(periodo)
    if intervalo:
        inicio, fim = intervalo.groups()
        data_inicio = componentes_data(inicio)
        if fim.casefold() == "atual":
            return f"{data_exibida(data_inicio)} - atual"
        data_fim = componentes_data(fim)
        if (data_fim[0], data_fim[1] or 12) < (data_inicio[0], data_inicio[1] or 1):
            raise ValueError("O fim do período deve ser igual ou posterior ao início.")
        return f"{data_exibida(data_inicio)} - {data_exibida(data_fim)}"
    unica = DATA_AVULSA.fullmatch(periodo)
    if unica:
        descricao, data = unica.groups()
        return " ".join(filter(None, (descricao.lower() if descricao else "", data_exibida(componentes_data(data)))))
    return periodo


def parece_periodo(valor):
    texto = valor.casefold()
    return bool(
        INTERVALO.fullmatch(texto) or DATA_AVULSA.fullmatch(texto)
        or texto in {"atual", "atividade atual"}
        or (texto.startswith(("fins de semana", "fim de semana", "durante ", "aproximadamente "))
            and re.search(r"\b[1-9][0-9]{3}\b", texto))
    )


def formatar_periodo(ano_inicio, mes_inicio, ano_fim, mes_fim, atual=False):
    if (mes_inicio and not ano_inicio) or (mes_fim and not ano_fim and not atual):
        raise ValueError("Selecione o ano correspondente ao mês informado.")
    inicio_texto = f"{mes_inicio[:3].lower()}/{ano_inicio}" if mes_inicio else ano_inicio
    fim_texto = "atual" if atual else (f"{mes_fim[:3].lower()}/{ano_fim}" if mes_fim else ano_fim)
    if inicio_texto and fim_texto:
        return normalizar_periodo(f"{inicio_texto} - {fim_texto}")
    if inicio_texto:
        return f"início em {inicio_texto}"
    if fim_texto:
        return "Atividade atual" if atual else f"até {fim_texto}"
    return ""


def formatar_experiencia(atividade, local, periodo, tarefas, *, contexto=""):
    atividade = atividade.strip()
    if not atividade:
        raise ValueError("Informe a atividade realizada.")
    organizacao = local.strip()
    if parece_periodo(organizacao) or organizacao.casefold() in CONTEXTO_CONHECIDO:
        organizacao = f"Organização: {organizacao}"
    periodo = normalizar_periodo(periodo)
    if periodo and not parece_periodo(periodo):
        periodo = f"Período: {periodo}"
    linhas = [" | ".join(filter(None, (atividade, contexto.strip(), organizacao, periodo)))]
    for tarefa in tarefas.splitlines():
        tarefa = tarefa.lstrip(" -•\t").rstrip()
        if tarefa:
            linhas.append(f"- {tarefa}")
    return "\n".join(linhas)


_ACOES = {
    "Separação de": ("separava", "separei", "separo", "separar"),
    "Coleta de": ("coletava", "coletei", "coleto", "coletar", "recolhia", "recolhi", "recolho", "recolher"),
    "Organização de": ("organizava", "organizei", "organizo", "organizar"),
    "Limpeza de": ("limpava", "limpei", "limpo", "limpar"),
    "Preparo de": ("preparava", "preparei", "preparo", "preparar"),
    "Conferência de": ("conferia", "conferi", "confiro", "conferir"),
    "Entrega de": ("entregava", "entreguei", "entrego", "entregar"),
    "Montagem de": ("montava", "montei", "monto", "montar"),
    "Distribuição de": ("distribuía", "distribuí", "distribuo", "distribuir"),
    "Reposição de": ("repunha", "repus", "reponho", "repor"),
    "Cuidado de": ("cuidava", "cuidei", "cuido", "cuidar"),
    "Atendimento a": ("atendia", "atendi", "atendo", "atender"),
}
_ACAO_POR_VERBO = {verbo: acao for acao, verbos in _ACOES.items() for verbo in verbos}
_CONTRACOES = {
    ("de", "o"): "do", ("de", "a"): "da", ("de", "os"): "dos", ("de", "as"): "das",
    ("a", "o"): "ao", ("a", "a"): "à", ("a", "os"): "aos", ("a", "as"): "às",
}


def frase_da_entrevista(acao, materiais="", finalidade=""):
    acao, materiais, finalidade = (" ".join(valor.split()).strip(" .!?") for valor in (acao, materiais, finalidade))
    if not acao:
        raise ValueError("Conte o que a pessoa fazia para montar uma frase.")
    verbo, _, complemento = re.sub(r"^eu\s+", "", acao, flags=re.I).partition(" ")
    if complemento and verbo.casefold() in _ACAO_POR_VERBO:
        substantivo, preposicao = _ACAO_POR_VERBO[verbo.casefold()].rsplit(" ", 1)
        primeira, _, resto = complemento.partition(" ")
        contracao = _CONTRACOES.get((preposicao, primeira.casefold()))
        if contracao and resto:
            acao = f"{substantivo} {contracao} {resto}"
        elif primeira.casefold() in {preposicao, "do", "da", "dos", "das", "ao", "à", "aos", "às"}:
            acao = f"{substantivo} {complemento}"
        else:
            acao = f"{substantivo} {preposicao} {complemento}"
    if materiais:
        acao += " com " + re.sub(r"^com\s+", "", materiais, flags=re.I)
    if finalidade:
        acao += " para " + re.sub(r"^para\s+", "", finalidade, flags=re.I)
    return acao[0].upper() + acao[1:] + "."


def blocos_experiencias(valor):
    return (bloco.strip() for bloco in re.split(r"\n\s*\n", valor.strip()) if bloco.strip())


@dataclass
class Experiencia:
    atividade: str
    organizacao: str
    contexto: str
    periodo: str
    linhas: list[str]


def ler_experiencias(valor):
    for bloco in blocos_experiencias(valor):
        linhas = [linha.strip() for linha in bloco.splitlines() if linha.strip()]
        if not linhas:
            continue
        cabecalho, *tarefas = linhas
        if " | " not in cabecalho and len(linhas) > 1 and not tarefas[0].startswith(("- ", "• ")):
            yield Experiencia("", "", "", "", linhas)
            continue
        atividade, *detalhes = cabecalho.split(" | ")
        contexto = ""
        periodo = ""
        if detalhes and detalhes[0].casefold() in CONTEXTO_CONHECIDO:
            contexto = detalhes.pop(0)
        if detalhes and (parece_periodo(detalhes[-1]) or detalhes[-1].startswith("Período: ")):
            periodo = detalhes.pop().removeprefix("Período: ")
            try:
                periodo = normalizar_periodo(periodo)
            except ValueError:
                pass  # Preserva o período original de cadastros antigos.
        yield Experiencia(atividade, " | ".join(detalhes).removeprefix("Organização: "), contexto, periodo, tarefas)
