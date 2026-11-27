use curriculo_solidario::curriculo::{Modelo, gerar_curriculo, preparar_foto};
use curriculo_solidario::dominio::{Candidato, Resultado};
use curriculo_solidario::experiencias::{formatar_experiencia, ler_experiencias};
use curriculo_solidario::presets::{CARGOS, EXPERIENCIAS};
use std::{fs, io::Write, path::Path};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const AVATAR: &[u8] = include_bytes!("../modelos/avatar-exemplo.jpg");
const REVISAO: &str = include_str!("../../docs/revisao-presets.md");

struct Amostra {
    arquivo: &'static str,
    nome: &'static str,
    atividade: &'static str,
    organizacao: &'static str,
    contexto: &'static str,
    periodo: &'static str,
    formacao: &'static str,
    modelo: Modelo,
}

const AMOSTRAS: &[Amostra] = &[
    Amostra {
        arquivo: "01-auxiliar-de-cozinha.pdf",
        nome: "Mariana Nogueira",
        atividade: "Apoio no preparo e distribuição de refeições",
        organizacao: "Cozinha Comunitária das Flores",
        contexto: "Voluntariado",
        periodo: "mar/2024 - atual",
        formacao: "Ensino médio (EJA), cursando",
        modelo: Modelo::Classico,
    },
    Amostra {
        arquivo: "02-auxiliar-de-limpeza.pdf",
        nome: "Jéssica Ribeiro",
        atividade: "Limpeza e conservação de ambientes",
        organizacao: "Centro Comunitário Exemplo",
        contexto: "Trabalho eventual (bico)",
        periodo: "2023 - 2025",
        formacao: "Ensino fundamental completo",
        modelo: Modelo::Estilizado,
    },
    Amostra {
        arquivo: "03-atendente-de-loja.pdf",
        nome: "Diego Martins",
        atividade: "Atendimento e reposição em feira de bairro",
        organizacao: "Feira das Flores",
        contexto: "Apoio familiar",
        periodo: "Fins de semana em 2025",
        formacao: "Ensino médio completo",
        modelo: Modelo::Classico,
    },
    Amostra {
        arquivo: "04-auxiliar-de-estoque.pdf",
        nome: "Rafael Costa",
        atividade: "Conferência e organização de doações",
        organizacao: "Associação Comunitária Exemplo",
        contexto: "Voluntariado",
        periodo: "jan/2024 - dez/2025",
        formacao: "Ensino médio completo",
        modelo: Modelo::Estilizado,
    },
    Amostra {
        arquivo: "05-ajudante-de-obras.pdf",
        nome: "Luís Almeida",
        atividade: "Apoio a pequenas reformas",
        organizacao: "",
        contexto: "Trabalho eventual (bico)",
        periodo: "2022 - 2025",
        formacao: "Ensino fundamental incompleto",
        modelo: Modelo::Classico,
    },
    Amostra {
        arquivo: "06-cuidador-domiciliar.pdf",
        nome: "Clara Batista",
        atividade: "Acompanhamento de pessoa idosa",
        organizacao: "",
        contexto: "Apoio familiar",
        periodo: "jul/2023 - atual",
        formacao: "Ensino médio completo",
        modelo: Modelo::ComFoto,
    },
    Amostra {
        arquivo: "07-auxiliar-de-producao.pdf",
        nome: "Bruno Ferreira",
        atividade: "Montagem, conferência e embalagem",
        organizacao: "Oficina de Embalagens Exemplo",
        contexto: "Trabalho eventual (bico)",
        periodo: "2023 - 2025",
        formacao: "Ensino médio (EJA), cursando",
        modelo: Modelo::Estilizado,
    },
    Amostra {
        arquivo: "08-auxiliar-de-servicos-gerais.pdf",
        nome: "Ana Paula Santos",
        atividade: "Apoio a eventos e conservação de espaços",
        organizacao: "Associação Comunitária Exemplo",
        contexto: "Atividade comunitária",
        periodo: "mai/2024 - atual",
        formacao: "Ensino fundamental completo",
        modelo: Modelo::Classico,
    },
    Amostra {
        arquivo: "09-recepcionista.pdf",
        nome: "Isabela Moraes",
        atividade: "Recepção e apoio a agendamentos",
        organizacao: "Biblioteca Comunitária Exemplo",
        contexto: "Voluntariado",
        periodo: "ago/2024 - dez/2025",
        formacao: "Ensino médio completo",
        modelo: Modelo::Estilizado,
    },
    Amostra {
        arquivo: "10-auxiliar-de-jardinagem.pdf",
        nome: "Carlos Gomes",
        atividade: "Plantio e manutenção de áreas verdes",
        organizacao: "Horta Comunitária Exemplo",
        contexto: "Atividade comunitária",
        periodo: "2023 - atual",
        formacao: "Ensino fundamental completo",
        modelo: Modelo::Classico,
    },
    Amostra {
        arquivo: "11-coleta-e-triagem.pdf",
        nome: "Elisa Campos",
        atividade: "Coleta seletiva e triagem de recicláveis",
        organizacao: "Cooperativa Exemplo de Reciclagem",
        contexto: "Cooperativa ou associação",
        periodo: "jul/2022 - atual",
        formacao: "Ensino fundamental (EJA), cursando",
        modelo: Modelo::Estilizado,
    },
];

pub fn gerar(destino: &Path) -> Resultado<()> {
    let exemplos = destino.join("exemplos-curriculos");
    let simulacao = destino.join("simulacao-atendimento");
    criar_pasta(&exemplos)?;
    criar_pasta(&simulacao)?;
    let avatar = simulacao.join("avatar-ilustrativo.jpg");
    escrever(&avatar, AVATAR)?;
    let foto = preparar_foto(&avatar)?;

    for (i, amostra) in AMOSTRAS.iter().enumerate() {
        let (objetivo, habilidades) = CARGOS.get(i).copied().unwrap_or((
            "Coleta e triagem de recicláveis",
            &[
                "Classificação de materiais",
                "Pesagem e identificação de lotes",
                "Organização da área de triagem",
            ],
        ));
        let primeiro_nome = amostra
            .nome
            .split_whitespace()
            .next()
            .unwrap()
            .to_lowercase();
        let mut experiencias = formatar_experiencia(
            amostra.atividade,
            amostra.organizacao,
            amostra.periodo,
            &EXPERIENCIAS[i].1.join("\n"),
            amostra.contexto,
        )?;
        if amostra.arquivo == "04-auxiliar-de-estoque.pdf" {
            experiencias.push_str("\n\n");
            experiencias.push_str(&formatar_experiencia(
                "Triagem e controle de lotes",
                "Cooperativa Exemplo de Reciclagem",
                "jul/2022 - 2023",
                &EXPERIENCIAS[10].1[1..3].join("\n"),
                "Cooperativa ou associação",
            )?);
        }
        let pessoa = Candidato {
            nome: amostra.nome.into(),
            cidade: "São Paulo, SP".into(),
            email: format!("{primeiro_nome}@example.org"),
            objetivo: objetivo.into(),
            formacao: amostra.formacao.into(),
            experiencias,
            competencias: habilidades[habilidades.len().saturating_sub(3)..].join("\n"),
            ..Candidato::default()
        };
        exportar(
            &pessoa,
            &exemplos.join(amostra.arquivo),
            amostra.modelo,
            Some(&foto),
        )?;
    }
    escrever(&exemplos.join("criticas.md"), REVISAO.as_bytes())?;

    let geral = Candidato {
        nome: "Pessoa Exemplo".into(),
        cidade: "São Paulo, SP".into(),
        contato_referencia: "Equipe da organização · apoio@example.org".into(),
        objetivo: "Auxiliar de cozinha ou apoio a serviços gerais".into(),
        formacao: "Ensino fundamental incompleto".into(),
        experiencias: [
            formatar_experiencia("Ajudante de cozinha", "Cozinha Comunitária Exemplo", "2023 - 2024",
                &EXPERIENCIAS[0].1[..3].join("\n"), "Trabalho informal")?,
            formatar_experiencia("Apoio em eventos", "", "Período aproximado",
                &EXPERIENCIAS[7].1[..2].join("\n"), "Trabalho por conta própria")?,
        ].join("\n\n"),
        competencias: "Pré-preparo e porcionamento\nOrganização de materiais\nApoio à distribuição de refeições".into(),
        cursos: "Boas práticas na manipulação de alimentos — oficina comunitária, 2024".into(),
        idiomas: "Português".into(),
        ..Candidato::default()
    };
    let pdf = destino.join("curriculo_exemplo.pdf");
    exportar(&geral, &pdf, Modelo::Classico, None)?;
    #[cfg(windows)]
    {
        let dados = fs::read(&pdf).map_err(erro_io)?;
        let (_, imagem) = curriculo_solidario::previa::renderizar_pagina(&dados, 0)?;
        imagem
            .save(destino.join("curriculo_exemplo.png"))
            .map_err(|erro| erro.to_string())?;
    }

    let marta = Candidato {
        nome: "Marta Oliveira".into(),
        cidade: "São Paulo, SP".into(),
        email: "marta.oliveira@example.org".into(),
        contato_referencia: "Equipe de atendimento do Ipê · equipe.ipe@example.org".into(),
        objetivo: "Auxiliar de cozinha".into(),
        formacao: "Ensino médio — Educação de Jovens e Adultos (EJA), cursando".into(),
        cursos: "Boas práticas na manipulação de alimentos — Oficina Comunitária do Ipê, 2025".into(),
        experiencias: [
            formatar_experiencia("Apoio no preparo de refeições", "Cozinha Comunitária do Ipê", "mar/2025 - atual",
                &EXPERIENCIAS[0].1[..3].join("\n"), "Atividade comunitária")?,
            formatar_experiencia("Apoio em banca de alimentos", "Feira do Bairro das Flores", "Fins de semana em 2024",
                "Separei e embalei os pedidos por ordem de retirada, conferindo os itens com a lista antes de chamar o cliente.\nReabasteci a bancada com recipientes e embalagens e higienizei os utensílios antes de guardá-los ao fim do atendimento.", "")?,
        ].join("\n\n"),
        competencias: "Higienização de bancadas e utensílios\nPorcionamento de ingredientes\nSeparação e embalagem de pedidos".into(),
        idiomas: "Espanhol - Básico".into(),
        ..Candidato::default()
    };
    exportar(
        &marta,
        &simulacao.join("curriculo-marta-oliveira.pdf"),
        Modelo::ComFoto,
        Some(&foto),
    )?;
    escrever(
        &simulacao.join("roteiro-de-preenchimento.md"),
        roteiro(&marta).as_bytes(),
    )?;
    compactar(destino, &destino.join("exemplos-curriculos.zip"))?;
    println!("Exemplos gerados em {}", destino.display());
    Ok(())
}

fn exportar(
    pessoa: &Candidato,
    caminho: &Path,
    modelo: Modelo,
    foto: Option<&[u8]>,
) -> Resultado<()> {
    pessoa.validar()?;
    gerar_curriculo(pessoa, caminho, modelo, foto)
}

fn roteiro(pessoa: &Candidato) -> String {
    let mut texto = format!(
        "# Simulação de atendimento\n\n{} é uma personagem fictícia. A vaga simulada pede pré-preparo de ingredientes, organização da bancada e apoio à distribuição de refeições.\n\n## Contato e objetivo\n\n- Nome no currículo · {}\n- Cidade · {}\n- E-mail · {}\n- Referência autorizada · {}\n- Objetivo · {}\n\n## Escolaridade e cursos\n\n- {}\n- {}\n\n## Experiências\n\n",
        pessoa.nome,
        pessoa.nome,
        pessoa.cidade,
        pessoa.email,
        pessoa.contato_referencia,
        pessoa.objetivo,
        pessoa.formacao,
        pessoa.cursos
    );
    for (i, exp) in ler_experiencias(&pessoa.experiencias).enumerate() {
        let instrucoes = if i == 0 {
            "Use **Partir de um setor**, escolha **Auxiliar de cozinha** e marque as tarefas listadas abaixo. Selecione **Atividade atual** no fim do período."
        } else {
            "Use **Preencher em branco** e registre o período em **Ou descreva o período** conforme o relato."
        };
        texto.push_str(&format!(
            "### {}\n\n{instrucoes}\n\n- Organização · {}\n- Período · {}\n",
            exp.atividade, exp.organizacao, exp.periodo
        ));
        if !exp.contexto.is_empty() {
            texto.push_str(&format!("- Contexto · {}\n", exp.contexto));
        }
        texto.push('\n');
        texto.push_str(&exp.linhas.join("\n"));
        texto.push_str("\n\n");
    }
    texto.push_str("## Habilidades e idiomas\n\n");
    for linha in pessoa.competencias.lines().chain(pessoa.idiomas.lines()) {
        texto.push_str(&format!("- {linha}\n"));
    }
    texto.push_str("\n## Revisão\n\nConfira os contatos e o perfil. Selecione **Com foto**, carregue o avatar e exporte.\n\n- [Avatar ilustrativo](avatar-ilustrativo.jpg)\n- [Currículo da simulação](curriculo-marta-oliveira.pdf)\n");
    texto
}

fn criar_pasta(pasta: &Path) -> Resultado<()> {
    fs::create_dir_all(pasta).map_err(erro_io)
}

fn escrever(caminho: &Path, dados: &[u8]) -> Resultado<()> {
    fs::write(caminho, dados).map_err(erro_io)
}

fn erro_io(erro: std::io::Error) -> String {
    format!("Não foi possível gravar os exemplos. {erro}")
}

fn compactar(pasta: &Path, caminho: &Path) -> Resultado<()> {
    let gerar = || -> Result<(), Box<dyn std::error::Error>> {
        let mut temporario = tempfile::NamedTempFile::new_in(caminho.parent().unwrap())?;
        let mut zip = ZipWriter::new(temporario.as_file_mut());
        let opcoes = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for nome in AMOSTRAS
            .iter()
            .map(|amostra| amostra.arquivo)
            .chain(["criticas.md"])
        {
            zip.start_file(nome, opcoes)?;
            zip.write_all(&fs::read(pasta.join("exemplos-curriculos").join(nome))?)?;
        }
        for nome in [
            "curriculo_exemplo.pdf",
            "simulacao-atendimento/curriculo-marta-oliveira.pdf",
            "simulacao-atendimento/roteiro-de-preenchimento.md",
            "simulacao-atendimento/avatar-ilustrativo.jpg",
        ] {
            zip.start_file(nome, opcoes)?;
            zip.write_all(&fs::read(pasta.join(nome))?)?;
        }
        zip.finish()?;
        temporario.persist(caminho)?;
        Ok(())
    };
    gerar().map_err(|erro| format!("Não foi possível gerar o ZIP de exemplos. {erro}"))
}
