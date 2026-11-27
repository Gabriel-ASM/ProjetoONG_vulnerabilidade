use crate::dominio::{Resultado, caixa, linhas, palavras_em_linha};
use crate::presets::{ACOES, CONTEXTOS, MESES};
use regex::Regex;
use std::sync::LazyLock;

const ABREVIACOES: &[&str] = &[
    "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
];

static RE_DATAS: LazyLock<(Regex, Regex)> = LazyLock::new(|| {
    let meses = MESES
        .iter()
        .map(|mes| mes.to_lowercase())
        .chain(ABREVIACOES.iter().map(ToString::to_string))
        .collect::<Vec<_>>()
        .join("|");
    let data = format!(r"(?:(?:{meses}|[0-9]{{1,2}})\.?\s*/\s*)?[1-9][0-9]{{3}}");
    (
        Regex::new(&format!(
            r"(?i)\A({data})\s*(?:-|–|—|\ba\b|\baté\b)\s*({data}|atual)\z"
        ))
        .unwrap(),
        Regex::new(&format!(r"(?i)\A(?:(início em|até|desde)\s+)?({data})\z")).unwrap(),
    )
});
static RE_ANO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[1-9][0-9]{3}\b").unwrap());
static RE_BLOCOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n\s*\n").unwrap());

fn componentes(valor: &str) -> Resultado<(u16, Option<usize>)> {
    match valor.split_once('/') {
        Some((mes, ano)) => {
            let mes = caixa(mes.trim().trim_end_matches('.'));
            let indice = mes.parse::<usize>().ok().unwrap_or_else(|| {
                ABREVIACOES
                    .iter()
                    .position(|abreviacao| mes.starts_with(abreviacao))
                    .unwrap()
                    + 1
            });
            if !(1..=12).contains(&indice) {
                return Err("Confira o mês do período. Use um mês de 1 a 12, como 07/2024.".into());
            }
            Ok((ano.trim().parse().unwrap(), Some(indice)))
        }
        None => Ok((valor.parse().unwrap(), None)),
    }
}

fn exibir((ano, mes): (u16, Option<usize>)) -> String {
    match mes {
        Some(mes) => format!("{}/{ano}", ABREVIACOES[mes - 1]),
        None => ano.to_string(),
    }
}

pub fn normalizar_periodo(periodo: &str) -> Resultado<String> {
    let periodo = periodo.trim();
    let (intervalo, data_avulsa) = &*RE_DATAS;
    if let Some(partes) = intervalo.captures(periodo) {
        let inicio = componentes(&partes[1])?;
        if partes[2].eq_ignore_ascii_case("atual") {
            return Ok(format!("{} - atual", exibir(inicio)));
        }
        let fim = componentes(&partes[2])?;
        if (fim.0, fim.1.unwrap_or(12)) < (inicio.0, inicio.1.unwrap_or(1)) {
            return Err("O fim do período deve ser igual ou posterior ao início.".into());
        }
        return Ok(format!("{} - {}", exibir(inicio), exibir(fim)));
    }
    if let Some(partes) = data_avulsa.captures(periodo) {
        let data = exibir(componentes(&partes[2])?);
        return Ok(partes.get(1).map_or_else(
            || data.clone(),
            |descricao| format!("{} {data}", descricao.as_str().to_lowercase()),
        ));
    }
    Ok(periodo.to_owned())
}

/// Data de um período: ano e, se houver, o mês (1 a 12).
pub type Data = (u16, Option<usize>);

/// Período decomposto para os seletores de mês e ano.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PeriodoMenus {
    pub inicio: Option<Data>,
    pub fim: Option<Data>,
    pub atual: bool,
}

/// Decompõe os períodos gerados por [`formatar_periodo`]. Períodos descritivos,
/// como “Fins de semana em 2024”, retornam `None` e continuam como texto livre.
pub fn decompor_periodo(periodo: &str) -> Option<PeriodoMenus> {
    let periodo = periodo.trim();
    if periodo.is_empty() {
        return Some(PeriodoMenus::default());
    }
    if caixa(periodo) == caixa("Atividade atual") {
        return Some(PeriodoMenus {
            atual: true,
            ..PeriodoMenus::default()
        });
    }
    let (intervalo, data_avulsa) = &*RE_DATAS;
    if let Some(partes) = intervalo.captures(periodo) {
        let inicio = Some(componentes(&partes[1]).ok()?);
        if partes[2].eq_ignore_ascii_case("atual") {
            return Some(PeriodoMenus {
                inicio,
                fim: None,
                atual: true,
            });
        }
        return Some(PeriodoMenus {
            inicio,
            fim: Some(componentes(&partes[2]).ok()?),
            atual: false,
        });
    }
    let partes = data_avulsa.captures(periodo)?;
    let data = Some(componentes(&partes[2]).ok()?);
    match partes.get(1).map(|descricao| caixa(descricao.as_str())) {
        Some(descricao) if descricao == caixa("até") => Some(PeriodoMenus {
            fim: data,
            ..PeriodoMenus::default()
        }),
        Some(_) => Some(PeriodoMenus {
            inicio: data,
            ..PeriodoMenus::default()
        }),
        None => None,
    }
}

/// Campos de uma experiência registrada, prontos para edição no assistente.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PartesExperiencia {
    pub atividade: String,
    pub organizacao: String,
    pub contexto: String,
    pub periodo: String,
    pub tarefas: String,
}

pub fn partes_da_experiencia(bloco: &str) -> PartesExperiencia {
    let Some(experiencia) = ler_experiencias(bloco).next() else {
        return PartesExperiencia::default();
    };
    let mut linhas = experiencia
        .linhas
        .iter()
        .map(|linha| linha.trim_start_matches(['-', '•', ' ', '\t']).trim());
    let atividade = if experiencia.atividade.is_empty() {
        linhas.next().unwrap_or_default()
    } else {
        experiencia.atividade
    };
    PartesExperiencia {
        atividade: atividade.to_owned(),
        organizacao: experiencia.organizacao,
        contexto: experiencia.contexto.to_owned(),
        periodo: experiencia.periodo,
        tarefas: linhas
            .filter(|linha| !linha.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn parece_periodo(texto: &str) -> bool {
    let texto = caixa(texto);
    let (intervalo, data_avulsa) = &*RE_DATAS;
    intervalo.is_match(&texto)
        || data_avulsa.is_match(&texto)
        || matches!(texto.as_str(), "atual" | "atividade atual")
        || ([
            "fins de semana",
            "fim de semana",
            "durante ",
            "aproximadamente ",
        ]
        .iter()
        .any(|inicio| texto.starts_with(inicio))
            && RE_ANO.is_match(&texto))
}

pub fn formatar_periodo(
    ano_inicio: &str,
    mes_inicio: &str,
    ano_fim: &str,
    mes_fim: &str,
    atual: bool,
) -> Resultado<String> {
    if (!mes_inicio.is_empty() && ano_inicio.is_empty())
        || (!mes_fim.is_empty() && ano_fim.is_empty() && !atual)
    {
        return Err("Selecione o ano correspondente ao mês informado.".into());
    }
    let data = |ano: &str, mes: &str| {
        if mes.is_empty() {
            ano.to_owned()
        } else {
            let abreviacao: String = mes.chars().take(3).flat_map(char::to_lowercase).collect();
            format!("{abreviacao}/{ano}")
        }
    };
    let inicio = data(ano_inicio, mes_inicio);
    let fim = if atual {
        "atual".into()
    } else {
        data(ano_fim, mes_fim)
    };
    match (inicio.is_empty(), fim.is_empty()) {
        (false, false) => normalizar_periodo(&format!("{inicio} - {fim}")),
        (false, true) => Ok(format!("início em {inicio}")),
        (true, false) if atual => Ok("Atividade atual".into()),
        (true, false) => Ok(format!("até {fim}")),
        (true, true) => Ok(String::new()),
    }
}

fn contexto_conhecido(contexto: &str) -> bool {
    let contexto = caixa(contexto);
    contexto == "trabalho informal" || CONTEXTOS.iter().any(|valor| caixa(valor) == contexto)
}

pub fn formatar_experiencia(
    atividade: &str,
    local: &str,
    periodo: &str,
    tarefas: &str,
    contexto: &str,
) -> Resultado<String> {
    let atividade = atividade.trim();
    if atividade.is_empty() {
        return Err("Informe a atividade realizada.".into());
    }
    let local = local.trim();
    let organizacao = if parece_periodo(local) || contexto_conhecido(local) {
        format!("Organização: {local}")
    } else {
        local.to_owned()
    };
    let periodo = normalizar_periodo(periodo)?;
    let periodo = if !periodo.is_empty() && !parece_periodo(&periodo) {
        format!("Período: {periodo}")
    } else {
        periodo
    };
    let mut texto = [atividade, contexto.trim(), &organizacao, &periodo]
        .into_iter()
        .filter(|valor| !valor.is_empty())
        .collect::<Vec<_>>()
        .join(" | ");
    for tarefa in linhas(tarefas) {
        let tarefa = tarefa.trim_start_matches([' ', '-', '•', '\t']).trim_end();
        if !tarefa.is_empty() {
            texto.push_str("\n- ");
            texto.push_str(tarefa);
        }
    }
    Ok(texto)
}

pub fn frase_da_entrevista(acao: &str, materiais: &str, finalidade: &str) -> Resultado<String> {
    fn limpar(valor: &str) -> String {
        palavras_em_linha(valor)
            .trim_matches([' ', '.', '!', '?'])
            .to_owned()
    }
    fn sem_prefixo<'a>(texto: &'a str, prefixo: &str) -> &'a str {
        match texto.split_once(' ') {
            Some((inicio, resto)) if caixa(inicio) == prefixo => resto,
            _ => texto,
        }
    }

    let mut acao = limpar(acao);
    if acao.is_empty() {
        return Err("Conte o que a pessoa fazia para montar uma frase.".into());
    }
    if let Some((verbo, complemento)) = sem_prefixo(&acao, "eu").split_once(' ')
        && let Some((nome, _)) = ACOES
            .iter()
            .find(|(_, verbos)| verbos.contains(&caixa(verbo).as_str()))
    {
        let (substantivo, preposicao) = nome.rsplit_once(' ').unwrap();
        let (primeira, resto) = complemento.split_once(' ').unwrap_or((complemento, ""));
        let primeira = caixa(primeira);
        let contracao = match (preposicao, primeira.as_str()) {
            ("de", "o") => "do",
            ("de", "a") => "da",
            ("de", "os") => "dos",
            ("de", "as") => "das",
            ("a", "o") => "ao",
            ("a", "a") => "à",
            ("a", "os") => "aos",
            ("a", "as") => "às",
            _ => "",
        };
        acao = if !contracao.is_empty() && !resto.is_empty() {
            format!("{substantivo} {contracao} {resto}")
        } else if primeira == preposicao
            || matches!(
                primeira.as_str(),
                "do" | "da" | "dos" | "das" | "ao" | "à" | "aos" | "às"
            )
        {
            format!("{substantivo} {complemento}")
        } else {
            format!("{substantivo} {preposicao} {complemento}")
        };
    }
    for (valor, prefixo) in [(materiais, "com"), (finalidade, "para")] {
        let valor = limpar(valor);
        if !valor.is_empty() {
            acao.push(' ');
            acao.push_str(prefixo);
            acao.push(' ');
            acao.push_str(sem_prefixo(&valor, prefixo));
        }
    }
    let primeira = acao.chars().next().unwrap();
    Ok(primeira
        .to_uppercase()
        .chain(acao[primeira.len_utf8()..].chars())
        .chain(['.'])
        .collect())
}

pub fn blocos_experiencias(valor: &str) -> impl Iterator<Item = &str> {
    RE_BLOCOS
        .split(valor.trim())
        .map(str::trim)
        .filter(|bloco| !bloco.is_empty())
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Experiencia<'a> {
    pub atividade: &'a str,
    pub organizacao: String,
    pub contexto: &'a str,
    pub periodo: String,
    pub linhas: Vec<&'a str>,
}

pub fn ler_experiencias(valor: &str) -> impl Iterator<Item = Experiencia<'_>> {
    blocos_experiencias(valor).filter_map(|bloco| {
        let mut linhas: Vec<_> = linhas(bloco)
            .map(str::trim)
            .filter(|linha| !linha.is_empty())
            .collect();
        let &cabecalho = linhas.first()?;
        if !cabecalho.contains(" | ")
            && linhas
                .get(1)
                .is_some_and(|tarefa| !tarefa.starts_with("- ") && !tarefa.starts_with("• "))
        {
            return Some(Experiencia {
                linhas,
                ..Experiencia::default()
            });
        }
        let mut colunas = cabecalho.split(" | ");
        let atividade = colunas.next().unwrap();
        let mut detalhes: Vec<_> = colunas.collect();
        let contexto = detalhes
            .first()
            .filter(|texto| contexto_conhecido(texto))
            .map_or("", |_| detalhes[0]);
        if !contexto.is_empty() {
            detalhes.remove(0);
        }
        let periodo = if detalhes
            .last()
            .is_some_and(|texto| parece_periodo(texto) || texto.starts_with("Período: "))
        {
            let texto = detalhes.pop().unwrap();
            let texto = texto.strip_prefix("Período: ").unwrap_or(texto);
            normalizar_periodo(texto).unwrap_or_else(|_| texto.to_owned())
        } else {
            String::new()
        };
        let organizacao = detalhes.join(" | ");
        let organizacao = organizacao
            .strip_prefix("Organização: ")
            .unwrap_or(&organizacao)
            .to_owned();
        linhas.remove(0);
        Some(Experiencia {
            atividade,
            organizacao,
            contexto,
            periodo,
            linhas,
        })
    })
}
