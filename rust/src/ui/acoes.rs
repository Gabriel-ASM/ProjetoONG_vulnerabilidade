use super::*;
use curriculo_solidario::curriculo::{gerar_curriculo, nome_pdf, preparar_foto};
use curriculo_solidario::dominio::{caixa, linhas, validar_campo_atualizado};
use curriculo_solidario::experiencias::{
    Data, blocos_experiencias, decompor_periodo, formatar_experiencia, formatar_periodo,
    frase_da_entrevista, partes_da_experiencia,
};
use curriculo_solidario::presets::{EXPERIENCIAS, MESES, TITULOS_SETORES};
use curriculo_solidario::vagas::{cargo_para_vaga, comparar_com_vaga};
use std::path::Path;

const XLSX: &str = "Planilhas Excel (*.xlsx)\0*.xlsx\0";
const PDF: &str = "Arquivo PDF (*.pdf)\0*.pdf\0";
const SQLITE: &str = "Banco SQLite (*.db)\0*.db\0";
const IMAGENS: &str = "Fotos JPG e PNG\0*.jpg;*.jpeg;*.png\0";

impl App {
    pub(super) fn acionar(&mut self, acao: Acao, controle: HWND) -> Resultado<()> {
        match acao {
            Acao::Inicio => {
                if self.confirmar_saida() {
                    self.inicio();
                }
            }
            Acao::Novo => self.abrir_atendimento(Candidato::default()),
            Acao::Busca => self.escolher(Tela::Busca),
            Acao::Pesquisar => self.pesquisar(),
            Acao::AbrirCadastro => self.evento_do_cadastro(),
            Acao::ExcluirCadastro => self.excluir_cadastro()?,
            Acao::Dados => self.escolher(Tela::Dados),
            Acao::Copiar => self.copiar()?,
            Acao::Restaurar => self.restaurar()?,
            Acao::Importar => self.importar()?,
            Acao::Avancar => self.mudar(true),
            Acao::Voltar => self.mudar(false),
            Acao::Salvar => {
                self.salvar()?;
            }
            Acao::Exportar => self.exportar()?,
            Acao::Editar(etapa) => {
                self.form_mut().editando_revisao = true;
                self.form_mut().etapa = etapa;
                self.escolher(Tela::Formulario);
            }
            Acao::Sugestao(campo, menu, opcoes) => {
                if let Some(texto) = win::indice_menu(menu)
                    .filter(|&i| i > 0)
                    .and_then(|i| opcoes.get(i))
                {
                    self.aplicar_sugestao(campo, texto);
                }
            }
            Acao::Entrevista => self.abrir_apoio(Tela::Entrevista),
            Acao::MontarFrase => self.montar_frase()?,
            Acao::ContinuarEntrevista => self.continuar_entrevista()?,
            Acao::NovaExperiencia(com_setor) => self.abrir_rascunho(Rascunho {
                com_setor,
                ..Rascunho::default()
            }),
            Acao::EditarExperiencia => self.editar_experiencia(),
            Acao::RemoverExperiencia => self.remover_experiencia(),
            Acao::MoverExperiencia(delta) => self.mover_experiencia(delta),
            Acao::TextoLivre(ativar) => {
                self.recolher();
                self.texto_livre = ativar;
                self.escolher(Tela::Formulario);
                let alvo = if ativar {
                    self.campos
                        .iter()
                        .find(|&&(campo, _)| campo == Campo::Experiencias)
                        .map(|&(_, controle)| controle)
                } else {
                    (!self.lista_exp.is_null()).then_some(self.lista_exp)
                };
                if let Some(alvo) = alvo {
                    self.focar(alvo);
                }
            }
            Acao::Preset => self.trocar_setor(),
            Acao::AtividadeAtual => {
                let fim = !win::marcado(self.aux(Auxiliar::Atual));
                win::habilitar(self.aux(Auxiliar::MesFim), fim);
                win::habilitar(self.aux(Auxiliar::AnoFim), fim);
            }
            Acao::ConfirmarExperiencia => self.confirmar_experiencia()?,
            Acao::Cancelar => self.cancelar_apoio(),
            Acao::RetomarFormulario => self.escolher(Tela::Formulario),
            Acao::Modelo => {
                if let Some(modelo) =
                    win::indice_menu(controle).and_then(|i| Modelo::TODOS.get(i).copied())
                {
                    self.form_mut().modelo = modelo;
                    self.atualizar_revisao();
                }
            }
            Acao::Foto => self.selecionar_foto()?,
            Acao::EditarVaga => {
                let form = self.form();
                self.vaga = EdicaoVaga {
                    cargo: form
                        .versao
                        .map(|i| form.versoes[i].cargo.clone())
                        .unwrap_or_default(),
                    ..EdicaoVaga::default()
                };
                self.escolher(Tela::Vaga);
            }
            Acao::CompararVaga => self.comparar_vaga()?,
            Acao::VoltarAnuncio => {
                self.vaga.anteriores = Some((
                    self.vaga.cargo.clone(),
                    self.vaga.anuncio.clone(),
                    self.escolhas(),
                ));
                self.escolher(Tela::Vaga);
                self.focar(self.aux(Auxiliar::Anuncio));
            }
            Acao::UsarVaga => self.usar_vaga(),
            Acao::Versao => {
                self.form_mut().versao = win::indice_menu(controle).and_then(|i| i.checked_sub(1));
                self.atualizar_revisao();
            }
            Acao::AbaPrevia(mostrar) => {
                self.form_mut().aba_previa = mostrar;
                self.organizar();
            }
            Acao::Pagina(delta) => {
                self.visualizador.ir(delta);
                self.solicitar_previa();
                self.organizar_previa();
            }
            Acao::Zoom => {
                self.visualizador.zoom = win::indice_menu(controle).unwrap_or(1);
                self.visualizador.barras(self.raster);
            }
            Acao::TentarPrevia => {
                self.visualizador.tentar();
                self.solicitar_previa();
                self.organizar_previa();
            }
            Acao::AbrirArquivo(caminho) => win::abrir(self.janela, &caminho)?,
        }
        Ok(())
    }

    pub(super) fn inicio(&mut self) {
        self.atendimento = None;
        self.vaga = EdicaoVaga::default();
        self.rascunho = Rascunho::default();
        self.texto_livre = false;
        self.selecao_exp = 0;
        self.encontrados.clear();
        self.visualizador.reiniciar();
        self.escolher(Tela::Inicio);
    }

    fn abrir_atendimento(&mut self, pessoa: Candidato) {
        let mensagem = if pessoa.id.is_empty() {
            String::new()
        } else {
            "Cadastro salvo.".into()
        };
        self.atendimento = Some(Atendimento {
            original: pessoa.clone(),
            pessoa,
            mensagem,
            ..Atendimento::default()
        });
        self.encontrados.clear();
        self.texto_livre = false;
        self.selecao_exp = 0;
        self.visualizador.reiniciar();
        self.visualizador.zoom = 1;
        self.escolher(Tela::Formulario);
    }

    pub(super) fn recolher(&mut self) {
        if let Some(form) = self.atendimento.as_mut() {
            for &(campo, controle) in &self.campos {
                form.pessoa
                    .definir(campo, win::texto(controle).trim().to_owned());
            }
        }
    }

    pub(super) fn campo_alterado(&mut self, controle: HWND) {
        if let Some(&(campo, _)) = self
            .campos
            .iter()
            .find(|&&(_, entrada)| entrada == controle)
        {
            let valor = win::texto(controle).trim().to_owned();
            let form = self.form_mut();
            form.pessoa.definir(campo, valor);
            if form.pessoa != form.original {
                form.pdf = None;
            }
            self.erro_campo = None;
            self.status_formulario();
        }
    }

    pub(super) fn status_formulario(&self) {
        if self.tela == Tela::Formulario {
            let form = self.form();
            let texto = if let Some(erro) = &self.erro_campo {
                erro
            } else if form.pessoa == form.original {
                &form.mensagem
            } else {
                "Alterações pendentes"
            };
            win::definir_status(self.status, texto, self.erro_campo.is_some());
        }
    }

    fn mudar(&mut self, avancar: bool) {
        self.recolher();
        if avancar && !self.validar_campos(false) {
            return;
        }
        let form = self.form_mut();
        form.etapa = if form.editando_revisao {
            form.editando_revisao = false;
            REVISAO
        } else if avancar {
            (form.etapa + 1).min(REVISAO)
        } else {
            form.etapa.saturating_sub(1)
        };
        self.escolher(Tela::Formulario);
    }

    fn validar_campos(&mut self, todos: bool) -> bool {
        let etapa = self.form().etapa;
        for &campo in Campo::TODOS {
            let Some(destino) = telas::etapa_do_campo(campo) else {
                continue;
            };
            if !todos && destino != etapa {
                continue;
            }
            let form = self.form();
            let anterior = (!form.original.id.is_empty()).then(|| form.original.ler(campo));
            if let Err(erro) = validar_campo_atualizado(campo, form.pessoa.ler(campo), anterior) {
                if destino != etapa {
                    let form = self.form_mut();
                    form.etapa = destino;
                    form.editando_revisao = etapa == REVISAO;
                    self.escolher(Tela::Formulario);
                }
                if let Some(&(_, controle)) = self.campos.iter().find(|&&(chave, _)| chave == campo)
                {
                    self.focar(controle);
                }
                self.erro_campo = Some(erro);
                self.status_formulario();
                return false;
            }
        }
        true
    }

    fn salvar(&mut self) -> Resultado<bool> {
        self.recolher();
        if !self.validar_campos(true) {
            return Ok(false);
        }
        let form = self.atendimento.as_mut().unwrap();
        self.repositorio
            .salvar(&mut form.pessoa, Some(&form.original))?;
        if form.pessoa != form.original {
            form.pdf = None;
        }
        form.original.clone_from(&form.pessoa);
        form.mensagem = "Cadastro salvo. Você pode retomá-lo pela busca.".into();
        self.status_formulario();
        self.avisar_backup();
        Ok(true)
    }

    fn exportar(&mut self) -> Resultado<()> {
        self.recolher();
        if !self.validar_campos(true) {
            return Ok(());
        }
        let form = self.form();
        if form.modelo == Modelo::ComFoto && form.foto.is_none() {
            return Err("Use Selecionar foto ou escolha outro modelo de currículo.".into());
        }
        let pessoa = form.pessoa_para_pdf();
        let nome = nome_pdf(form.versao.map(|_| pessoa.objetivo.as_str()));
        let Some(destino) = win::dialogo(
            self.janela,
            "Salvar currículo em PDF",
            PDF,
            "pdf",
            &nome,
            None,
            true,
        )?
        else {
            return Ok(());
        };
        let extensao_pdf = |caminho: &Path| {
            caminho
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
        };
        if !extensao_pdf(&destino)
            || destino
                .canonicalize()
                .is_ok_and(|real| !extensao_pdf(&real))
        {
            return Err("Escolha um destino com a extensão .pdf.".into());
        }
        if !self.salvar()? {
            return Ok(());
        }
        let form = self.form_mut();
        if let Err(erro) = gerar_curriculo(&pessoa, &destino, form.modelo, form.foto.as_deref()) {
            form.mensagem =
                "Cadastro salvo. PDF pendente. Escolha Salvar e gerar PDF para tentar novamente."
                    .into();
            self.status_formulario();
            return Err(erro);
        }
        form.mensagem = format!(
            "PDF salvo em {}.",
            destino.file_name().unwrap_or_default().to_string_lossy()
        );
        form.pdf = Some(destino);
        self.escolher(Tela::Formulario);
        Ok(())
    }

    fn avisar_backup(&self) {
        if let Some(copia) = &self.repositorio.aviso_backup {
            win::informacao(
                self.janela,
                "Atualização salva",
                &format!(
                    "A cópia automática não foi atualizada. A planilha anterior está em:\n{}",
                    copia.display()
                ),
            );
        }
    }

    pub(super) fn pesquisar(&mut self) {
        let pesquisa = win::texto(self.busca);
        let pesquisa = pesquisa.trim();
        win::esvaziar_lista(self.lista);
        self.encontrados.clear();
        let mensagem = match self.repositorio.listar(pesquisa) {
            Ok(pessoas) if pessoas.is_empty() && pesquisa.is_empty() => {
                "Ainda não há cadastros. Volte ao início para criar um currículo.".to_owned()
            }
            Ok(pessoas) if pessoas.is_empty() => {
                "Nenhum resultado. Confira o nome ou limpe a busca.".to_owned()
            }
            Ok(pessoas) => {
                for (i, pessoa) in pessoas.iter().enumerate() {
                    win::preencher_lista(self.lista, i, &[&pessoa.nome, &pessoa.cidade]);
                }
                win::selecionar_lista(self.lista, 0);
                self.encontrados = pessoas;
                format!(
                    "{} cadastro(s). Selecione um resultado para abrir.",
                    self.encontrados.len()
                )
            }
            Err(erro) => erro,
        };
        win::definir_texto(self.texto_busca, &mensagem);
        self.habilitar_busca();
    }

    pub(super) fn habilitar_busca(&self) {
        let tem_selecao = win::selecionado_lista(self.lista).is_some();
        for botao in self.acoes_busca {
            win::habilitar(botao, tem_selecao);
        }
    }

    pub(super) fn evento_do_cadastro(&mut self) {
        if let Some(pessoa) =
            win::selecionado_lista(self.lista).and_then(|i| self.encontrados.get(i).cloned())
        {
            self.abrir_atendimento(pessoa);
        }
    }

    fn excluir_cadastro(&mut self) -> Resultado<()> {
        let Some(pessoa) = win::selecionado_lista(self.lista).and_then(|i| self.encontrados.get(i))
        else {
            return Ok(());
        };
        if win::perguntar(
            self.janela,
            "Excluir cadastro?",
            "Excluir a pessoa selecionada? A cópia de segurança anterior e os PDFs exportados podem continuar contendo seus dados.",
        ) {
            self.repositorio.excluir(&pessoa.id, Some(pessoa))?;
            self.avisar_backup();
            self.pesquisar();
        }
        Ok(())
    }

    fn copiar(&mut self) -> Resultado<()> {
        if !self.repositorio.caminho.exists() {
            win::informacao(self.janela, "Sem cadastros", "Salve um cadastro primeiro.");
            return Ok(());
        }
        if let Some(destino) = win::dialogo(
            self.janela,
            "Salvar cópia de segurança",
            XLSX,
            "xlsx",
            "Copia_cadastros.xlsx",
            None,
            true,
        )? {
            self.repositorio.copiar(&destino)?;
            win::definir_texto(self.status, "Cópia de segurança salva.");
            self.painel.revelar(self.status);
        }
        Ok(())
    }

    fn restaurar(&mut self) -> Resultado<()> {
        let origem = win::dialogo(
            self.janela,
            "Selecionar cópia de segurança",
            XLSX,
            "xlsx",
            "",
            self.repositorio
                .caminho
                .parent()
                .filter(|pasta| pasta.is_dir()),
            false,
        )?;
        if let Some(origem) = origem
            && win::perguntar(
                self.janela,
                "Restaurar esta cópia?",
                "A cópia selecionada passará a ser a base usada pelo aplicativo. A planilha atual será guardada em um arquivo separado.",
            )
        {
            let anterior = self.repositorio.restaurar(&origem)?;
            let mut mensagem =
                "Cópia restaurada. Volte à busca para consultar os cadastros.".to_owned();
            if let Some(anterior) = anterior {
                mensagem.push_str(&format!(
                    "\nA base anterior foi guardada como {}.",
                    anterior.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
            win::definir_texto(self.status, &mensagem);
            self.painel.revelar(self.status);
        }
        Ok(())
    }

    fn importar(&mut self) -> Resultado<()> {
        if let Some(origem) = win::dialogo(
            self.janela,
            "Selecionar base antiga",
            SQLITE,
            "db",
            "",
            None,
            false,
        )? && win::perguntar(
            self.janela,
            "Importar cadastros antigos?",
            "A importação preserva o arquivo original. CPF, nascimento e endereço completo ficam na origem. Revise os contatos e informe a cidade depois.",
        ) {
            let total = self.repositorio.importar_sqlite(&origem)?;
            win::informacao(
                self.janela,
                "Importação concluída",
                &format!("{total} cadastro(s) importado(s)."),
            );
            self.avisar_backup();
        }
        Ok(())
    }

    fn aplicar_sugestao(&mut self, campo: Campo, texto: &str) {
        let Some(&(_, entrada)) = self.campos.iter().find(|&&(chave, _)| campo == chave) else {
            return;
        };
        let atual = win::texto(entrada);
        let atual = atual.trim();
        let novo = if matches!(campo, Campo::Competencias | Campo::Cursos | Campo::Idiomas) {
            if linhas(atual).any(|linha| caixa(linha.trim()) == caixa(texto)) {
                return;
            }
            [atual, texto]
                .into_iter()
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            if !atual.is_empty()
                && atual != texto
                && !win::perguntar(
                    self.janela,
                    "Substituir texto?",
                    "Aplicar a sugestão no lugar do texto deste campo?",
                )
            {
                return;
            }
            texto.to_owned()
        };
        win::definir_texto(entrada, &novo);
        self.campo_alterado(entrada);
        self.focar(entrada);
    }

    fn abrir_apoio(&mut self, tela: Tela) {
        self.recolher();
        self.escolher(tela);
    }

    fn montar_frase(&mut self) -> Resultado<()> {
        let frase = frase_da_entrevista(
            &self.texto_aux(Auxiliar::Acao),
            &self.texto_aux(Auxiliar::Materiais),
            &self.texto_aux(Auxiliar::Finalidade),
        )
        .inspect_err(|_| self.focar(self.aux(Auxiliar::Acao)))?;
        let tarefas = self.aux(Auxiliar::Tarefas);
        let anterior = win::texto(tarefas);
        let anterior = anterior.trim();
        if !linhas(anterior).any(|linha| linha == frase) {
            let texto = [anterior, &frase]
                .into_iter()
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            win::definir_texto(tarefas, &texto);
        }
        // As respostas já viraram frase: limpa as perguntas para a próxima tarefa.
        for chave in [Auxiliar::Acao, Auxiliar::Materiais, Auxiliar::Finalidade] {
            win::definir_texto(self.aux(chave), "");
        }
        win::definir_texto(
            self.status,
            "Frase incluída em Tarefas. Pergunte a próxima tarefa ou escolha Continuar.",
        );
        self.focar(self.aux(Auxiliar::Acao));
        Ok(())
    }

    fn continuar_entrevista(&mut self) -> Resultado<()> {
        if !self.texto_aux(Auxiliar::Acao).trim().is_empty() {
            self.montar_frase()?;
        }
        let tarefas = self.texto_aux(Auxiliar::Tarefas);
        if tarefas.trim().is_empty() {
            self.focar(self.aux(Auxiliar::Acao));
            return Err("Conte o que a pessoa fazia e use Montar frase antes de continuar.".into());
        }
        let atividade = self.texto_aux(Auxiliar::Atividade).trim().to_owned();
        if atividade.is_empty() {
            self.focar(self.aux(Auxiliar::Atividade));
            return Err("Informe a atividade realizada.".into());
        }
        let rascunho = Rascunho {
            da_entrevista: true,
            atividade,
            tarefas: tarefas.trim().to_owned(),
            ..Rascunho::default()
        };
        // O ponto de partida é vazio: cancelar a próxima tela pede confirmação.
        self.rascunho_inicial = Rascunho::default();
        self.rascunho = rascunho;
        self.escolher(Tela::Experiencia);
        Ok(())
    }

    fn abrir_rascunho(&mut self, rascunho: Rascunho) {
        self.recolher();
        self.rascunho_inicial = rascunho.clone();
        self.rascunho = rascunho;
        self.escolher(Tela::Experiencia);
    }

    /// Copia os controles da tela de experiência para o rascunho.
    fn recolher_rascunho(&mut self) {
        if self.tela != Tela::Experiencia {
            return;
        }
        let texto = |app: &Self, chave| {
            app.auxiliares
                .get(&chave)
                .map(|&controle| win::texto(controle).trim().to_owned())
        };
        let menu = |app: &Self, chave| {
            app.auxiliares
                .get(&chave)
                .and_then(|&controle| win::indice_menu(controle))
                .unwrap_or(0)
        };
        let mut r = self.rascunho.clone();
        if let Some(valor) = texto(self, Auxiliar::Atividade) {
            r.atividade = valor;
        }
        if let Some(valor) = texto(self, Auxiliar::Organizacao) {
            r.organizacao = valor;
        }
        if let Some(valor) = texto(self, Auxiliar::Tarefas) {
            r.tarefas = valor;
        }
        if let Some(valor) = texto(self, Auxiliar::Periodo) {
            r.periodo_livre = valor;
        }
        if self.auxiliares.contains_key(&Auxiliar::Contexto) {
            let opcoes = Self::opcoes_contexto(&r.contexto);
            r.contexto = match menu(self, Auxiliar::Contexto) {
                0 => String::new(),
                i => opcoes.get(i).copied().unwrap_or_default().to_owned(),
            };
        }
        r.menus_periodo = [
            menu(self, Auxiliar::MesInicio),
            menu(self, Auxiliar::AnoInicio),
            menu(self, Auxiliar::MesFim),
            menu(self, Auxiliar::AnoFim),
        ];
        if let Some(&controle) = self.auxiliares.get(&Auxiliar::Atual) {
            r.atual = win::marcado(controle);
        }
        for (i, marcada) in r.marcadas.iter_mut().enumerate() {
            if let Some(&controle) = self.auxiliares.get(&Auxiliar::Tarefa(i)) {
                *marcada = win::marcado(controle);
            }
        }
        self.rascunho = r;
    }

    fn trocar_setor(&mut self) {
        self.recolher_rascunho();
        let setor = win::indice_menu(self.aux(Auxiliar::Setor)).and_then(|i| i.checked_sub(1));
        let r = &mut self.rascunho;
        if setor != r.setor {
            let titulo = setor.map_or("", |i| TITULOS_SETORES[i]);
            // Só substitui a atividade se ela estiver vazia ou ainda for a sugestão anterior.
            if r.atividade.is_empty() || r.atividade == r.titulo_sugerido {
                r.atividade = titulo.to_owned();
            }
            r.titulo_sugerido = titulo.to_owned();
            r.setor = setor;
            r.marcadas = vec![false; setor.map_or(0, |i| EXPERIENCIAS[i].1.len())];
        }
        self.escolher(Tela::Experiencia);
        let alvo = self
            .auxiliares
            .get(&Auxiliar::Tarefa(0))
            .copied()
            .unwrap_or_else(|| self.aux(Auxiliar::Setor));
        self.focar(alvo);
    }

    fn periodo_do_rascunho(&self) -> Resultado<String> {
        let r = &self.rascunho;
        let [mes_inicio, ano_inicio, mes_fim, ano_fim] = r.menus_periodo;
        let menus_usados = r.menus_periodo.iter().any(|&i| i > 0) || r.atual;
        if !menus_usados {
            return Ok(r.periodo_livre.clone());
        }
        if !r.periodo_livre.is_empty() {
            self.focar_sem_rolar(Auxiliar::Periodo);
            return Err("Use os menus de mês e ano ou a descrição do período, não os dois.".into());
        }
        let mes = |i: usize| i.checked_sub(1).map_or("", |i| MESES[i]);
        let ano = |i: usize| {
            i.checked_sub(1)
                .map(|i| (win::ano_atual() - i as u16).to_string())
                .unwrap_or_default()
        };
        formatar_periodo(
            &ano(ano_inicio),
            mes(mes_inicio),
            &ano(ano_fim),
            mes(mes_fim),
            r.atual,
        )
    }

    fn focar_sem_rolar(&self, chave: Auxiliar) {
        if let Some(&controle) = self.auxiliares.get(&chave) {
            win::foco(controle);
        }
    }

    fn confirmar_experiencia(&mut self) -> Resultado<()> {
        self.recolher_rascunho();
        let periodo = self.periodo_do_rascunho()?;
        let r = self.rascunho.clone();
        let sugeridas = r
            .setor
            .map(|setor| {
                EXPERIENCIAS[setor]
                    .1
                    .iter()
                    .zip(&r.marcadas)
                    .filter(|(_, marcada)| **marcada)
                    .map(|(tarefa, _)| *tarefa)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let tarefas = sugeridas
            .into_iter()
            .chain(linhas(&r.tarefas))
            .collect::<Vec<_>>()
            .join("\n");
        let texto = formatar_experiencia(
            &r.atividade,
            &r.organizacao,
            &periodo,
            &tarefas,
            &r.contexto,
        )
        .inspect_err(|_| self.focar(self.aux(Auxiliar::Atividade)))?;
        let mut blocos = self.blocos();
        let indice = match r.indice.filter(|&i| i < blocos.len()) {
            Some(i) => {
                blocos[i] = texto;
                i
            }
            None => {
                blocos.push(texto);
                blocos.len() - 1
            }
        };
        self.definir_experiencias(blocos, indice);
        self.rascunho = Rascunho::default();
        self.escolher(Tela::Formulario);
        if !self.lista_exp.is_null() {
            self.focar(self.lista_exp);
        }
        Ok(())
    }

    pub(super) fn cancelar_apoio(&mut self) {
        let alterado = match self.tela {
            Tela::Experiencia => {
                self.recolher_rascunho();
                self.rascunho != self.rascunho_inicial
            }
            Tela::Entrevista => [
                Auxiliar::Atividade,
                Auxiliar::Acao,
                Auxiliar::Materiais,
                Auxiliar::Finalidade,
                Auxiliar::Tarefas,
            ]
            .into_iter()
            .any(|chave| !self.texto_aux(chave).trim().is_empty()),
            Tela::Vaga => {
                self.texto_aux(Auxiliar::Cargo).trim() != self.vaga.cargo.trim()
                    || self.texto_aux(Auxiliar::Anuncio).trim() != self.vaga.anuncio.trim()
            }
            Tela::SelecionarVaga => true,
            _ => false,
        };
        if alterado
            && !win::perguntar(
                self.janela,
                "Descartar o que foi preenchido?",
                "As informações desta tela ainda não foram incluídas no currículo e serão perdidas.",
            )
        {
            return;
        }
        self.rascunho = Rascunho::default();
        self.escolher(Tela::Formulario);
    }

    fn blocos(&self) -> Vec<String> {
        blocos_experiencias(&self.form().pessoa.experiencias)
            .map(str::to_owned)
            .collect()
    }

    fn definir_experiencias(&mut self, blocos: Vec<String>, selecao: usize) {
        let form = self.form_mut();
        form.pessoa.experiencias = blocos.join("\n\n");
        form.pdf = None;
        self.selecao_exp = selecao;
    }

    pub(super) fn habilitar_experiencias(&mut self) {
        if self.lista_exp.is_null() {
            return;
        }
        let total = blocos_experiencias(&self.form().pessoa.experiencias).count();
        let selecao = win::selecionado_lista(self.lista_exp);
        if let Some(i) = selecao {
            self.selecao_exp = i;
        }
        let [editar, remover, subir, descer] = self.acoes_exp;
        win::habilitar(editar, selecao.is_some());
        win::habilitar(remover, selecao.is_some());
        win::habilitar(subir, selecao.is_some_and(|i| i > 0));
        win::habilitar(descer, selecao.is_some_and(|i| i + 1 < total));
    }

    pub(super) fn editar_experiencia(&mut self) {
        let Some(i) = win::selecionado_lista(self.lista_exp) else {
            return;
        };
        let Some(bloco) = self.blocos().into_iter().nth(i) else {
            return;
        };
        let partes = partes_da_experiencia(&bloco);
        let mut rascunho = Rascunho {
            indice: Some(i),
            atividade: partes.atividade,
            organizacao: partes.organizacao,
            contexto: partes.contexto,
            tarefas: partes.tarefas,
            ..Rascunho::default()
        };
        let mes = |data: Option<Data>| data.and_then(|(_, mes)| mes).unwrap_or(0);
        let ano = |data: Option<Data>| {
            data.map(|(ano, _)| ano)
                .filter(|ano| (1930..=win::ano_atual()).contains(ano))
                .map(|ano| usize::from(win::ano_atual() - ano) + 1)
        };
        match decompor_periodo(&partes.periodo) {
            Some(p)
                if p.inicio.is_none_or(|_| ano(p.inicio).is_some())
                    && p.fim.is_none_or(|_| ano(p.fim).is_some()) =>
            {
                rascunho.menus_periodo = [
                    mes(p.inicio),
                    ano(p.inicio).unwrap_or(0),
                    mes(p.fim),
                    ano(p.fim).unwrap_or(0),
                ];
                rascunho.atual = p.atual;
            }
            _ => rascunho.periodo_livre = partes.periodo,
        }
        self.abrir_rascunho(rascunho);
    }

    fn remover_experiencia(&mut self) {
        let Some(i) = win::selecionado_lista(self.lista_exp) else {
            return;
        };
        let mut blocos = self.blocos();
        if i >= blocos.len() {
            return;
        }
        let atividade = partes_da_experiencia(&blocos[i]).atividade;
        if !win::perguntar(
            self.janela,
            "Remover experiência?",
            &format!("Retirar “{atividade}” deste currículo?"),
        ) {
            return;
        }
        blocos.remove(i);
        self.definir_experiencias(blocos, i.saturating_sub(1));
        self.escolher(Tela::Formulario);
        if !self.lista_exp.is_null() {
            self.focar(self.lista_exp);
        }
    }

    fn mover_experiencia(&mut self, delta: isize) {
        let Some(i) = win::selecionado_lista(self.lista_exp) else {
            return;
        };
        let mut blocos = self.blocos();
        let Some(j) = i.checked_add_signed(delta).filter(|&j| j < blocos.len()) else {
            return;
        };
        blocos.swap(i, j);
        self.definir_experiencias(blocos, j);
        self.escolher(Tela::Formulario);
        if !self.lista_exp.is_null() {
            self.focar(self.lista_exp);
        }
    }

    fn atualizar_revisao(&mut self) {
        let form = self.form_mut();
        form.pdf = None;
        form.mensagem.clear();
        self.escolher(Tela::Formulario);
    }

    fn selecionar_foto(&mut self) -> Resultado<()> {
        if let Some(origem) = win::dialogo(
            self.janela,
            "Selecionar foto para o currículo",
            IMAGENS,
            "",
            "",
            None,
            false,
        )? {
            self.form_mut().foto = Some(preparar_foto(&origem)?.into());
            self.atualizar_revisao();
        }
        Ok(())
    }

    fn comparar_vaga(&mut self) -> Resultado<()> {
        let cargo = cargo_para_vaga(&self.texto_aux(Auxiliar::Cargo))
            .inspect_err(|_| self.focar(self.aux(Auxiliar::Cargo)))?;
        let anuncio = self.texto_aux(Auxiliar::Anuncio);
        let anuncio = anuncio.trim();
        if anuncio.chars().count() > 15_000 {
            self.focar(self.aux(Auxiliar::Anuncio));
            return Err("Cole até 15.000 caracteres do anúncio.".into());
        }
        self.vaga.grupos = comparar_com_vaga(&self.form().pessoa, anuncio);
        self.vaga.cargo = cargo;
        self.vaga.anuncio = anuncio.to_owned();
        self.escolher(Tela::SelecionarVaga);
        Ok(())
    }

    fn escolhas(&self) -> [Vec<bool>; 2] {
        std::array::from_fn(|grupo| {
            (0..self.vaga.grupos[grupo].len())
                .map(|i| win::marcado_lista(self.listas_vaga[grupo], i))
                .collect()
        })
    }

    fn usar_vaga(&mut self) {
        let escolhas = self.escolhas();
        let incluir = |grupo: usize| {
            self.vaga.grupos[grupo]
                .iter()
                .zip(&escolhas[grupo])
                .filter(|(_, marcado)| **marcado)
                .map(|(item, _)| item.texto.clone())
                .collect()
        };
        let versao = VersaoVaga {
            cargo: self.vaga.cargo.clone(),
            experiencias: incluir(0),
            habilidades: incluir(1),
        };
        let form = self.form_mut();
        let chave = caixa(&versao.cargo);
        let i = form
            .versoes
            .iter()
            .position(|v| caixa(&v.cargo) == chave)
            .unwrap_or(form.versoes.len());
        if i == form.versoes.len() {
            form.versoes.push(versao);
        } else {
            form.versoes[i] = versao;
        }
        form.versao = Some(i);
        self.vaga = EdicaoVaga::default();
        self.atualizar_revisao();
    }
}
