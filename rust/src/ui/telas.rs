use super::*;
use curriculo_solidario::dominio::{SECOES, caixa, encurtar, linhas};
use curriculo_solidario::experiencias::{blocos_experiencias, partes_da_experiencia};
use curriculo_solidario::presets::{CARGOS, CONTEXTOS, EXPERIENCIAS, MESES, SUGESTOES_GERAIS};
use visualizador::ZOOMS;

type CampoVisivel = (Campo, &'static str, &'static str, i32);

const CONTATO: &[CampoVisivel] = &[
    (
        Campo::Nome,
        "Nome no currículo *",
        "Ex.: Marina Santos (nome completo ou social).",
        30,
    ),
    (
        Campo::Cidade,
        "Cidade e estado",
        "Ex.: São Paulo, SP. Não é necessário ter endereço fixo.",
        30,
    ),
    (
        Campo::Telefone,
        "Telefone para contato",
        "Ex.: (11) 9XXXX-XXXX. O campo é opcional.",
        30,
    ),
    (
        Campo::ContatoReferencia,
        "Contato de referência autorizado",
        "Ex.: equipe da ONG · recados das 9h às 12h. Combine antes.",
        30,
    ),
    (
        Campo::Email,
        "E-mail",
        "Ex.: marina@example.org. O campo é opcional.",
        30,
    ),
];
const OBJETIVO: &[CampoVisivel] = &[(
    Campo::Objetivo,
    "Área ou trabalho desejado",
    "Ex.: auxiliar de cozinha ou apoio no preparo de refeições.",
    76,
)];
const FORMACAO: &[CampoVisivel] = &[
    (
        Campo::Formacao,
        "Escolaridade",
        "Ex.: ensino médio (EJA), cursando na escola do bairro.",
        94,
    ),
    (
        Campo::Cursos,
        "Cursos e certificações",
        "Um por linha. Ex.: Informática básica — oficina comunitária, 2025.",
        94,
    ),
];
const EXPERIENCIA: &[CampoVisivel] = &[(
    Campo::Experiencias,
    "Experiências de trabalho",
    "Ex.: Apoio na horta | Horta do bairro | 2024. Na linha seguinte, descreva uma tarefa e como ela foi feita.",
    210,
)];
const HABILIDADES: &[CampoVisivel] = &[
    (
        Campo::Competencias,
        "Habilidades",
        "Uma por linha. Ex.: Organização de materiais, atendimento ou preparo de alimentos.",
        116,
    ),
    (
        Campo::Idiomas,
        "Idiomas",
        "Ex.: Libras - Básico (inclua o nível que a pessoa reconhece).",
        90,
    ),
];

const ETAPAS: [(&str, &str, &str, &[CampoVisivel]); 5] = [
    (
        "Contato",
        "Como podemos chamar você?",
        "Somente o nome é obrigatório. Use o nome pelo qual a pessoa deseja ser chamada.",
        CONTATO,
    ),
    (
        "Objetivo profissional",
        "Que trabalho você procura?",
        "O perfil profissional será montado na revisão com as informações do cadastro.",
        OBJETIVO,
    ),
    (
        "Escolaridade e cursos",
        "O que você estudou?",
        "Estudos incompletos e cursos livres também podem ser incluídos.",
        FORMACAO,
    ),
    (
        "Experiências",
        "Conte o que você já fez",
        "Trabalho por conta própria, bicos, cooperativas, cuidado e atividades comunitárias também contam.",
        EXPERIENCIA,
    ),
    (
        "Habilidades e idiomas",
        "O que você sabe fazer?",
        "Valorize habilidades que a pessoa reconhece. Os campos desta etapa são opcionais.",
        HABILIDADES,
    ),
];

pub(super) fn etapa_do_campo(campo: Campo) -> Option<usize> {
    ETAPAS
        .iter()
        .position(|(_, _, _, campos)| campos.iter().any(|&(chave, _, _, _)| chave == campo))
}

impl App {
    pub(super) fn cabecalho(&mut self) {
        self.rotulo_id(
            Camada::Fixa,
            Lugar::novo(Borda::de(24), Borda::ate(24), 13, 38),
            Fonte::Marca,
            "Currículo Solidário",
            win::MARCA_ID,
        );
        self.rotulo_id(
            Camada::Fixa,
            Lugar::novo(Borda::de(25), Borda::ate(24), 47, 22),
            Fonte::Pequena,
            "Atendimento offline · Dados neste computador",
            win::SUBTITULO_ID,
        );
    }

    fn titulo(&mut self, titulo: &str, ajuda: &str) {
        self.rotulo(
            Camada::Corpo,
            Lugar::largura_toda(16, 39),
            Fonte::Titulo,
            titulo,
        );
        if !ajuda.is_empty() {
            self.rotulo(
                Camada::Corpo,
                Lugar::largura_toda(58, 43),
                Fonte::Normal,
                ajuda,
            );
        }
    }

    fn texto_corpo(&mut self, topo: i32, altura: i32, fonte: Fonte, texto: &str) -> HWND {
        self.rotulo(
            Camada::Corpo,
            Lugar::largura_toda(topo, altura),
            fonte,
            texto,
        )
    }

    fn acao_corpo(
        &mut self,
        topo: i32,
        largura: i32,
        texto: &str,
        acao: Acao,
        principal: bool,
    ) -> HWND {
        self.botao(
            Camada::Corpo,
            Lugar::novo(Borda::de(20), Borda::de(20 + largura), topo, 32),
            texto,
            acao,
            principal,
        )
    }

    fn rodape_esquerda(&mut self, texto: &str, acao: Acao) -> HWND {
        self.botao(
            Camada::Rodape,
            Lugar::novo(Borda::de(24), Borda::de(135), 33, 32),
            texto,
            acao,
            false,
        )
    }

    fn rodape_direita(&mut self, texto: &str, acao: Acao, largura: i32) -> HWND {
        self.botao(
            Camada::Rodape,
            Lugar::novo(Borda::ate(24 + largura), Borda::ate(24), 33, 32),
            texto,
            acao,
            true,
        )
    }

    pub(super) fn tela_inicio(&mut self) {
        self.titulo("Comece um atendimento", "Monte um currículo junto com a pessoa atendida. São seis etapas. Somente o nome é obrigatório.");
        self.foco_inicial = self.acao_corpo(109, 185, "Novo currículo", Acao::Novo, true);
        self.texto_corpo(169, 26, Fonte::Secao, "Retomar atendimento");
        self.texto_corpo(
            197,
            38,
            Fonte::Normal,
            "Encontre um cadastro salvo para editar os dados ou gerar um PDF.",
        );
        self.acao_corpo(239, 185, "Buscar cadastro", Acao::Busca, false);
        self.texto_corpo(299, 26, Fonte::Secao, "Proteger os cadastros");
        self.texto_corpo(
            327,
            38,
            Fonte::Normal,
            "Faça uma cópia de segurança, restaure uma planilha ou importe cadastros antigos.",
        );
        self.acao_corpo(369, 250, "Dados e cópias de segurança", Acao::Dados, false);
        self.texto_corpo(431, 44, Fonte::Pequena,
            "O currículo pode ser criado sem documentos, foto ou endereço fixo. Revise tudo com a pessoa antes de compartilhar.");
    }

    pub(super) fn tela_busca(&mut self) {
        self.titulo(
            "Continuar um atendimento",
            "Busque pelo nome e selecione um cadastro para editar os dados ou gerar o currículo.",
        );
        self.texto_corpo(101, 22, Fonte::Secao, "Nome da pessoa");
        self.busca = self.caixa(
            Lugar::novo(Borda::de(20), Borda::ate(129), 127, 30),
            "",
            false,
            false,
        );
        self.foco_inicial = self.busca;
        self.botao(
            Camada::Corpo,
            Lugar::novo(Borda::ate(122), Borda::ate(20), 125, 32),
            "Buscar",
            Acao::Pesquisar,
            true,
        );
        self.texto_busca = self.texto_corpo(171, 45, Fonte::Pequena, "");
        self.lista = self.lista(Lugar::largura_toda(222, 276), &["Nome", "Cidade"], false);
        self.rodape_esquerda("Início", Acao::Inicio);
        self.botao(
            Camada::Rodape,
            Lugar::novo(Borda::de(146), Borda::de(279), 33, 32),
            "Dados e cópias",
            Acao::Dados,
            false,
        );
        self.acoes_busca[0] = self.botao(
            Camada::Rodape,
            Lugar::novo(Borda::ate(324), Borda::ate(176), 33, 32),
            "Excluir cadastro",
            Acao::ExcluirCadastro,
            false,
        );
        self.acoes_busca[1] = self.botao(
            Camada::Rodape,
            Lugar::novo(Borda::ate(166), Borda::ate(24), 33, 32),
            "Abrir cadastro",
            Acao::AbrirCadastro,
            false,
        );
        self.pesquisar();
    }

    pub(super) fn tela_dados(&mut self) {
        self.titulo(
            "Dados e cópias de segurança",
            "Guarde uma cópia periódica em um local protegido, separado deste computador.",
        );
        self.texto_corpo(105, 25, Fonte::Secao, "Planilha de cadastros");
        let caminho = self.repositorio.caminho.to_string_lossy().into_owned();
        self.caixa(Lugar::largura_toda(139, 50), &caminho, true, true);
        self.texto_corpo(201, 48, Fonte::Pequena,
            "Feche a planilha no Excel antes de salvar. A cópia automática guarda a versão anterior.");
        let operacoes = [
            (
                "Salvar cópia de segurança",
                "Escolha onde guardar uma cópia da planilha atual.",
                Acao::Copiar,
            ),
            (
                "Restaurar cópia",
                "Valide uma cópia e preserve a planilha atual antes de substituí-la.",
                Acao::Restaurar,
            ),
            (
                "Importar cadastros da versão antiga",
                "Traga os dados compatíveis de uma base .db para uma planilha vazia.",
                Acao::Importar,
            ),
        ];
        for (indice, (botao, ajuda, acao)) in operacoes.into_iter().enumerate() {
            let y = 255 + i32::try_from(indice).unwrap() * 82;
            self.texto_corpo(y, 31, Fonte::Normal, ajuda);
            let controle = self.acao_corpo(y + 35, 302, botao, acao, false);
            if indice == 0 {
                self.foco_inicial = controle;
            }
        }
        self.status = self.texto_corpo(505, 64, Fonte::Pequena, "");
        self.rodape_esquerda("Início", Acao::Inicio);
    }

    fn rodape_formulario(&mut self) {
        let revisao = self.revisao();
        let etapa = self.form().etapa;
        let editando = self.form().editando_revisao;
        self.status = self.rotulo(
            Camada::Rodape,
            Lugar::novo(Borda::de(25), Borda::ate(24), 4, 25),
            Fonte::Pequena,
            "",
        );
        self.rodape_esquerda("Sair", Acao::Inicio);
        if etapa > 0 && !editando {
            self.botao(
                Camada::Rodape,
                Lugar::novo(Borda::de(144), Borda::de(219), 33, 32),
                "← Voltar",
                Acao::Voltar,
                false,
            );
        }
        self.botao(
            Camada::Rodape,
            Lugar::novo(Borda::ate(380), Borda::ate(224), 33, 32),
            "Salvar cadastro",
            Acao::Salvar,
            false,
        );
        let (texto, acao) = if revisao {
            ("Salvar e gerar PDF", Acao::Exportar)
        } else if editando {
            ("Voltar à revisão", Acao::Avancar)
        } else {
            ("Continuar →", Acao::Avancar)
        };
        self.rodape_direita(texto, acao, 188);
    }

    pub(super) fn tela_etapa(&mut self) {
        let etapa = self.form().etapa;
        let (nome, titulo, ajuda, campos) = ETAPAS[etapa];
        self.titulo(titulo, ajuda);
        self.texto_corpo(
            103,
            26,
            Fonte::Secao,
            &format!("Etapa {} de 6 · {nome}", etapa + 1),
        );
        self.rodape_formulario();

        let mut y = 146;
        if etapa == 3 {
            self.etapa_experiencias(campos[0], y);
        } else if etapa == 0 {
            self.campo_visivel(campos[0], Lugar::largura_toda, y);
            self.campo_visivel(campos[1], Lugar::esquerda, y + 111);
            self.campo_visivel(campos[2], Lugar::direita, y + 111);
            self.campo_visivel(campos[3], Lugar::esquerda, y + 222);
            self.campo_visivel(campos[4], Lugar::direita, y + 222);
        } else {
            for &campo in campos {
                y = self.campo_visivel(campo, Lugar::largura_toda, y);
            }
        }
    }

    fn etapa_experiencias(&mut self, campo: CampoVisivel, y: i32) {
        self.texto_corpo(y, 24, Fonte::Secao, "Adicionar experiência");
        let caminhos = [
            ("Entrevista guiada", Acao::Entrevista),
            ("Partir de um setor", Acao::NovaExperiencia(true)),
            ("Preencher em branco", Acao::NovaExperiencia(false)),
        ];
        for (i, (texto, acao)) in caminhos.into_iter().enumerate() {
            let botao = self.botao(
                Camada::Corpo,
                Lugar::coluna(i, 3, y + 30, 34),
                texto,
                acao,
                false,
            );
            if i == 0 {
                self.foco_inicial = botao;
            }
        }
        self.texto_corpo(
            y + 72,
            44,
            Fonte::Pequena,
            "Entrevista: pergunte uma tarefa de cada vez. Setor: marque as tarefas sugeridas que a pessoa realizou. Em branco: escreva atividade, local, período e tarefas.",
        );

        let y = y + 130;
        self.rotulo(
            Camada::Corpo,
            Lugar::novo(Borda::de(20), Borda::ate(210), y + 3, 26),
            Fonte::Secao,
            "Experiências no currículo",
        );
        self.botao(
            Camada::Corpo,
            Lugar::novo(Borda::ate(200), Borda::ate(20), y, 32),
            if self.texto_livre {
                "Ver como lista"
            } else {
                "Editar como texto"
            },
            Acao::TextoLivre(!self.texto_livre),
            false,
        );
        let y = y + 42;
        if self.texto_livre {
            self.campo_visivel(campo, Lugar::largura_toda, y);
            return;
        }
        let blocos: Vec<_> = blocos_experiencias(&self.form().pessoa.experiencias)
            .map(partes_da_experiencia)
            .collect();
        if blocos.is_empty() {
            self.texto_corpo(
                y,
                44,
                Fonte::Normal,
                "Nenhuma experiência adicionada ainda. Escolha uma das opções acima.",
            );
            return;
        }
        let lista = self.lista(
            Lugar::largura_toda(y, 170),
            &["Experiência", "Período"],
            false,
        );
        for (i, partes) in blocos.iter().enumerate() {
            let titulo = [partes.atividade.as_str(), &partes.organizacao]
                .into_iter()
                .filter(|texto| !texto.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let tarefas = linhas(&partes.tarefas)
                .filter(|l| !l.trim().is_empty())
                .count();
            let titulo = match tarefas {
                0 => titulo,
                1 => format!("{titulo} · 1 tarefa"),
                n => format!("{titulo} · {n} tarefas"),
            };
            win::preencher_lista(lista, i, &[&encurtar(&titulo, 120), &partes.periodo]);
        }
        self.selecao_exp = self.selecao_exp.min(blocos.len() - 1);
        win::selecionar_lista(lista, self.selecao_exp);
        self.lista_exp = lista;
        let acoes = [
            ("Editar", Acao::EditarExperiencia),
            ("Remover", Acao::RemoverExperiencia),
            ("↑ Subir", Acao::MoverExperiencia(-1)),
            ("↓ Descer", Acao::MoverExperiencia(1)),
        ];
        for (i, (texto, acao)) in acoes.into_iter().enumerate() {
            self.acoes_exp[i] = self.botao(
                Camada::Corpo,
                Lugar::coluna(i, 4, y + 180, 32),
                texto,
                acao,
                false,
            );
        }
        self.habilitar_experiencias();
    }

    fn campo_visivel(
        &mut self,
        (campo, rotulo, ajuda, altura): CampoVisivel,
        lugar: fn(i32, i32) -> Lugar,
        mut y: i32,
    ) -> i32 {
        let valor = self.form().pessoa.ler(campo).to_owned();
        self.rotulo(Camada::Corpo, lugar(y, 24), Fonte::Secao, rotulo);
        self.rotulo(Camada::Corpo, lugar(y + 26, 41), Fonte::Pequena, ajuda);
        y += 64;
        let opcoes = self.sugestoes(campo);
        if !opcoes.is_empty() {
            let controle = self.menu(
                Camada::Corpo,
                Lugar::novo(Borda::de(20), Borda::ate(203), y, 29),
                &opcoes.iter().map(String::as_str).collect::<Vec<_>>(),
                Some(0),
                None,
            );
            self.botao(
                Camada::Corpo,
                Lugar::novo(Borda::ate(193), Borda::ate(20), y - 2, 32),
                if campo == Campo::Objetivo {
                    "Usar cargo"
                } else {
                    "Adicionar sugestão"
                },
                Acao::Sugestao(campo, controle, opcoes),
                false,
            );
            y += 40;
        }
        let entrada = self.caixa(lugar(y, altura), &valor, altura > 30, false);
        self.campos.push((campo, entrada));
        if self.foco_inicial.is_null() {
            self.foco_inicial = entrada;
        }
        y + altura + 24
    }

    fn sugestoes(&self, campo: Campo) -> Vec<String> {
        let mut opcoes = Vec::new();
        if campo == Campo::Objetivo {
            opcoes.push("Escolher cargo sugerido".into());
            opcoes.extend(CARGOS.iter().map(|&(cargo, _)| cargo.to_owned()));
        } else if let Some((_, gerais)) = SUGESTOES_GERAIS
            .iter()
            .find(|&&(chave, _)| chave == campo.coluna())
        {
            opcoes.push("Escolher sugestão".into());
            if campo == Campo::Competencias {
                let objetivo = caixa(self.form().pessoa.objetivo.trim());
                if let Some(&(_, do_cargo)) =
                    CARGOS.iter().find(|&&(cargo, _)| caixa(cargo) == objetivo)
                {
                    opcoes.extend(do_cargo.iter().map(|&texto| texto.to_owned()));
                }
            }
            for &texto in *gerais {
                if !opcoes.iter().any(|opcao| opcao == texto) {
                    opcoes.push(texto.to_owned());
                }
            }
        }
        opcoes
    }

    pub(super) fn tela_revisao(&mut self) {
        self.rodape_formulario();
        self.botao(
            Camada::Abas,
            Lugar::novo(Borda::de(24), Borda::de(200), CABECALHO + 12, 33),
            "Dados do currículo",
            Acao::AbaPrevia(false),
            false,
        );
        self.botao(
            Camada::Abas,
            Lugar::novo(Borda::de(208), Borda::de(321), CABECALHO + 12, 33),
            "Prévia A4",
            Acao::AbaPrevia(true),
            false,
        );
        self.texto_corpo(14, 38, Fonte::Titulo, "Revisão do currículo");
        self.texto_corpo(
            56,
            24,
            Fonte::Pequena,
            "Etapa 6 de 6 · Confira o conteúdo antes de exportar.",
        );
        let modelo = self.form().modelo;
        let com_foto = modelo == Modelo::ComFoto;
        self.texto_corpo(92, 20, Fonte::Secao, "Modelo de PDF");
        let modelos = Modelo::TODOS.map(Modelo::nome);
        self.foco_inicial = self.menu(
            Camada::Corpo,
            Lugar::esquerda(119, 30),
            &modelos,
            Modelo::TODOS.iter().position(|&m| m == modelo),
            Some(Acao::Modelo),
        );
        if com_foto {
            self.botao(
                Camada::Corpo,
                Lugar::direita(117, 32),
                if self.form().foto.is_some() {
                    "Trocar foto"
                } else {
                    "Selecionar foto"
                },
                Acao::Foto,
                false,
            );
        }

        let versoes: Vec<_> = std::iter::once("Currículo geral".to_owned())
            .chain(
                self.form()
                    .versoes
                    .iter()
                    .map(|versao| format!("Vaga · {}", versao.cargo)),
            )
            .collect();
        self.texto_corpo(163, 21, Fonte::Secao, "Versão do currículo");
        let versao = self.menu(
            Camada::Corpo,
            Lugar::esquerda(190, 30),
            &versoes.iter().map(String::as_str).collect::<Vec<_>>(),
            Some(self.form().versao.map_or(0, |i| i + 1)),
            Some(Acao::Versao),
        );
        win::habilitar(versao, versoes.len() > 1);
        self.botao(
            Camada::Corpo,
            Lugar::direita(188, 32),
            "Adaptar para vaga",
            Acao::EditarVaga,
            false,
        );
        let mut y = 237;
        if let Some(pdf) = self.form().pdf.clone() {
            self.texto_corpo(y, 22, Fonte::Secao, "PDF pronto para conferir ou imprimir");
            self.foco_inicial = self.botao(
                Camada::Corpo,
                Lugar::esquerda(y + 29, 32),
                "Abrir PDF",
                Acao::AbrirArquivo(pdf.clone()),
                false,
            );
            if let Some(pasta) = pdf.parent() {
                self.botao(
                    Camada::Corpo,
                    Lugar::direita(y + 29, 32),
                    "Abrir pasta",
                    Acao::AbrirArquivo(pasta.to_owned()),
                    false,
                );
            }
            y += 78;
        }
        let pessoa = self.form().pessoa_para_pdf();
        if self.form().versao.is_some() {
            self.texto_corpo(
                y,
                42,
                Fonte::Pequena,
                "Para trocar os itens desta versão, use Adaptar para vaga.",
            );
            y += 45;
        }
        let contatos = [
            ("Cidade", pessoa.cidade.as_str()),
            ("Telefone", &pessoa.telefone),
            ("E-mail", &pessoa.email),
            ("Contato de referência", &pessoa.contato_referencia),
        ];
        let nome = if pessoa.nome.is_empty() {
            "Nome pendente"
        } else {
            &pessoa.nome
        };
        let mut dados = vec![nome.to_owned()];
        dados.extend(
            contatos
                .into_iter()
                .filter(|(_, valor)| !valor.is_empty())
                .map(|(rotulo, valor)| format!("{rotulo}: {valor}")),
        );
        y = self.grupo_revisao(
            y,
            "Nome e contatos no PDF",
            &dados.join("\n"),
            "Editar contatos",
            0,
        );
        if pessoa.telefone.is_empty()
            && pessoa.email.is_empty()
            && pessoa.contato_referencia.is_empty()
        {
            self.texto_corpo(y - 5, 44, Fonte::Pequena, "Como a empresa pode retornar? Inclua um contato direto ou uma referência autorizada.");
            y += 45;
        }
        let perfil = pessoa.perfil_profissional();
        for &(campo, rotulo) in SECOES {
            let valor = if campo == Campo::Objetivo {
                &perfil
            } else {
                pessoa.ler(campo)
            };
            let acao = match campo {
                Campo::Objetivo => "Editar objetivo".into(),
                Campo::Cursos => "Editar cursos".into(),
                _ => format!("Editar {}", rotulo.to_lowercase()),
            };
            y = self.grupo_revisao(y, rotulo, valor, &acao, etapa_do_campo(campo).unwrap());
        }
        self.barra_previa();
    }

    fn grupo_revisao(
        &mut self,
        y: i32,
        titulo: &str,
        texto: &str,
        acao: &str,
        etapa: usize,
    ) -> i32 {
        self.rotulo(
            Camada::Corpo,
            Lugar::esquerda(y + 3, 26),
            Fonte::Secao,
            titulo,
        );
        self.botao(
            Camada::Corpo,
            Lugar::direita(y, 32),
            acao,
            Acao::Editar(etapa),
            false,
        );
        if texto.trim().is_empty() {
            self.texto_corpo(
                y + 40,
                23,
                Fonte::Pequena,
                "Em branco · seção omitida do PDF",
            );
            y + 80
        } else {
            let linhas = linhas(texto)
                .map(|t| t.chars().count().div_ceil(49).max(1))
                .sum::<usize>();
            let altura = 24 + 20 * linhas.clamp(1, 6) as i32;
            self.caixa(Lugar::largura_toda(y + 40, altura), texto, true, true);
            y + altura + 61
        }
    }

    fn barra_previa(&mut self) {
        let anterior = self.botao(
            Camada::Previa,
            Lugar::novo(Borda::de(0), Borda::de(45), 0, 33),
            "‹",
            Acao::Pagina(-1),
            false,
        );
        let contador = self.rotulo(
            Camada::Previa,
            Lugar::novo(Borda::de(53), Borda::de(168), 7, 30),
            Fonte::Pequena,
            "Página —",
        );
        let proxima = self.botao(
            Camada::Previa,
            Lugar::novo(Borda::de(176), Borda::de(221), 0, 33),
            "›",
            Acao::Pagina(1),
            false,
        );
        self.menu(
            Camada::Previa,
            Lugar::novo(Borda::ate(154), Borda::ate(0), 0, 32),
            &ZOOMS,
            Some(self.visualizador.zoom),
            Some(Acao::Zoom),
        );
        let status = self.rotulo(
            Camada::Previa,
            Lugar::novo(Borda::de(2), Borda::ate(154), 45, 42),
            Fonte::Pequena,
            "",
        );
        let tentar = self.botao(
            Camada::Previa,
            Lugar::novo(Borda::ate(151), Borda::ate(0), 43, 32),
            "Tentar novamente",
            Acao::TentarPrevia,
            false,
        );
        self.previa = Some(PreviaControles {
            anterior,
            proxima,
            contador,
            status,
            tentar,
        });
    }

    fn entrada_aux(
        &mut self,
        chave: Auxiliar,
        rotulo: &str,
        exemplo: &str,
        y: i32,
        altura: i32,
        valor: &str,
    ) -> HWND {
        self.texto_corpo(y, 24, Fonte::Secao, rotulo);
        if !exemplo.is_empty() {
            self.texto_corpo(y + 24, 25, Fonte::Pequena, exemplo);
        }
        let y = y + if exemplo.is_empty() { 28 } else { 54 };
        let controle = self.caixa(Lugar::largura_toda(y, altura), valor, altura > 34, false);
        self.auxiliares.insert(chave, controle);
        controle
    }

    fn rodape_apoio(&mut self, acao: Acao, verbo: &str) {
        self.rodape_esquerda("Cancelar", Acao::Cancelar);
        self.rodape_direita(verbo, acao, 208);
    }

    pub(super) fn tela_entrevista(&mut self) {
        self.titulo(
            "Entrevista guiada",
            "Pergunte uma tarefa de cada vez. Campos opcionais podem ficar em branco.",
        );
        self.foco_inicial = self.entrada_aux(
            Auxiliar::Atividade,
            "Qual era a atividade? *",
            "Ex.: Coleta e triagem de recicláveis",
            100,
            30,
            "",
        );
        self.entrada_aux(
            Auxiliar::Acao,
            "O que você fazia? *",
            "Ex.: Eu separava papelão e plástico",
            197,
            30,
            "",
        );
        self.entrada_aux(
            Auxiliar::Materiais,
            "Que materiais ou ferramentas usava?",
            "Ex.: Luvas e sacos separados · opcional",
            294,
            30,
            "",
        );
        self.entrada_aux(
            Auxiliar::Finalidade,
            "Para que servia essa tarefa?",
            "Ex.: Encaminhar os materiais à reciclagem · opcional",
            391,
            30,
            "",
        );
        self.acao_corpo(487, 170, "Montar frase", Acao::MontarFrase, false);
        self.status = self.rotulo(
            Camada::Corpo,
            Lugar::novo(Borda::de(200), Borda::ate(20), 487, 34),
            Fonte::Pequena,
            "Monte uma frase para cada tarefa. As perguntas são limpas para a próxima.",
        );
        self.entrada_aux(
            Auxiliar::Tarefas,
            "Tarefas para o currículo",
            "Revise o texto com a pessoa. Uma tarefa por linha.",
            538,
            108,
            "",
        );
        self.rodape_apoio(Acao::ContinuarEntrevista, "Continuar →");
    }

    /// Opções do menu de tipo de trabalho. Um valor antigo fora da lista é mantido
    /// como opção extra para não se perder ao editar.
    pub(super) fn opcoes_contexto(atual: &str) -> Vec<&str> {
        let mut opcoes: Vec<&str> = std::iter::once("Não informar")
            .chain(CONTEXTOS.iter().copied())
            .collect();
        if !atual.is_empty() && !CONTEXTOS.iter().any(|c| caixa(c) == caixa(atual)) {
            opcoes.push(atual);
        }
        opcoes
    }

    pub(super) fn tela_experiencia(&mut self) {
        let r = self.rascunho.clone();
        let titulo = if r.indice.is_some() {
            "Editar experiência"
        } else {
            "Adicionar uma experiência"
        };
        let ajuda = if r.com_setor {
            "Escolha um setor e marque só as tarefas que a pessoa confirmou. Ajuste o texto com ela, se precisar."
        } else if r.da_entrevista {
            "Confira as tarefas montadas na entrevista. Local, tipo de trabalho e período são opcionais."
        } else {
            "Bicos, cuidado e apoio comunitário também contam. Registre as tarefas confirmadas pela pessoa."
        };
        self.titulo(titulo, ajuda);
        let mut y = 100;

        if r.com_setor {
            self.texto_corpo(y, 24, Fonte::Secao, "Setor");
            let setores: Vec<_> = std::iter::once("Escolha um setor")
                .chain(EXPERIENCIAS.iter().map(|&(setor, _)| setor))
                .collect();
            let controle = self.menu(
                Camada::Corpo,
                Lugar::largura_toda(y + 30, 29),
                &setores,
                Some(r.setor.map_or(0, |i| i + 1)),
                Some(Acao::Preset),
            );
            self.foco_inicial = controle;
            self.auxiliares.insert(Auxiliar::Setor, controle);
            y += 77;
            self.texto_corpo(y, 24, Fonte::Secao, "Tarefas sugeridas");
            if let Some(setor) = r.setor {
                self.texto_corpo(
                    y + 24,
                    25,
                    Fonte::Pequena,
                    "Marque somente o que a pessoa realizou. Nenhuma tarefa vem marcada.",
                );
                y += 58;
                for (i, &tarefa) in EXPERIENCIAS[setor].1.iter().enumerate() {
                    let marcada = r.marcadas.get(i).copied().unwrap_or(false);
                    let controle = self.marcada(Lugar::largura_toda(y, 66), tarefa, marcada, None);
                    self.auxiliares.insert(Auxiliar::Tarefa(i), controle);
                    y += 72;
                }
            } else {
                self.texto_corpo(
                    y + 24,
                    25,
                    Fonte::Pequena,
                    "Escolha um setor para ver as tarefas sugeridas.",
                );
                y += 58;
            }
            self.entrada_aux(
                Auxiliar::Tarefas,
                "Outras tarefas ou ajustes (opcional)",
                "Uma por linha. Use para tarefas fora da lista ou para reescrever uma sugestão.",
                y + 6,
                90,
                &r.tarefas,
            );
            y += 6 + 54 + 90 + 20;
        }

        let atividade = self.entrada_aux(
            Auxiliar::Atividade,
            "Atividade ou cargo *",
            "Ex.: Auxiliar de estoque ou Montagem de kits de doação",
            y,
            30,
            &r.atividade,
        );
        if !r.com_setor {
            self.foco_inicial = atividade;
        }
        self.entrada_aux(
            Auxiliar::Organizacao,
            "Empresa, ONG ou grupo (opcional)",
            "Ex.: Associação do bairro",
            y + 98,
            30,
            &r.organizacao,
        );
        let y = y + 196;
        self.texto_corpo(y, 25, Fonte::Secao, "Tipo de trabalho (opcional)");
        let contextos = Self::opcoes_contexto(&r.contexto);
        let indice = contextos
            .iter()
            .skip(1)
            .position(|c| caixa(c) == caixa(&r.contexto))
            .map_or(0, |i| i + 1);
        let controle = self.menu(
            Camada::Corpo,
            Lugar::largura_toda(y + 30, 29),
            &contextos,
            Some(indice),
            None,
        );
        self.auxiliares.insert(Auxiliar::Contexto, controle);
        let y = self.seletor_periodo(y + 76, &r);

        if !r.com_setor {
            self.entrada_aux(
                Auxiliar::Tarefas,
                "Tarefas confirmadas pela pessoa",
                "Uma por linha. Ex.: Conferência dos pedidos pela lista antes da retirada.",
                y,
                132,
                &r.tarefas,
            );
        }
        let verbo = if r.indice.is_some() {
            "Salvar alterações"
        } else {
            "Adicionar ao currículo"
        };
        self.rodape_apoio(Acao::ConfirmarExperiencia, verbo);
    }

    /// Cria os menus de período e a descrição livre. Retorna o topo do próximo bloco.
    fn seletor_periodo(&mut self, y: i32, r: &Rascunho) -> i32 {
        self.texto_corpo(y, 24, Fonte::Secao, "Período (opcional)");
        let meses: Vec<_> = std::iter::once("Mês")
            .chain(MESES.iter().copied())
            .collect();
        let anos: Vec<_> = std::iter::once("Ano".to_owned())
            .chain((1930..=win::ano_atual()).rev().map(|ano| ano.to_string()))
            .collect();
        let anos: Vec<_> = anos.iter().map(String::as_str).collect();
        let grupos = [
            (y + 38, "De", Auxiliar::MesInicio, Auxiliar::AnoInicio, 0),
            (y + 85, "Até", Auxiliar::MesFim, Auxiliar::AnoFim, 2),
        ];
        for (topo, texto, chave_mes, chave_ano, base) in grupos {
            self.rotulo(
                Camada::Corpo,
                Lugar::novo(Borda::de(20), Borda::de(62), topo + 3, 25),
                Fonte::Normal,
                texto,
            );
            let mes = self.menu(
                Camada::Corpo,
                Lugar::novo(Borda::de(69), Borda::de(211), topo, 29),
                &meses,
                Some(r.menus_periodo[base]),
                None,
            );
            let ano = self.menu(
                Camada::Corpo,
                Lugar::novo(Borda::de(222), Borda::de(312), topo, 29),
                &anos,
                Some(r.menus_periodo[base + 1]),
                None,
            );
            self.auxiliares.insert(chave_mes, mes);
            self.auxiliares.insert(chave_ano, ano);
            if base == 2 && r.atual {
                win::habilitar(mes, false);
                win::habilitar(ano, false);
            }
        }
        let atual = self.marcada(
            Lugar::novo(Borda::de(327), Borda::ate(20), y + 85, 31),
            "Atividade atual",
            r.atual,
            Some(Acao::AtividadeAtual),
        );
        self.auxiliares.insert(Auxiliar::Atual, atual);
        self.entrada_aux(
            Auxiliar::Periodo,
            "Ou descreva o período",
            "Use se a pessoa não lembrar mês e ano. Ex.: Fins de semana em 2024.",
            y + 130,
            30,
            &r.periodo_livre,
        );
        y + 130 + 54 + 30 + 20
    }

    pub(super) fn tela_vaga(&mut self) {
        self.titulo("Adaptar para uma vaga", "Compare o anúncio com o cadastro para escolher as experiências e habilidades que entram no PDF.");
        let cargo = self.vaga.cargo.clone();
        let anuncio = self.vaga.anuncio.clone();
        self.foco_inicial = self.entrada_aux(
            Auxiliar::Cargo,
            "Cargo ou área da vaga *",
            "Ex.: Auxiliar de estoque",
            114,
            30,
            &cargo,
        );
        self.entrada_aux(
            Auxiliar::Anuncio,
            "Cole o anúncio (opcional)",
            "Ex.: Conferir mercadorias e separar pedidos.",
            216,
            199,
            &anuncio,
        );
        self.rodape_apoio(Acao::CompararVaga, "Comparar com cadastro");
    }

    pub(super) fn tela_selecao_vaga(&mut self) {
        let cargo = encurtar(&self.vaga.cargo, 45);
        self.titulo(&cargo, "Marque os itens que vão aparecer nesta versão. Os itens com mais termos em comum vêm primeiro.");
        for (grupo, titulo) in ["Experiências", "Habilidades"].into_iter().enumerate() {
            let y = 104 + grupo as i32 * 206;
            let itens = self.vaga.grupos[grupo].clone();
            self.texto_corpo(y, 24, Fonte::Secao, titulo);
            if itens.is_empty() {
                self.texto_corpo(y + 31, 34, Fonte::Pequena, "Nenhum item no cadastro.");
                continue;
            }
            let lista = self.lista(
                Lugar::largura_toda(y + 31, 163),
                &["Incluir no PDF", "Em comum"],
                true,
            );
            self.listas_vaga[grupo] = lista;
            if self.foco_inicial.is_null() {
                self.foco_inicial = lista;
            }
            let correspondencia = itens.iter().any(|item| !item.termos.is_empty());
            let registrada = self
                .form()
                .versoes
                .iter()
                .find(|v| caixa(&v.cargo) == caixa(&self.vaga.cargo));
            let anterior = self.vaga.anteriores.as_ref().filter(|(cargo, anuncio, _)| {
                cargo == &self.vaga.cargo && anuncio == &self.vaga.anuncio
            });
            for (indice, item) in itens.iter().enumerate() {
                let termos = item
                    .termos
                    .iter()
                    .take(6)
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                win::preencher_lista(lista, indice, &[&encurtar(&item.texto, 155), &termos]);
                let marcado = if let Some((_, _, escolhas)) = anterior {
                    escolhas[grupo].get(indice).copied().unwrap_or(false)
                } else if let Some(versao) = registrada.filter(|_| self.vaga.anuncio.is_empty()) {
                    (if grupo == 0 {
                        &versao.experiencias
                    } else {
                        &versao.habilidades
                    })
                    .contains(&item.texto)
                } else {
                    !correspondencia || !item.termos.is_empty()
                };
                win::marcar_lista(lista, indice, marcado);
            }
            win::selecionar_lista(lista, 0);
        }
        self.botao(
            Camada::Rodape,
            Lugar::novo(Borda::de(24), Borda::de(183), 33, 32),
            "← Voltar ao anúncio",
            Acao::VoltarAnuncio,
            false,
        );
        let usar = self.rodape_direita("Usar nesta versão", Acao::UsarVaga, 187);
        if self.foco_inicial.is_null() {
            self.foco_inicial = usar;
        }
    }
}
