use curriculo_solidario::banco::Repositorio;
use curriculo_solidario::curriculo::{Modelo, curriculo_em_memoria, nome_pdf};
use curriculo_solidario::dominio::Candidato;
use curriculo_solidario::experiencias::{
    PartesExperiencia, PeriodoMenus, decompor_periodo, formatar_experiencia, formatar_periodo,
    frase_da_entrevista, ler_experiencias, normalizar_periodo, partes_da_experiencia,
};
use curriculo_solidario::presets::{CARGOS, EXPERIENCIAS, TITULOS_SETORES};
use curriculo_solidario::vagas::{VersaoVaga, comparar_com_vaga};
use rust_xlsxwriter::Workbook;
use std::fs;

fn pessoa(nome: &str) -> Candidato {
    Candidato {
        nome: nome.into(),
        ..Candidato::default()
    }
}

#[test]
fn cadastro_excel_preserva_texto_uuid_backup_e_edicoes_concorrentes() {
    let raiz = tempfile::tempdir().unwrap();
    let caminho = raiz.path().join("candidatos.xlsx");
    let mut repo = Repositorio::novo(caminho.clone());
    let mut alice = Candidato {
        telefone: "0800 000 0123".into(),
        competencias: "=1+1\r\n& tarefa".into(),
        ..pessoa("Álice de Teste")
    };
    let mut homonima = pessoa(&alice.nome);
    repo.salvar(&mut alice, None).unwrap();
    let anterior = fs::read(&caminho).unwrap();
    repo.salvar(&mut homonima, None).unwrap();
    assert_ne!(alice.id, homonima.id);
    assert_eq!(fs::read(repo.caminho_backup()).unwrap(), anterior);
    assert_eq!(
        repo.listar("ÁLICE").unwrap(),
        [alice.clone(), homonima.clone()]
    );
    assert!(repo.listar("alice").unwrap().is_empty());

    let original = alice.clone();
    alice.nome = "Nome social".into();
    repo.salvar(&mut alice, Some(&original)).unwrap();
    let depois_da_edicao = fs::read(&caminho).unwrap();
    let backup = fs::read(repo.caminho_backup()).unwrap();
    let salva = alice.clone();
    repo.salvar(&mut alice, Some(&salva)).unwrap();
    assert_eq!(fs::read(&caminho).unwrap(), depois_da_edicao);
    assert_eq!(fs::read(repo.caminho_backup()).unwrap(), backup);
    assert!(
        repo.excluir(&alice.id, Some(&original))
            .unwrap_err()
            .contains("outra janela")
    );
    assert!(
        repo.salvar(&mut original.clone(), Some(&original))
            .unwrap_err()
            .contains("outra janela")
    );
    repo.excluir(&alice.id, Some(&alice)).unwrap();
    assert!(
        repo.salvar(&mut alice.clone(), Some(&alice))
            .unwrap_err()
            .contains("excluído")
    );
    assert_eq!(repo.listar("").unwrap(), [homonima]);

    let normal = Repositorio::novo(caminho.clone());
    let copia = raiz.path().join("copia.xlsx");
    normal.copiar(&copia).unwrap();
    assert_eq!(fs::read(&copia).unwrap(), fs::read(&caminho).unwrap());
    assert!(normal.copiar(&caminho).is_err());
    let copia_invalida = raiz.path().join("invalida.xlsx");
    fs::write(&copia_invalida, b"outro formato").unwrap();
    assert!(
        normal
            .restaurar(&copia_invalida)
            .unwrap_err()
            .contains("Planilha inválida")
    );
    let anterior = fs::read(&caminho).unwrap();
    let copia_antiga = normal.caminho_backup();
    let preservada = normal.restaurar(&copia_antiga).unwrap().unwrap();
    assert_eq!(fs::read(&preservada).unwrap(), anterior);
    assert_eq!(
        fs::read(&caminho).unwrap(),
        fs::read(&copia_antiga).unwrap()
    );
}

#[test]
fn leitura_de_celulas_tipadas_preserva_a_representacao_legada() {
    use curriculo_solidario::dominio::Campo;
    use rust_xlsxwriter::{ExcelDateTime, Format};

    let raiz = tempfile::tempdir().unwrap();
    let caminho = raiz.path().join("candidatos.xlsx");
    let mut livro = Workbook::new();
    let aba = livro.add_worksheet();
    aba.set_name("Pessoas").unwrap();
    for (i, campo) in Campo::TODOS.iter().enumerate() {
        aba.write_string(0, i as u16, campo.coluna()).unwrap();
    }
    aba.write_string(1, 0, "id-1")
        .unwrap()
        .write_string(1, 1, "Pessoa fictícia")
        .unwrap();
    aba.write_boolean(1, 2, true).unwrap();
    let data = ExcelDateTime::from_ymd(2024, 11, 8).unwrap();
    let formato = Format::new().set_num_format("yyyy-mm-dd");
    aba.write_datetime_with_format(1, 5, &data, &formato)
        .unwrap();
    aba.write_number_with_format(1, 6, 1.25, &Format::new().set_num_format("[hh]:mm:ss"))
        .unwrap();
    livro.save(&caminho).unwrap();
    let repo = Repositorio::novo(caminho);
    let p = &repo.listar("").unwrap()[0];
    assert_eq!(p.telefone, "True");
    assert_eq!(p.cidade, "2024-11-08 00:00:00");
    assert_eq!(p.objetivo, "1 day, 6:00:00");
}

#[test]
fn rejeita_formulas_ids_repetidos_e_cabecalho_adulterado_sem_gravar() {
    use curriculo_solidario::dominio::Campo;
    let raiz = tempfile::tempdir().unwrap();
    let caminho = raiz.path().join("candidatos.xlsx");
    for caso in 0..3 {
        let mut livro = Workbook::new();
        let aba = livro.add_worksheet();
        aba.set_name("Pessoas").unwrap();
        for (i, campo) in Campo::TODOS.iter().enumerate() {
            aba.write_string(0, i as u16, campo.coluna()).unwrap();
        }
        aba.write_string(1, 0, "mesmo-id")
            .unwrap()
            .write_string(1, 1, "Pessoa fictícia")
            .unwrap();
        match caso {
            0 => {
                aba.write_formula(1, 10, "=1+1").unwrap();
            }
            1 => {
                aba.write_string(2, 0, "mesmo-id")
                    .unwrap()
                    .write_string(2, 1, "Outra pessoa")
                    .unwrap();
            }
            _ => {
                aba.write_string(0, 0, "identificador").unwrap();
            }
        }
        livro.save(&caminho).unwrap();
        let anterior = fs::read(&caminho).unwrap();
        let mut repo = Repositorio::novo(caminho.clone());
        assert!(
            repo.salvar(&mut pessoa("Outra pessoa"), None)
                .unwrap_err()
                .contains("Planilha inválida")
        );
        assert_eq!(fs::read(&caminho).unwrap(), anterior);
    }
}

#[test]
fn bloqueio_e_falha_do_backup_protegem_as_duas_versoes() {
    use std::fs::OpenOptions;
    let raiz = tempfile::tempdir().unwrap();
    let caminho = raiz.path().join("candidatos.xlsx");
    let mut repo = Repositorio::novo(caminho.clone());
    let mut alice = pessoa("Original");
    repo.salvar(&mut alice, None).unwrap();
    let bloqueio = OpenOptions::new()
        .read(true)
        .write(true)
        .open(caminho.with_extension("lock"))
        .unwrap();
    bloqueio.try_lock().unwrap();
    let original = alice.clone();
    alice.nome = "Editado".into();
    assert!(
        repo.salvar(&mut alice, Some(&original))
            .unwrap_err()
            .contains("Outro atendimento")
    );
    drop(bloqueio);

    let anterior = fs::read(&caminho).unwrap();
    fs::create_dir(repo.caminho_backup()).unwrap();
    repo.salvar(&mut alice, Some(&original)).unwrap();
    assert_eq!(repo.listar("").unwrap(), [alice]);
    assert_eq!(
        fs::read(repo.aviso_backup.as_ref().unwrap()).unwrap(),
        anterior
    );
}

#[test]
#[cfg(windows)]
fn falha_na_substituicao_da_base_deixa_original_e_backup_intactos() {
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;
    let raiz = tempfile::tempdir().unwrap();
    let caminho = raiz.path().join("candidatos.xlsx");
    let mut repo = Repositorio::novo(caminho.clone());
    let mut pessoa = pessoa("Original");
    repo.salvar(&mut pessoa, None).unwrap();
    pessoa.nome = "Segunda versão".into();
    repo.salvar(&mut pessoa, None).unwrap();
    let original = fs::read(&caminho).unwrap();
    let backup = fs::read(repo.caminho_backup()).unwrap();
    // Permite leitura e gravação, mas o compartilhamento de exclusão impede substituir o arquivo aberto.
    let aberta = OpenOptions::new()
        .read(true)
        .share_mode(3)
        .open(&caminho)
        .unwrap();
    pessoa.nome = "Alteração pendente".into();
    assert!(repo.salvar(&mut pessoa, None).is_err());
    drop(aberta);
    assert_eq!(fs::read(&caminho).unwrap(), original);
    assert_eq!(fs::read(repo.caminho_backup()).unwrap(), backup);
}

#[test]
fn importacao_sqlite_e_atomica_e_preserva_dados_privados_na_origem() {
    let raiz = tempfile::tempdir().unwrap();
    let origem = raiz.path().join("candidatos.db");
    let caminho = raiz.path().join("candidatos.xlsx");
    let conexao = rusqlite::Connection::open(&origem).unwrap();
    conexao.execute_batch(
        "CREATE TABLE candidatos (nome_completo TEXT, telefone TEXT, email TEXT, cpf TEXT, endereco TEXT);
         INSERT INTO candidatos VALUES ('Pessoa fictícia', '0000123', '', 'CPF fictício', 'Endereço fictício');
         INSERT INTO candidatos VALUES ('', '', '', '', '');
         INSERT INTO candidatos VALUES ('Inválido', '', 'sem domínio', '', '');"
    ).unwrap();
    let original = fs::read(&origem).unwrap();
    let mut repo = Repositorio::novo(caminho.clone());
    assert!(
        repo.importar_sqlite(&origem)
            .unwrap_err()
            .contains("2 cadastro(s)")
    );
    assert!(!caminho.exists());
    assert_eq!(fs::read(&origem).unwrap(), original);
    conexao
        .execute("DELETE FROM candidatos WHERE telefone = ''", [])
        .unwrap();
    drop(conexao);
    let original = fs::read(&origem).unwrap();
    assert_eq!(repo.importar_sqlite(&origem).unwrap(), 1);
    let importada = &repo.listar("").unwrap()[0];
    assert_eq!(importada.nome, "Pessoa fictícia");
    assert_eq!(importada.telefone, "0000123");
    assert!(importada.cidade.is_empty() && importada.contato_referencia.is_empty());
    assert_eq!(fs::read(&origem).unwrap(), original);
    assert!(
        repo.importar_sqlite(&origem)
            .unwrap_err()
            .contains("antes de criar")
    );
}

#[test]
fn datas_entrevista_e_perfil_mantem_os_formatos_legados() {
    assert_eq!(CARGOS.len(), 10);
    assert_eq!(EXPERIENCIAS.len(), 11);
    assert_eq!(
        normalizar_periodo("Julho/2022 até ATUAL").unwrap(),
        "jul/2022 - atual"
    );
    assert_eq!(
        normalizar_periodo("Fev. / 2020 - 03/2021").unwrap(),
        "fev/2020 - mar/2021"
    );
    assert_eq!(
        normalizar_periodo("Fins de semana em 2024").unwrap(),
        "Fins de semana em 2024"
    );
    assert!(normalizar_periodo("nov/2023 - jan/2023").is_err());
    assert_eq!(
        formatar_periodo("2023", "", "", "", true).unwrap(),
        "2023 - atual"
    );
    assert_eq!(
        formatar_periodo("", "", "", "", true).unwrap(),
        "Atividade atual"
    );
    assert_eq!(
        formatar_periodo("", "", "2022", "Julho", false).unwrap(),
        "até jul/2022"
    );
    assert!(formatar_periodo("", "Julho", "", "", false).is_err());
    let tarefa = frase_da_entrevista(
        " Eu separava os recicláveis! ",
        "com luvas",
        "para encaminhamento à reciclagem",
    )
    .unwrap();
    assert_eq!(
        tarefa,
        "Separação dos recicláveis com luvas para encaminhamento à reciclagem."
    );
    assert_eq!(
        frase_da_entrevista("Eu atendia a comunidade", "", "").unwrap(),
        "Atendimento à comunidade."
    );
    assert!(frase_da_entrevista("...", "", "").is_err());
    let texto = formatar_experiencia(
        "Coleta e triagem",
        "2020",
        "Em festas da comunidade",
        &tarefa,
        "Voluntariado",
    )
    .unwrap();
    assert!(texto.contains("Organização: 2020 | Período: Em festas da comunidade"));
    let experiencia = ler_experiencias(&texto).next().unwrap();
    assert_eq!(experiencia.organizacao, "2020");
    assert_eq!(experiencia.periodo, "Em festas da comunidade");
    assert_eq!(experiencia.contexto, "Voluntariado");
    let pessoa = Candidato {
        experiencias: texto,
        objetivo: "Auxiliar de produção".into(),
        competencias: "Organização\nAtendimento".into(),
        cursos: "Informática básica".into(),
        ..pessoa("Pessoa fictícia")
    };
    assert_eq!(
        pessoa.perfil_profissional(),
        "Experiência em coleta e triagem (2020). Busco uma oportunidade como auxiliar de produção para aplicar minhas habilidades em organização e atendimento. Complemento meu perfil com o curso Informática básica."
    );
    let pessoa = Candidato {
        resumo: "Resumo legado".into(),
        ..Candidato::default()
    };
    assert_eq!(pessoa.perfil_profissional(), "Resumo legado");
}

#[test]
fn versao_por_vaga_reordena_por_coincidencias_e_mantem_o_cadastro() {
    let pessoa = Candidato {
        experiencias: "Plantio | Organização Exemplo\n- Rega de mudas.\n\nTriagem\n- Organização de materiais e separação de caixas.".into(),
        competencias: "Organização\nAtendimento\nSeparação de caixas".into(),
        telefone: "0007".into(), objetivo: "Serviços gerais".into(), idiomas: "Libras".into(), ..pessoa("Nome social")
    };
    let [experiencias, habilidades] =
        comparar_com_vaga(&pessoa, "Organizacoes, separações de materiais e CAIXAS.");
    assert_eq!(
        experiencias[0].termos,
        ["Organizacoes", "materiais", "separações", "CAIXAS"]
    );
    assert!(experiencias[1].termos.is_empty());
    assert_eq!(habilidades[0].termos, ["separações", "CAIXAS"]);
    let versao = VersaoVaga {
        cargo: "Estoque <1>".into(),
        experiencias: vec![experiencias[0].texto.clone(), "Removido".into()],
        habilidades: vec![habilidades[0].texto.clone()],
    };
    let voltado = versao.aplicar(&pessoa);
    assert_eq!(voltado.telefone, pessoa.telefone);
    assert_eq!(voltado.idiomas, pessoa.idiomas);
    assert_eq!(voltado.objetivo, "Estoque <1>");
    assert_eq!(voltado.competencias, "Separação de caixas");
    assert!(
        !voltado.experiencias.contains("Plantio") && !voltado.experiencias.contains("Removido")
    );
    assert_eq!(pessoa.objetivo, "Serviços gerais");
    assert_eq!(nome_pdf(Some(&versao.cargo)), "Curriculo - Estoque -1-.pdf");
}

#[test]
fn pdf_a4_omite_secoes_vazias_e_quebra_texto_longo() {
    let mut pessoa = pessoa("Pessoa <Exemplo> & Teste");
    let pdf = curriculo_em_memoria(&pessoa, Modelo::Classico, None).unwrap();
    let texto = String::from_utf8_lossy(&pdf);
    assert!(texto.contains("Pessoa <Exemplo> & Teste"));
    assert!(!texto.contains("IDIOMAS"));
    assert!(texto.contains("/MediaBox [0 0 595.") && texto.contains("841."));
    assert!(
        curriculo_em_memoria(&pessoa, Modelo::ComFoto, None)
            .unwrap_err()
            .contains("Selecione uma foto")
    );
    pessoa.experiencias =
        "Tarefa fictícia para teste de quebra de página.\n".repeat(120) + "ZZZFINAL";
    for modelo in [Modelo::Classico, Modelo::Estilizado] {
        let pdf = curriculo_em_memoria(&pessoa, modelo, None).unwrap();
        let texto = String::from_utf8_lossy(&pdf);
        assert!(texto.contains("ZZZFINAL"));
        assert!(texto.matches("/Type /Page\n").count() > 1);
    }
}

#[test]
fn valida_contatos_editados_sem_tornar_opcionais_obrigatorios() {
    use curriculo_solidario::dominio::{Campo, validar_campo, validar_campo_atualizado};
    for dado in [
        "",
        "(11) 90000-0000",
        "3234-0100",
        "+55 11 3234-0100 ramal 42",
        "+351 21 000 0000",
        "0800 000 0000",
        "11900000000 ext. 9",
    ] {
        assert!(validar_campo(Campo::Telefone, dado).is_ok(), "{dado}");
    }
    for dado in [
        "000123",
        "(11 90000-0000",
        "11 81234-1234",
        "11 90000-0000 por favor",
        "11 3234-0100 / 11 3234-0101",
        "+55 90000-0000",
        "11 3333-3333 ramal",
    ] {
        assert!(validar_campo(Campo::Telefone, dado).is_err(), "{dado}");
    }
    for dado in [
        "",
        "jose.silva+curriculo@example.org",
        "joão@münchen.example",
    ] {
        assert!(validar_campo(Campo::Email, dado).is_ok(), "{dado}");
    }
    for dado in [
        "@exemplo.org",
        "a..b@exemplo.org",
        "a@exemplo..org",
        "a@-site.org",
        "a b@exemplo.org",
        "a@b@exemplo.org",
        "a@site.123",
    ] {
        assert!(validar_campo(Campo::Email, dado).is_err(), "{dado}");
    }
    assert!(
        validar_campo(
            Campo::ContatoReferencia,
            "Equipe da ONG · recados das 9h às 12h"
        )
        .is_ok()
    );
    assert!(validar_campo(Campo::ContatoReferencia, "equipe@exemplo..org").is_err());
    assert!(validar_campo(Campo::Cidade, "São Paulo, SP").is_ok());
    assert!(validar_campo(Campo::Cidade, "São Paulo\nSP").is_err());
    assert!(validar_campo_atualizado(Campo::Telefone, "000123", Some("000123")).is_ok());
    assert!(validar_campo_atualizado(Campo::Telefone, "000124", Some("000123")).is_err());
}

#[test]
fn telefone_legado_pode_ser_conservado_ou_corrigido_ao_editar() {
    let raiz = tempfile::tempdir().unwrap();
    let sqlite = raiz.path().join("antigo.db");
    let banco = rusqlite::Connection::open(&sqlite).unwrap();
    banco
        .execute_batch(
            "CREATE TABLE candidatos (nome_completo TEXT, telefone TEXT);
        INSERT INTO candidatos VALUES ('Contato fictício legado', '0000123');",
        )
        .unwrap();
    drop(banco);
    let mut repo = Repositorio::novo(raiz.path().join("candidatos.xlsx"));
    assert_eq!(repo.importar_sqlite(&sqlite).unwrap(), 1);
    let original = repo.listar("").unwrap().remove(0);
    let mut candidato = original.clone();
    candidato.cidade = "São Paulo, SP".into();
    repo.salvar(&mut candidato, Some(&original)).unwrap();
    assert_eq!(candidato.telefone, "0000123");
    assert!(curriculo_em_memoria(&candidato, Modelo::Classico, None).is_ok());
    candidato.telefone = "0000000".into();
    assert!(repo.salvar(&mut candidato, None).is_err());
    candidato.telefone = "+55 11 9 0000-0000".into();
    repo.salvar(&mut candidato, None).unwrap();
}

#[test]
fn relacoes_com_vagas_encontram_termos_chave_dos_onze_presets() {
    let anuncios = [
        ("pré-preparo porcionamento higienização distribuição", 5),
        ("limpeza higienização reposição resíduos", 4),
        ("atendimento gôndolas etiquetas validade", 4),
        ("recebimento conferência pedidos inventário expedição", 5),
        ("transporte ferramentas materiais entulho", 4),
        ("higiene alimentação mobilidade rotina", 4),
        (
            "abastecimento montagem embalagem inspeção visual etiquetagem",
            6,
        ),
        ("salas eventos limpeza organização", 4),
        ("identificação visitantes agendamento cadastros", 4),
        ("irrigação canteiros poda replantio ferramentas", 5),
        (
            "coleta seletiva triagem classificação acondicionamento armazenamento",
            6,
        ),
    ];
    assert_eq!(EXPERIENCIAS.len(), anuncios.len());
    for (&(atividade, tarefas), (anuncio, minimo)) in EXPERIENCIAS.iter().zip(anuncios) {
        assert_eq!(tarefas.len(), 4, "{atividade}");
        assert!(
            tarefas
                .iter()
                .all(|tarefa| tarefa.split_whitespace().count() >= 18),
            "{atividade}"
        );
        let candidato = Candidato {
            experiencias: formatar_experiencia(atividade, "", "", &tarefas.join("\n"), "").unwrap(),
            ..pessoa("Pessoa Exemplo")
        };
        let [matches, _] = comparar_com_vaga(&candidato, anuncio);
        assert!(
            matches[0].termos.len() >= minimo,
            "{atividade}: {:?}",
            matches[0].termos
        );
    }
}

#[test]
fn periodo_livre_valida_mes_numerico_e_preserva_descricao() {
    assert_eq!(
        normalizar_periodo("7/2024 - atual").unwrap(),
        "jul/2024 - atual"
    );
    assert!(
        normalizar_periodo("13/2024 - atual")
            .unwrap_err()
            .contains("1 a 12")
    );
    assert!(normalizar_periodo("07/2024 - 00/2025").is_err());
    assert_eq!(
        normalizar_periodo("Fins de semana em 2024").unwrap(),
        "Fins de semana em 2024"
    );
}

#[test]
fn periodos_gerados_voltam_aos_menus_para_edicao() {
    for (periodo, esperado) in [
        ("", Some(PeriodoMenus::default())),
        (
            "jul/2022 - atual",
            Some(PeriodoMenus {
                inicio: Some((2022, Some(7))),
                fim: None,
                atual: true,
            }),
        ),
        (
            "2020 - mar/2021",
            Some(PeriodoMenus {
                inicio: Some((2020, None)),
                fim: Some((2021, Some(3))),
                atual: false,
            }),
        ),
        (
            "início em fev/2019",
            Some(PeriodoMenus {
                inicio: Some((2019, Some(2))),
                ..PeriodoMenus::default()
            }),
        ),
        (
            "até 2018",
            Some(PeriodoMenus {
                fim: Some((2018, None)),
                ..PeriodoMenus::default()
            }),
        ),
        (
            "Atividade atual",
            Some(PeriodoMenus {
                atual: true,
                ..PeriodoMenus::default()
            }),
        ),
        ("Fins de semana em 2024", None),
        ("2023", None),
    ] {
        assert_eq!(decompor_periodo(periodo), esperado, "{periodo}");
    }
}

#[test]
fn experiencia_registrada_volta_ao_assistente_sem_perder_campos() {
    let texto = formatar_experiencia(
        "Auxiliar de estoque",
        "Mercado Exemplo",
        "jul/2022 - atual",
        "Conferência de mercadorias.
- Separação de pedidos.",
        "Emprego formal",
    )
    .unwrap();
    let partes = partes_da_experiencia(&texto);
    assert_eq!(
        partes,
        PartesExperiencia {
            atividade: "Auxiliar de estoque".into(),
            organizacao: "Mercado Exemplo".into(),
            contexto: "Emprego formal".into(),
            periodo: "jul/2022 - atual".into(),
            tarefas: "Conferência de mercadorias.
Separação de pedidos."
                .into(),
        }
    );
    let refeito = formatar_experiencia(
        &partes.atividade,
        &partes.organizacao,
        &partes.periodo,
        &partes.tarefas,
        &partes.contexto,
    )
    .unwrap();
    assert_eq!(refeito, texto);

    let livre = partes_da_experiencia(
        "Apoio na horta
Regava as mudas",
    );
    assert_eq!(livre.atividade, "Apoio na horta");
    assert_eq!(livre.tarefas, "Regava as mudas");
}

#[test]
fn presets_tem_titulo_e_tarefas_no_mesmo_estilo() {
    assert_eq!(TITULOS_SETORES.len(), EXPERIENCIAS.len());
    for (titulo, (cargo, _)) in TITULOS_SETORES.iter().zip(CARGOS) {
        assert_eq!(titulo, cargo);
    }
    // As tarefas sugeridas seguem o estilo da entrevista: sem primeira pessoa.
    for &(setor, tarefas) in EXPERIENCIAS {
        for tarefa in tarefas {
            let primeira = tarefa.split_whitespace().next().unwrap();
            assert!(
                ![
                    "Fiz",
                    "Apoiei",
                    "Organizei",
                    "Separei",
                    "Conferi",
                    "Prestei"
                ]
                .contains(&primeira),
                "{setor}: {tarefa}"
            );
        }
    }
}

#[test]
fn perfil_usa_como_quando_a_experiencia_e_uma_funcao() {
    let com = |atividade: &str| {
        Candidato {
            experiencias: formatar_experiencia(atividade, "", "", "Tarefa.", "").unwrap(),
            ..pessoa("Pessoa Exemplo")
        }
        .perfil_profissional()
    };
    assert_eq!(
        com("Auxiliar de estoque"),
        "Experiência como auxiliar de estoque."
    );
    assert_eq!(
        com("Coleta e triagem de recicláveis"),
        "Experiência em coleta e triagem de recicláveis."
    );
}
