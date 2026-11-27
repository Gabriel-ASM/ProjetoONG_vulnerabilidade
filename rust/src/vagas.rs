use crate::dominio::{Candidato, Resultado, caixa, linhas, palavras_em_linha};
use crate::experiencias::{blocos_experiencias, ler_experiencias};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use unicode_normalization::{UnicodeNormalization, char::canonical_combining_class};

static PALAVRAS_COMUNS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    "aos aquelas aqueles algo alguma algum anos aquele aquela assim atividade candidato cargo
    com como companhia contra cada das demais desde dos durante ela elas ele eles empresa entre era essa esse
    esta estar este experiencia fazer feita feito faz foi foram hora isso isto mais menos mesma mesmo
    minha meu muito muita nao nos nossa nosso onde outra outro para pela pelas pelo pelos permite
    pois possui precisa previsto profissional qual quando que quem requisito responsavel sao seis
    sera ser seu seus sobre sua suas tambem tem tenha ter tipo toda todo uma uns usado vaga"
        .split_whitespace().collect()
});

fn chave_palavra(palavra: &str) -> String {
    let mut valor: String = caixa(palavra)
        .nfd()
        .filter(|&letra| canonical_combining_class(letra) == 0)
        .collect();
    if valor.chars().count() >= 5 {
        for (plural, singular) in [("oes", "ao"), ("ais", "al"), ("eis", "el"), ("ois", "ol")] {
            if valor.ends_with(plural) {
                valor.truncate(valor.len() - plural.len());
                valor.push_str(singular);
                return valor;
            }
        }
        if valor.ends_with('s') {
            valor.pop();
        }
    }
    valor
}

fn palavras_relevantes(texto: &str) -> impl Iterator<Item = (String, &str)> {
    static PALAVRAS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\p{L}\p{Nl}\p{No}]+").unwrap());
    PALAVRAS.find_iter(texto).filter_map(|resultado| {
        let palavra = resultado.as_str();
        let chave = chave_palavra(palavra);
        (chave.chars().count() >= 3 && !PALAVRAS_COMUNS.contains(chave.as_str()))
            .then_some((chave, palavra))
    })
}

pub fn cargo_para_vaga(cargo: &str) -> Resultado<String> {
    static INVISIVEL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[[\p{C}\p{Z}]&&[^ ]]").unwrap());
    let cargo = palavras_em_linha(cargo);
    if cargo.is_empty() || cargo.chars().count() > 135 || INVISIVEL.is_match(&cargo) {
        return Err("Informe o cargo da vaga em até 135 caracteres.".into());
    }
    Ok(cargo)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sugestao {
    pub texto: String,
    pub termos: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VersaoVaga {
    pub cargo: String,
    pub experiencias: Vec<String>,
    pub habilidades: Vec<String>,
}

impl VersaoVaga {
    pub fn aplicar(&self, cadastro: &Candidato) -> Candidato {
        let experiencias: HashSet<_> = blocos_experiencias(&cadastro.experiencias).collect();
        let habilidades: HashSet<_> = linhas_habilidades(cadastro).collect();
        let selecionar = |itens: &[String], disponiveis: HashSet<&str>, separador| {
            itens
                .iter()
                .map(String::as_str)
                .filter(|texto| disponiveis.contains(texto))
                .collect::<Vec<_>>()
                .join(separador)
        };
        Candidato {
            objetivo: self.cargo.clone(),
            experiencias: selecionar(&self.experiencias, experiencias, "\n\n"),
            competencias: selecionar(&self.habilidades, habilidades, "\n"),
            ..cadastro.clone()
        }
    }
}

fn linhas_habilidades(cadastro: &Candidato) -> impl Iterator<Item = &str> {
    linhas(&cadastro.competencias)
        .map(str::trim)
        .filter(|linha| !linha.is_empty())
}

pub fn comparar_com_vaga(cadastro: &Candidato, anuncio: &str) -> [Vec<Sugestao>; 2] {
    let anuncio: HashMap<_, _> = palavras_relevantes(anuncio).collect();
    let sugerir = |texto: &str, evidencia: &str| {
        let mut vistos = HashSet::new();
        let termos = palavras_relevantes(evidencia)
            .filter_map(|(chave, _)| {
                let termo = anuncio.get(&chave)?;
                vistos.insert(chave).then(|| termo.to_string())
            })
            .collect();
        Sugestao {
            texto: texto.to_owned(),
            termos,
        }
    };
    let experiencias = blocos_experiencias(&cadastro.experiencias)
        .zip(ler_experiencias(&cadastro.experiencias))
        .map(|(bloco, experiencia)| {
            sugerir(
                bloco,
                &format!("{} {}", experiencia.atividade, experiencia.linhas.join(" ")),
            )
        })
        .collect::<Vec<_>>();
    let habilidades = linhas_habilidades(cadastro)
        .map(|texto| sugerir(texto, texto))
        .collect();
    let mut grupos = [experiencias, habilidades];
    for itens in &mut grupos {
        itens.sort_by_key(|item| std::cmp::Reverse(item.termos.len()));
    }
    grupos
}
