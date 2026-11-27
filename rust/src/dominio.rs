use crate::{contatos, experiencias::ler_experiencias};
use regex::Regex;
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;

pub type Resultado<T> = Result<T, String>;

macro_rules! cadastro {
    ($($campo:ident => $variante:ident),+ $(,)?) => {
        #[derive(Clone, Debug, Default, Eq, PartialEq)]
        pub struct Candidato {
            $(pub $campo: String),+
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Campo {
            $($variante),+
        }

        impl Campo {
            pub const TODOS: &[Self] = &[$(Self::$variante),+];

            pub fn coluna(self) -> &'static str {
                match self { $(Self::$variante => stringify!($campo)),+ }
            }
        }

        impl Candidato {
            pub fn ler(&self, campo: Campo) -> &str {
                match campo { $(Campo::$variante => &self.$campo),+ }
            }

            pub fn definir(&mut self, campo: Campo, valor: String) {
                match campo { $(Campo::$variante => self.$campo = valor),+ }
            }
        }
    };
}

cadastro!(
    id => Id,
    nome => Nome,
    telefone => Telefone,
    contato_referencia => ContatoReferencia,
    email => Email,
    cidade => Cidade,
    objetivo => Objetivo,
    resumo => Resumo,
    formacao => Formacao,
    experiencias => Experiencias,
    competencias => Competencias,
    cursos => Cursos,
    idiomas => Idiomas,
);

pub const SECOES: &[(Campo, &str)] = &[
    (Campo::Objetivo, "Perfil profissional"),
    (Campo::Formacao, "Escolaridade"),
    (Campo::Experiencias, "Experiências"),
    (Campo::Competencias, "Habilidades"),
    (Campo::Cursos, "Cursos e certificações"),
    (Campo::Idiomas, "Idiomas"),
];

impl Candidato {
    pub fn validar(&self) -> Resultado<()> {
        self.validar_atualizacao(None)
    }

    pub(crate) fn validar_atualizacao(&self, anterior: Option<&Self>) -> Resultado<()> {
        for &campo in Campo::TODOS {
            validar_campo_atualizado(campo, self.ler(campo), anterior.map(|dado| dado.ler(campo)))?;
        }
        Ok(())
    }

    pub(crate) fn validar_legado(&self) -> Resultado<()> {
        for &campo in Campo::TODOS {
            validar_campo_legado(campo, self.ler(campo))?;
        }
        Ok(())
    }

    pub fn perfil_profissional(&self) -> String {
        let objetivo = encurtar(self.objetivo.trim().trim_end_matches(['.', '!', '?']), 135);
        let habilidades = primeiras_linhas(&self.competencias, 3);
        let cursos = primeiras_linhas(&self.cursos, 1);
        let mut frases = Vec::new();

        if let Some(experiencia) = ler_experiencias(&self.experiencias).next() {
            if !experiencia.atividade.is_empty() {
                let atividade = minuscula_inicial(&encurtar(experiencia.atividade, 95));
                let organizacao = encurtar(&experiencia.organizacao, 80);
                let local = if organizacao.is_empty() {
                    String::new()
                } else {
                    format!(" ({organizacao})")
                };
                let preposicao = if parece_cargo(&atividade) {
                    "como"
                } else {
                    "em"
                };
                frases.push(format!("Experiência {preposicao} {atividade}{local}."));
            } else if let Some(linha) = experiencia.linhas.first() {
                let relato = encurtar(linha.trim_matches([' ', '-', '•', '.']), 95);
                if !relato.is_empty() {
                    frases.push(format!("Experiência registrada: {relato}."));
                }
            }
        }
        if !objetivo.is_empty() {
            let mut oportunidade = format!(
                "Busco uma oportunidade como {}",
                minuscula_inicial(&objetivo)
            );
            if !habilidades.is_empty() {
                oportunidade.push_str(&format!(
                    " para aplicar minhas habilidades em {}",
                    enumerar(&habilidades)
                ));
            }
            frases.push(format!("{oportunidade}."));
        } else if !habilidades.is_empty() {
            frases.push(format!("Habilidades em {}.", enumerar(&habilidades)));
        }
        if let Some(curso) = cursos.first() {
            frases.push(format!("Complemento meu perfil com o curso {curso}."));
        }
        if frases.is_empty() {
            self.resumo.trim().to_owned()
        } else {
            frases.join(" ")
        }
    }
}

pub fn validar_campo(campo: Campo, valor: &str) -> Resultado<()> {
    validar_campo_legado(campo, valor)?;
    let valor = valor.trim();
    if valor.is_empty() {
        return Ok(());
    }
    match campo {
        Campo::Telefone if !contatos::telefone_valido(valor) => Err(
            "Confira o telefone. Ex.: (11) 9XXXX-XXXX ou +55 11 3XXX-XXXX. O campo é opcional.".into()
        ),
        Campo::Email if !contatos::email_valido(valor) => Err(
            "Confira o e-mail. Ex.: nome@example.org. O campo é opcional.".into()
        ),
        Campo::ContatoReferencia if !contatos::referencia_valida(valor) => Err(
            "Confira o telefone ou o e-mail de referência. Você também pode informar quem receberá o recado.".into()
        ),
        Campo::Nome | Campo::Cidade if linhas(valor).count() != 1 => Err(
            "Preencha este campo em uma única linha.".into()
        ),
        _ => Ok(()),
    }
}

pub fn validar_campo_atualizado(
    campo: Campo,
    valor: &str,
    anterior: Option<&str>,
) -> Resultado<()> {
    if anterior.is_some_and(|anterior| anterior.trim() == valor.trim()) {
        return validar_campo_legado(campo, valor);
    }
    validar_campo(campo, valor)
}

fn validar_campo_legado(campo: Campo, valor: &str) -> Resultado<()> {
    if campo == Campo::Nome && valor.trim().is_empty() {
        return Err("Informe o nome que a pessoa deseja usar no currículo.".into());
    }
    if valor.chars().count() > 12_000 {
        return Err("Use até 12.000 caracteres neste campo.".into());
    }
    if valor
        .chars()
        .any(|letra| letra < ' ' && !matches!(letra, '\t' | '\n' | '\r'))
    {
        return Err("Remova os caracteres de controle deste campo.".into());
    }
    let valor = valor.trim();
    if campo == Campo::Email
        && !valor.is_empty()
        && !valor
            .rsplit_once('@')
            .is_some_and(|(_, dominio)| dominio.contains('.'))
    {
        return Err("Confira o e-mail ou deixe esse campo em branco.".into());
    }
    Ok(())
}

pub fn caixa(texto: &str) -> String {
    texto.case_fold().collect()
}

/// Indica se a atividade começa por um nome de função, como “Auxiliar de estoque”.
/// Nesse caso o perfil diz “Experiência como …” em vez de “Experiência em …”.
fn parece_cargo(atividade: &str) -> bool {
    const FUNCOES: &[&str] = &[
        "agente",
        "ajudante",
        "assistente",
        "atendente",
        "auxiliar",
        "babá",
        "cabeleireira",
        "cabeleireiro",
        "catador",
        "catadora",
        "conferente",
        "copeira",
        "copeiro",
        "costureira",
        "costureiro",
        "cozinheira",
        "cozinheiro",
        "cuidador",
        "cuidadora",
        "diarista",
        "educador",
        "educadora",
        "eletricista",
        "encanador",
        "entregador",
        "entregadora",
        "estoquista",
        "faxineira",
        "faxineiro",
        "garçom",
        "garçonete",
        "jardineira",
        "jardineiro",
        "manicure",
        "mecânico",
        "monitor",
        "monitora",
        "montador",
        "montadora",
        "motorista",
        "operador",
        "operadora",
        "pedreiro",
        "pintor",
        "pintora",
        "porteira",
        "porteiro",
        "recepcionista",
        "repositor",
        "repositora",
        "separador",
        "separadora",
        "servente",
        "soldador",
        "triador",
        "triadora",
        "vendedor",
        "vendedora",
        "zelador",
        "zeladora",
    ];
    atividade
        .split_whitespace()
        .next()
        .is_some_and(|palavra| FUNCOES.contains(&caixa(palavra).as_str()))
}

pub fn palavras_em_linha(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn linhas(texto: &str) -> impl Iterator<Item = &str> {
    static QUEBRA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\r\n|[\n\r\x0b\x0c\x1c-\x1e\x85\u{2028}\u{2029}]").unwrap());
    QUEBRA.split(texto)
}

pub fn encurtar(texto: &str, limite: usize) -> String {
    let normalizado = palavras_em_linha(texto);
    if normalizado.chars().count() <= limite {
        return normalizado;
    }
    let mut resultado = String::new();
    let mut tamanho = 0;
    for palavra in normalizado.split(' ') {
        let separador = usize::from(tamanho != 0);
        let novo_tamanho = tamanho + separador + palavra.chars().count();
        if novo_tamanho >= limite {
            break;
        }
        if separador != 0 {
            resultado.push(' ');
        }
        resultado.push_str(palavra);
        tamanho = novo_tamanho;
    }
    resultado.push('…');
    resultado
}

fn primeiras_linhas(texto: &str, limite: usize) -> Vec<String> {
    linhas(texto)
        .map(|linha| linha.trim_matches([' ', '-', '•', '.', '\t']))
        .filter(|linha| !linha.is_empty())
        .take(limite)
        .map(|linha| encurtar(linha, 100))
        .collect()
}

fn minuscula_inicial(texto: &str) -> String {
    let Some(palavra) = texto.split_whitespace().next() else {
        return texto.to_owned();
    };
    let mut maiuscula = true;
    let mut tem_caixa = false;
    for letra in palavra.chars() {
        if letra.is_uppercase() || letra.is_lowercase() {
            tem_caixa = true;
            if letra.is_uppercase() != maiuscula {
                return texto.to_owned();
            }
            maiuscula = false;
        } else {
            maiuscula = true;
        }
    }
    if tem_caixa {
        let primeira = texto.chars().next().unwrap();
        primeira
            .to_lowercase()
            .chain(texto[primeira.len_utf8()..].chars())
            .collect()
    } else {
        texto.to_owned()
    }
}

fn enumerar(itens: &[String]) -> String {
    let itens: Vec<_> = itens.iter().map(|item| minuscula_inicial(item)).collect();
    match itens.split_last() {
        None => String::new(),
        Some((item, [])) => item.clone(),
        Some((ultimo, anteriores)) => format!("{} e {ultimo}", anteriores.join(", ")),
    }
}
