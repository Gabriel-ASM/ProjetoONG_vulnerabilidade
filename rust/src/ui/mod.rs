mod acoes;
mod layout;
mod telas;
mod visualizador;
mod win;

use curriculo_solidario::banco::Repositorio;
use curriculo_solidario::curriculo::Modelo;
use curriculo_solidario::dominio::{Campo, Candidato, Resultado};
use curriculo_solidario::vagas::{Sugestao, VersaoVaga};
use layout::{Borda, Controle, Lugar, Painel};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::Arc;
use visualizador::Visualizador;
use win::{Fonte, Fontes, Fundo, Pinceis};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Controls::{NM_DBLCLK, NMHDR};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetFocus, VK_RETURN, VK_TAB};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const REVISAO: usize = 5;
const CABECALHO: i32 = 72;
const RODAPE: i32 = 75;
const TIMER_PREVIA: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tela {
    Inicio,
    Busca,
    Dados,
    Formulario,
    Entrevista,
    Experiencia,
    Vaga,
    SelecionarVaga,
}

#[derive(Clone)]
enum Acao {
    Inicio,
    Novo,
    Busca,
    Pesquisar,
    AbrirCadastro,
    ExcluirCadastro,
    Dados,
    Copiar,
    Restaurar,
    Importar,
    Avancar,
    Voltar,
    Salvar,
    Exportar,
    Editar(usize),
    Sugestao(Campo, HWND, Vec<String>),
    Entrevista,
    MontarFrase,
    ContinuarEntrevista,
    NovaExperiencia(bool),
    EditarExperiencia,
    RemoverExperiencia,
    MoverExperiencia(isize),
    TextoLivre(bool),
    Preset,
    AtividadeAtual,
    ConfirmarExperiencia,
    Cancelar,
    RetomarFormulario,
    Modelo,
    Foto,
    EditarVaga,
    CompararVaga,
    VoltarAnuncio,
    UsarVaga,
    Versao,
    AbaPrevia(bool),
    Pagina(i32),
    Zoom,
    TentarPrevia,
    AbrirArquivo(PathBuf),
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Auxiliar {
    Atividade,
    Acao,
    Materiais,
    Finalidade,
    Tarefas,
    Setor,
    Organizacao,
    Contexto,
    Periodo,
    MesInicio,
    AnoInicio,
    MesFim,
    AnoFim,
    Atual,
    Tarefa(usize),
    Cargo,
    Anuncio,
}

#[derive(Default)]
struct Atendimento {
    pessoa: Candidato,
    original: Candidato,
    etapa: usize,
    editando_revisao: bool,
    mensagem: String,
    modelo: Modelo,
    foto: Option<Arc<[u8]>>,
    pdf: Option<PathBuf>,
    versoes: Vec<VersaoVaga>,
    versao: Option<usize>,
    aba_previa: bool,
}

impl Atendimento {
    fn pessoa_para_pdf(&self) -> Candidato {
        self.versao.and_then(|i| self.versoes.get(i)).map_or_else(
            || self.pessoa.clone(),
            |versao| versao.aplicar(&self.pessoa),
        )
    }
}

/// Experiência em preenchimento no assistente. Guarda os campos para que a tela
/// possa ser recriada (por exemplo, ao trocar o setor) sem perder o que foi digitado.
#[derive(Clone, Default, PartialEq)]
struct Rascunho {
    indice: Option<usize>,
    com_setor: bool,
    da_entrevista: bool,
    setor: Option<usize>,
    marcadas: Vec<bool>,
    titulo_sugerido: String,
    atividade: String,
    organizacao: String,
    contexto: String,
    /// Índices dos menus de mês e ano: início (mês, ano) e fim (mês, ano).
    menus_periodo: [usize; 4],
    atual: bool,
    periodo_livre: String,
    tarefas: String,
}

#[derive(Default)]
struct EdicaoVaga {
    cargo: String,
    anuncio: String,
    grupos: [Vec<Sugestao>; 2],
    anteriores: Option<(String, String, [Vec<bool>; 2])>,
}

struct PreviaControles {
    anterior: HWND,
    proxima: HWND,
    contador: HWND,
    status: HWND,
    tentar: HWND,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Camada {
    Fixa,
    Corpo,
    Rodape,
    Previa,
    Abas,
}

struct App {
    janela: HWND,
    painel: Painel,
    raster: HWND,
    fontes: Fontes,
    tela: Tela,
    repositorio: Repositorio,
    atendimento: Option<Atendimento>,
    rascunho: Rascunho,
    rascunho_inicial: Rascunho,
    texto_livre: bool,
    selecao_exp: usize,
    lista_exp: HWND,
    acoes_exp: [HWND; 4],
    vaga: EdicaoVaga,
    visualizador: Visualizador,
    previa: Option<PreviaControles>,
    fixos: Vec<(Camada, Controle)>,
    acoes: Vec<(u16, Acao)>,
    campos: Vec<(Campo, HWND)>,
    auxiliares: HashMap<Auxiliar, HWND>,
    foco_inicial: HWND,
    padrao: Option<usize>,
    status: HWND,
    erro_campo: Option<String>,
    busca: HWND,
    lista: HWND,
    encontrados: Vec<Candidato>,
    texto_busca: HWND,
    acoes_busca: [HWND; 2],
    listas_vaga: [HWND; 2],
}

impl App {
    fn novo(janela: HWND) -> Self {
        let painel = Painel::novo(janela);
        let raster = win::criar_previa(janela);
        Self {
            janela,
            painel,
            raster,
            fontes: Fontes::default(),
            tela: Tela::Inicio,
            repositorio: Repositorio::default(),
            atendimento: None,
            rascunho: Rascunho::default(),
            rascunho_inicial: Rascunho::default(),
            texto_livre: false,
            selecao_exp: 0,
            lista_exp: null_mut(),
            acoes_exp: [null_mut(); 4],
            vaga: EdicaoVaga::default(),
            visualizador: Visualizador::default(),
            previa: None,
            fixos: Vec::new(),
            acoes: Vec::new(),
            campos: Vec::new(),
            auxiliares: HashMap::new(),
            foco_inicial: null_mut(),
            padrao: None,
            status: null_mut(),
            erro_campo: None,
            busca: null_mut(),
            lista: null_mut(),
            encontrados: Vec::new(),
            texto_busca: null_mut(),
            acoes_busca: [null_mut(); 2],
            listas_vaga: [null_mut(); 2],
        }
    }

    fn form(&self) -> &Atendimento {
        self.atendimento
            .as_ref()
            .expect("Tela de atendimento com cadastro")
    }

    fn form_mut(&mut self) -> &mut Atendimento {
        self.atendimento
            .as_mut()
            .expect("Tela de atendimento com cadastro")
    }

    fn revisao(&self) -> bool {
        self.tela == Tela::Formulario
            && self
                .atendimento
                .as_ref()
                .is_some_and(|form| form.etapa == REVISAO)
    }

    fn pai(&self, camada: Camada) -> HWND {
        if camada == Camada::Corpo {
            self.painel.janela
        } else {
            self.janela
        }
    }

    fn registrador(
        &mut self,
        camada: Camada,
        lugar: Lugar,
        fonte: Fonte,
        janela: HWND,
        menu: bool,
        lista: bool,
    ) -> HWND {
        let controle = Controle {
            janela,
            lugar,
            fonte,
            menu,
            lista,
        };
        if camada == Camada::Corpo {
            self.painel.controles.push(controle);
        } else {
            self.fixos.push((camada, controle));
        }
        janela
    }

    fn id_acao(&mut self, acao: Acao, evento: u16) -> usize {
        let id = self.acoes.len() + 100;
        self.acoes.push((evento, acao));
        id
    }

    fn rotulo(&mut self, camada: Camada, lugar: Lugar, fonte: Fonte, texto: &str) -> HWND {
        self.rotulo_id(camada, lugar, fonte, texto, 0)
    }

    fn rotulo_id(
        &mut self,
        camada: Camada,
        lugar: Lugar,
        fonte: Fonte,
        texto: &str,
        id: usize,
    ) -> HWND {
        let controle = win::rotulo(self.pai(camada), texto, id);
        self.registrador(camada, lugar, fonte, controle, false, false)
    }

    fn botao(
        &mut self,
        camada: Camada,
        lugar: Lugar,
        texto: &str,
        acao: Acao,
        principal: bool,
    ) -> HWND {
        let id = self.id_acao(acao, BN_CLICKED as u16);
        if principal {
            self.padrao = Some(id);
        }
        let controle = win::botao(self.pai(camada), id, texto, principal);
        self.registrador(camada, lugar, Fonte::Normal, controle, false, false)
    }

    fn caixa(&mut self, lugar: Lugar, texto: &str, longa: bool, somente_leitura: bool) -> HWND {
        let id = if somente_leitura {
            0
        } else {
            self.id_acao(Acao::RetomarFormulario, EN_CHANGE as u16)
        };
        let janela = win::caixa(self.painel.janela, id, texto, longa, somente_leitura);
        self.registrador(Camada::Corpo, lugar, Fonte::Normal, janela, false, false)
    }

    fn menu(
        &mut self,
        camada: Camada,
        lugar: Lugar,
        opcoes: &[&str],
        indice: Option<usize>,
        acao: Option<Acao>,
    ) -> HWND {
        let id = acao.map_or(0, |acao| self.id_acao(acao, CBN_SELCHANGE as u16));
        let janela = win::menu(self.pai(camada), id, opcoes, indice);
        self.registrador(camada, lugar, Fonte::Normal, janela, true, false)
    }

    fn marcada(&mut self, lugar: Lugar, texto: &str, marcada: bool, acao: Option<Acao>) -> HWND {
        let id = acao.map_or(0, |acao| self.id_acao(acao, BN_CLICKED as u16));
        let janela = win::marcar(self.painel.janela, id, texto, marcada);
        self.registrador(Camada::Corpo, lugar, Fonte::Normal, janela, false, false)
    }

    fn lista(&mut self, lugar: Lugar, colunas: &[&str], caixas: bool) -> HWND {
        let janela = win::lista(self.painel.janela, 0, colunas, caixas);
        self.registrador(Camada::Corpo, lugar, Fonte::Normal, janela, false, true)
    }

    fn aux(&self, chave: Auxiliar) -> HWND {
        self.auxiliares[&chave]
    }

    fn texto_aux(&self, chave: Auxiliar) -> String {
        win::texto(self.aux(chave))
    }

    fn escolher(&mut self, tela: Tela) {
        if self.revisao() {
            self.visualizador.reiniciar();
        }
        self.tela = tela;
        self.painel.limpar();
        for (_, controle) in self.fixos.drain(..) {
            win::apagar(controle.janela);
        }
        self.acoes.clear();
        self.campos.clear();
        self.auxiliares.clear();
        self.previa = None;
        self.status = null_mut();
        self.erro_campo = None;
        self.busca = null_mut();
        self.lista = null_mut();
        self.texto_busca = null_mut();
        self.acoes_busca = [null_mut(); 2];
        self.listas_vaga = [null_mut(); 2];
        self.lista_exp = null_mut();
        self.acoes_exp = [null_mut(); 4];
        self.foco_inicial = null_mut();
        self.padrao = None;
        self.cabecalho();
        match tela {
            Tela::Inicio => self.tela_inicio(),
            Tela::Busca => self.tela_busca(),
            Tela::Dados => self.tela_dados(),
            Tela::Formulario if self.revisao() => self.tela_revisao(),
            Tela::Formulario => self.tela_etapa(),
            Tela::Entrevista => self.tela_entrevista(),
            Tela::Experiencia => self.tela_experiencia(),
            Tela::Vaga => self.tela_vaga(),
            Tela::SelecionarVaga => self.tela_selecao_vaga(),
        }
        self.organizar();
        self.status_formulario();
        self.focar(self.foco_inicial);
    }

    fn organizar(&mut self) {
        let dpi = win::dpi(self.janela);
        let area = win::cliente(self.janela);
        let px = |valor| win::escala(valor, dpi);
        let revisao = self.revisao();
        let lado = revisao && win::logico(area.right, dpi) >= 920;
        let aba_previa = revisao && self.form().aba_previa;
        let mostra_previa = lado || aba_previa;
        let topo = px(CABECALHO + if revisao && !lado { 60 } else { 18 });
        let base = (area.bottom - px(RODAPE + 6)).max(topo + px(100));
        let inicio = px(24);
        let fim = area.right - inicio;
        let meio = (inicio + fim) / 2;
        let area_painel = RECT {
            left: inicio,
            top: topo,
            right: if lado { meio - px(7) } else { fim },
            bottom: base,
        };
        let mostra_painel = lado || !aba_previa;
        win::visivel(self.painel.janela, mostra_painel);
        self.painel.area(area_painel, dpi, &mut self.fontes);

        let previa_x = if lado { meio + px(7) } else { inicio };
        let previa_largura = fim - previa_x;
        for (camada, controle) in &self.fixos {
            self.fontes.usar(controle.janela, dpi, controle.fonte);
            match camada {
                Camada::Fixa | Camada::Rodape | Camada::Abas => {
                    let origem = if *camada == Camada::Rodape {
                        area.bottom - px(RODAPE)
                    } else {
                        0
                    };
                    controle.posicionar(area.right, origem, dpi);
                    if *camada == Camada::Abas {
                        win::visivel(controle.janela, !lado);
                    }
                }
                Camada::Previa => {
                    let lugar = controle.lugar;
                    let x = previa_x;
                    let y = topo;
                    // Os controles da barra são ancorados à área da prévia.
                    let a = lugar.esq.posicao(previa_largura, dpi);
                    let b = lugar.dir.posicao(previa_largura, dpi);
                    win::posicionar(
                        controle.janela,
                        x + a,
                        y + px(lugar.topo),
                        b - a,
                        px(lugar.altura + if controle.menu { 220 } else { 0 }),
                    );
                    win::visivel(controle.janela, mostra_previa);
                }
                Camada::Corpo => unreachable!(),
            }
        }
        win::visivel(self.raster, mostra_previa);
        if mostra_previa {
            self.solicitar_previa();
            self.organizar_previa();
        }
        win::redesenhar(self.janela);
    }

    fn focar(&mut self, controle: HWND) {
        self.painel.revelar(controle);
        win::foco(controle);
    }

    fn revelar_foco(&mut self) {
        self.painel.revelar(unsafe { GetFocus() });
    }

    fn solicitar_previa(&mut self) {
        if !self.visualizador.precisa_solicitar() {
            return;
        }
        let pessoa = self.form().pessoa_para_pdf();
        let modelo = self.form().modelo;
        let foto = self.form().foto.clone();
        self.visualizador
            .solicitar(self.janela, pessoa, modelo, foto);
    }

    fn organizar_previa(&mut self) {
        let Some(controles) = &self.previa else {
            return;
        };
        let area = win::cliente(self.janela);
        let dpi = win::dpi(self.janela);
        let px = |n| win::escala(n, dpi);
        let lado = win::logico(area.right, dpi) >= 920;
        if !lado && !self.form().aba_previa {
            return;
        }
        let vis = &self.visualizador;
        let x = if lado { area.right / 2 + px(7) } else { px(24) };
        let topo = px(CABECALHO + if lado { 18 } else { 60 });
        let tem_status = !vis.status.is_empty();
        let tentar = tem_status
            && (self.form().modelo != Modelo::ComFoto || self.form().foto.is_some())
            && vis.status != "Montando a página do currículo…"
            && !self.form().pessoa.nome.trim().is_empty();
        let y = topo + px(if tem_status { 81 } else { 44 });
        win::posicionar(
            self.raster,
            x,
            y,
            area.right - px(24) - x,
            area.bottom - px(RODAPE + 6) - y,
        );
        win::definir_texto(controles.status, &vis.status);
        win::visivel(controles.status, tem_status);
        win::visivel(controles.tentar, tentar);
        let contador = if vis.total == 0 {
            "Página —".to_owned()
        } else {
            format!("Página {} de {}", vis.pagina + 1, vis.total)
        };
        win::definir_texto(controles.contador, &contador);
        win::habilitar(controles.anterior, vis.pagina > 0);
        win::habilitar(controles.proxima, vis.total > vis.pagina + 1);
        self.visualizador.barras(self.raster);
    }

    fn evento(&mut self, id: usize, evento: u16, controle: HWND) {
        let id = if id == IDOK as usize {
            self.padrao.unwrap_or(0)
        } else {
            id
        };
        let Some((esperado, acao)) = id.checked_sub(100).and_then(|i| self.acoes.get(i)).cloned()
        else {
            return;
        };
        if evento != esperado {
            return;
        }
        let resultado = if evento == EN_CHANGE as u16 {
            self.campo_alterado(controle);
            Ok(())
        } else {
            self.acionar(acao, controle)
        };
        if let Err(erro) = resultado {
            win::mensagem_erro(self.janela, &erro);
        }
    }

    fn confirmar_saida(&mut self) -> bool {
        self.recolher();
        let Some(form) = self.atendimento.as_ref() else {
            return true;
        };
        let pendente = form.pessoa != form.original;
        // Versões por vaga e foto ficam apenas em memória durante o atendimento.
        let temporario = !form.versoes.is_empty() || form.foto.is_some();
        let (titulo, mensagem) = match (pendente, temporario) {
            (false, false) => return true,
            (true, false) => (
                "Sair sem salvar?",
                "Há alterações pendentes. Deseja sair e descartar essas alterações?",
            ),
            (true, true) => (
                "Sair sem salvar?",
                "Há alterações pendentes no cadastro. As versões por vaga e a foto também não ficam salvas. Deseja sair e descartar tudo?",
            ),
            (false, true) => (
                "Encerrar o atendimento?",
                "As versões por vaga e a foto valem só durante este atendimento e não ficam salvas na planilha. Deseja sair mesmo assim?",
            ),
        };
        win::perguntar(self.janela, titulo, mensagem)
    }

    fn escapar(&mut self) {
        match self.tela {
            Tela::Entrevista | Tela::Experiencia | Tela::Vaga | Tela::SelecionarVaga => {
                self.cancelar_apoio();
            }
            Tela::Inicio => (),
            _ => {
                if self.confirmar_saida() {
                    self.inicio();
                }
            }
        }
    }
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static PINCEIS: RefCell<Option<Pinceis>> = const { RefCell::new(None) };
}

fn com_app<T>(acao: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|estado| {
        estado
            .try_borrow_mut()
            .ok()
            .and_then(|mut slot| slot.as_mut().map(acao))
    })
}

pub fn executar() -> Resultado<()> {
    PINCEIS.with(|slot| *slot.borrow_mut() = Some(Pinceis::novo()));
    let janela = win::criar_janela(Some(procedimento))?;
    APP.with(|slot| *slot.borrow_mut() = Some(App::novo(janela)));
    com_app(|app| app.escolher(Tela::Inicio));
    unsafe {
        ShowWindow(janela, SW_SHOWNORMAL);
        UpdateWindow(janela);
    }
    com_app(|app| app.focar(app.foco_inicial));
    let mut mensagem = MSG::default();
    loop {
        let resultado = unsafe { GetMessageW(&mut mensagem, null_mut(), 0, 0) };
        if resultado <= 0 {
            break;
        }
        if mensagem.message == WM_MOUSEWHEEL && roda_do_mouse(mensagem) {
            continue;
        }
        if mensagem.message == WM_KEYDOWN && mensagem.wParam == VK_RETURN as usize {
            let tratado = com_app(|app| {
                if app.tela == Tela::Busca && mensagem.hwnd == app.lista {
                    app.evento_do_cadastro();
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
            if tratado {
                continue;
            }
        }
        if unsafe { IsDialogMessageW(janela, &mensagem) } == 0 {
            unsafe {
                TranslateMessage(&mensagem);
                DispatchMessageW(&mensagem);
            }
        } else if mensagem.message == WM_KEYDOWN && mensagem.wParam == VK_TAB as usize {
            com_app(App::revelar_foco);
        }
    }
    APP.with(|slot| slot.borrow_mut().take());
    PINCEIS.with(|slot| slot.borrow_mut().take());
    Ok(())
}

fn roda_do_mouse(msg: MSG) -> bool {
    com_app(|app| {
        let alvo = unsafe { WindowFromPoint(msg.pt) };
        if alvo == app.raster {
            app.visualizador
                .rolar(app.raster, WM_MOUSEWHEEL, msg.wParam);
            return true;
        }
        let pid = if alvo == app.painel.janela {
            alvo
        } else {
            unsafe { GetParent(alvo) }
        };
        if pid == app.painel.janela
            && alvo != app.lista
            && alvo != app.lista_exp
            && !app.listas_vaga.contains(&alvo)
        {
            let estilo = unsafe { GetWindowLongW(alvo, GWL_STYLE) } as u32;
            if alvo == pid || estilo & WS_VSCROLL == 0 {
                app.painel.rolar_evento(true, msg.wParam);
                return true;
            }
        }
        false
    })
    .unwrap_or(false)
}

unsafe extern "system" fn procedimento(janela: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = wp as u16 as usize;
            if id == IDCANCEL as usize {
                com_app(App::escapar);
            } else {
                com_app(|app| app.evento(id, (wp >> 16) as u16, lp as HWND));
            }
            0
        }
        WM_NOTIFY => {
            // SAFETY: WM_NOTIFY fornece NMHDR síncrono e válido durante esta chamada.
            if let Some(dados) = unsafe { (lp as *const NMHDR).as_ref() } {
                com_app(|app| {
                    if dados.hwndFrom == app.lista {
                        if dados.code == NM_DBLCLK {
                            app.evento_do_cadastro();
                        } else {
                            app.habilitar_busca();
                        }
                    } else if !app.lista_exp.is_null() && dados.hwndFrom == app.lista_exp {
                        if dados.code == NM_DBLCLK {
                            app.editar_experiencia();
                        } else {
                            app.habilitar_experiencias();
                        }
                    }
                });
            }
            0
        }
        WM_SIZE => {
            if wp != SIZE_MINIMIZED as usize {
                com_app(App::organizar);
            }
            0
        }
        WM_GETMINMAXINFO => {
            // SAFETY: o Windows disponibiliza a estrutura preenchível durante a mensagem.
            let info = unsafe { &mut *(lp as *mut MINMAXINFO) };
            let dpi = win::dpi(janela);
            let monitor = unsafe { MonitorFromWindow(janela, MONITOR_DEFAULTTONEAREST) };
            let mut limite = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let tem_area = unsafe { GetMonitorInfoW(monitor, &mut limite) } != 0;
            let largura = win::escala(620, dpi);
            let altura = win::escala(495, dpi);
            info.ptMinTrackSize.x = if tem_area {
                largura.min(limite.rcWork.right - limite.rcWork.left)
            } else {
                largura
            };
            info.ptMinTrackSize.y = if tem_area {
                altura.min(limite.rcWork.bottom - limite.rcWork.top)
            } else {
                altura
            };
            0
        }
        WM_DPICHANGED => {
            // SAFETY: o Windows disponibiliza o retângulo sugerido durante a mensagem.
            let area = unsafe { &*(lp as *const RECT) };
            unsafe {
                SetWindowPos(
                    janela,
                    null_mut(),
                    area.left,
                    area.top,
                    area.right - area.left,
                    area.bottom - area.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
            0
        }
        WM_CLOSE => {
            if com_app(App::confirmar_saida).unwrap_or(true) {
                win::apagar(janela);
            }
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        WM_ERASEBKGND => {
            preencher(janela, wp as HDC, Fundo::Principal);
            1
        }
        WM_CTLCOLORSTATIC => cor_texto(wp as HDC, lp as HWND, false),
        win::RASTER => {
            com_app(|app| {
                if app.revisao() {
                    app.visualizador.barras(app.raster);
                }
            });
            0
        }
        win::PREVIA_PRONTA => {
            if !receber_previa() {
                // Um diálogo do Windows pode despachar esta mensagem enquanto o formulário
                // ainda está ocupado. O resultado permanece na fila até o próximo ciclo.
                unsafe { SetTimer(janela, TIMER_PREVIA, 100, None) };
            }
            0
        }
        WM_TIMER if wp == TIMER_PREVIA => {
            if receber_previa() {
                unsafe { KillTimer(janela, TIMER_PREVIA) };
            }
            0
        }
        // SAFETY: os parâmetros vieram do Windows e o procedimento padrão mantém seu contrato.
        _ => unsafe { DefWindowProcW(janela, msg, wp, lp) },
    }
}

fn receber_previa() -> bool {
    com_app(|app| {
        app.visualizador.receber();
        if app.revisao() {
            app.organizar_previa();
        }
    })
    .is_some()
}

fn cor_texto(dc: HDC, controle: HWND, painel: bool) -> LRESULT {
    PINCEIS.with(|slot| {
        slot.borrow()
            .as_ref()
            .map_or(0, |pinceis| pinceis.texto(dc, controle, painel))
    })
}

fn preencher(janela: HWND, dc: HDC, fundo: Fundo) {
    PINCEIS.with(|slot| {
        if let Some(pinceis) = slot.borrow().as_ref() {
            pinceis.preencher(janela, dc, fundo, win::escala(CABECALHO, win::dpi(janela)));
        }
    });
}

fn rolar_painel(janela: HWND, msg: u32, valor: WPARAM) {
    com_app(|app| {
        if app.painel.janela == janela {
            app.painel.rolar_evento(msg == WM_MOUSEWHEEL, valor);
        }
    });
}

fn rolar_previa(msg: u32, valor: WPARAM) {
    com_app(|app| app.visualizador.rolar(app.raster, msg, valor));
}

fn desenhar_previa(janela: HWND, dc: HDC) {
    preencher(janela, dc, Fundo::Previa);
    com_app(|app| app.visualizador.desenhar(janela, dc));
}

pub fn mostrar_falha(erro: &str) {
    win::mensagem_erro(null_mut(), erro);
}
