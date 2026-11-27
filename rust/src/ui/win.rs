#![allow(unsafe_op_in_unsafe_fn)]
// As chamadas Win32 deste módulo operam na thread da interface e usam buffers
// com tempo de vida limitado à chamada síncrona do Windows.

use std::collections::HashMap;
use std::ffi::OsString;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::SystemServices::{SS_LEFT, SS_NOPREFIX};
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::w;

pub const RASTER: u32 = WM_APP + 3;
pub const PREVIA_PRONTA: u32 = WM_APP + 4;
pub const CLASSE_JANELA: *const u16 = w!("CurriculoSolidario");
const CLASSE_PAINEL: *const u16 = w!("CurriculoSolidarioFormulario");
const CLASSE_PREVIA: *const u16 = w!("CurriculoSolidarioPrevia");

pub const MARCA_ID: usize = 16;
pub const SUBTITULO_ID: usize = 17;
const ERRO_ID: usize = 18;
const FUNDO: u32 = rgb(241, 246, 248);
const TEXTO: u32 = rgb(22, 50, 67);
const MARCA: u32 = rgb(17, 76, 90);
const PREVIA: u32 = rgb(222, 232, 236);
const SUBTITULO: u32 = rgb(220, 241, 244);

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | ((g as u32) << 8) | ((b as u32) << 16)
}

pub fn largura(texto: &str) -> Vec<u16> {
    texto
        .encode_utf16()
        .map(|c| if c == 0 { 0xfffd } else { c })
        .chain([0])
        .collect()
}

pub fn ano_atual() -> u16 {
    unsafe {
        let mut data: SYSTEMTIME = zeroed();
        GetLocalTime(&mut data);
        data.wYear
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub enum Fonte {
    Normal,
    Pequena,
    Secao,
    Titulo,
    Marca,
}

#[derive(Default)]
pub struct Fontes(HashMap<(u32, Fonte), HFONT>);

impl Fontes {
    pub fn usar(&mut self, janela: HWND, dpi: u32, estilo: Fonte) {
        let fonte = *self.0.entry((dpi, estilo)).or_insert_with(|| {
            let (pontos, peso) = match estilo {
                Fonte::Normal => (11, FW_NORMAL),
                Fonte::Pequena => (10, FW_NORMAL),
                Fonte::Secao => (12, FW_SEMIBOLD),
                Fonte::Titulo => (21, FW_SEMIBOLD),
                Fonte::Marca => (19, FW_SEMIBOLD),
            };
            unsafe {
                CreateFontW(
                    -((pontos * dpi as i32 + 36) / 72),
                    0,
                    0,
                    0,
                    peso as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET.into(),
                    0,
                    0,
                    CLEARTYPE_QUALITY.into(),
                    0,
                    w!("Segoe UI"),
                )
            }
        });
        enviar(janela, WM_SETFONT, fonte as usize, 1);
    }
}

impl Drop for Fontes {
    fn drop(&mut self) {
        for (_, fonte) in self.0.drain() {
            unsafe { DeleteObject(fonte) };
        }
    }
}

pub struct Pinceis {
    fundo: HBRUSH,
    marca: HBRUSH,
    previa: HBRUSH,
    contraste: bool,
}

impl Pinceis {
    pub fn novo() -> Self {
        unsafe {
            let mut contraste: HIGHCONTRASTW = zeroed();
            contraste.cbSize = size_of::<HIGHCONTRASTW>() as u32;
            let alto = SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                contraste.cbSize,
                (&mut contraste as *mut HIGHCONTRASTW).cast(),
                0,
            ) != 0
                && contraste.dwFlags & HCF_HIGHCONTRASTON != 0;
            Self {
                fundo: CreateSolidBrush(FUNDO),
                marca: CreateSolidBrush(MARCA),
                previa: CreateSolidBrush(PREVIA),
                contraste: alto,
            }
        }
    }

    pub fn texto(&self, dc: HDC, controle: HWND, painel: bool) -> LRESULT {
        unsafe {
            let id = GetDlgCtrlID(controle) as usize;
            let marca = matches!(id, MARCA_ID | SUBTITULO_ID);
            if self.contraste {
                let fundo = if painel { COLOR_WINDOW } else { COLOR_BTNFACE };
                SetBkColor(dc, GetSysColor(fundo));
                SetTextColor(
                    dc,
                    GetSysColor(if painel {
                        COLOR_WINDOWTEXT
                    } else {
                        COLOR_BTNTEXT
                    }),
                );
                return GetSysColorBrush(fundo) as LRESULT;
            }
            let cor = match id {
                MARCA_ID => rgb(255, 255, 255),
                SUBTITULO_ID => SUBTITULO,
                ERRO_ID => rgb(148, 38, 35),
                _ => TEXTO,
            };
            let (fundo, pincel) = if marca {
                (MARCA, self.marca)
            } else if painel {
                (GetSysColor(COLOR_WINDOW), GetSysColorBrush(COLOR_WINDOW))
            } else {
                (FUNDO, self.fundo)
            };
            SetBkColor(dc, fundo);
            SetTextColor(dc, cor);
            pincel as LRESULT
        }
    }

    pub fn preencher(&self, janela: HWND, dc: HDC, tipo: Fundo, cabecalho: i32) {
        unsafe {
            let mut area = cliente(janela);
            let pincel = if self.contraste {
                GetSysColorBrush(if tipo == Fundo::Principal {
                    COLOR_BTNFACE
                } else {
                    COLOR_WINDOW
                })
            } else {
                match tipo {
                    Fundo::Principal => self.fundo,
                    Fundo::Painel => GetSysColorBrush(COLOR_WINDOW),
                    Fundo::Previa => self.previa,
                }
            };
            FillRect(dc, &area, pincel);
            if tipo == Fundo::Principal && !self.contraste {
                area.bottom = cabecalho.min(area.bottom);
                FillRect(dc, &area, self.marca);
            }
        }
    }
}

impl Drop for Pinceis {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.fundo);
            DeleteObject(self.marca);
            DeleteObject(self.previa);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fundo {
    Principal,
    Painel,
    Previa,
}

pub fn criar_janela(procedimento: WNDPROC) -> Result<HWND, String> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let comuns = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        InitCommonControlsEx(&comuns);
        let instancia = GetModuleHandleW(null());
        for (nome, proc) in [
            (CLASSE_JANELA, procedimento),
            (
                CLASSE_PAINEL,
                Some(painel_proc as unsafe extern "system" fn(_, _, _, _) -> _),
            ),
            (
                CLASSE_PREVIA,
                Some(previa_proc as unsafe extern "system" fn(_, _, _, _) -> _),
            ),
        ] {
            let classe = WNDCLASSW {
                lpfnWndProc: proc,
                hInstance: instancia,
                lpszClassName: nome,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hIcon: LoadIconW(null_mut(), IDI_APPLICATION),
                ..zeroed()
            };
            if RegisterClassW(&classe) == 0 {
                return Err("Não foi possível inicializar a janela do aplicativo.".into());
            }
        }
        let dpi = GetDpiForSystem().max(96);
        let estilo = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
        let mut tamanho = RECT {
            left: 0,
            top: 0,
            right: escala(1024, dpi),
            bottom: escala(720, dpi),
        };
        AdjustWindowRectExForDpi(&mut tamanho, estilo, 0, WS_EX_CONTROLPARENT, dpi);
        let mut largura = tamanho.right - tamanho.left;
        let mut altura = tamanho.bottom - tamanho.top;
        let mut espaco = RECT::default();
        let tem_espaco =
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut espaco as *mut RECT).cast(), 0) != 0;
        let (x, y) = if tem_espaco {
            let tela_x = espaco.right - espaco.left;
            let tela_y = espaco.bottom - espaco.top;
            largura = largura.min(tela_x);
            altura = altura.min(tela_y);
            (
                espaco.left + (tela_x - largura) / 2,
                espaco.top + (tela_y - altura) / 2,
            )
        } else {
            (CW_USEDEFAULT, CW_USEDEFAULT)
        };
        let janela = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            CLASSE_JANELA,
            w!("Currículo Solidário"),
            estilo,
            x,
            y,
            largura,
            altura,
            null_mut(),
            null_mut(),
            instancia,
            null(),
        );
        if janela.is_null() {
            return Err("Não foi possível abrir a janela do aplicativo.".into());
        }
        Ok(janela)
    }
}

unsafe extern "system" fn painel_proc(janela: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let raiz = GetParent(janela);
    match msg {
        WM_COMMAND | WM_NOTIFY => SendMessageW(raiz, msg, wp, lp),
        WM_VSCROLL | WM_MOUSEWHEEL => {
            super::rolar_painel(janela, msg, wp);
            0
        }
        WM_CTLCOLORSTATIC => super::cor_texto(wp as HDC, lp as HWND, true),
        WM_ERASEBKGND => {
            super::preencher(janela, wp as HDC, Fundo::Painel);
            1
        }
        _ => DefWindowProcW(janela, msg, wp, lp),
    }
}

unsafe extern "system" fn previa_proc(janela: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut pintura = PAINTSTRUCT::default();
            let dc = BeginPaint(janela, &mut pintura);
            super::desenhar_previa(janela, dc);
            EndPaint(janela, &pintura);
            0
        }
        WM_ERASEBKGND => 1,
        WM_PRINTCLIENT => {
            super::desenhar_previa(janela, wp as HDC);
            0
        }
        WM_GETDLGCODE => DLGC_WANTARROWS as LRESULT,
        WM_SIZE => {
            PostMessageW(GetParent(janela), RASTER, 0, 0);
            0
        }
        WM_VSCROLL | WM_HSCROLL | WM_MOUSEWHEEL | WM_KEYDOWN => {
            super::rolar_previa(msg, wp);
            0
        }
        WM_LBUTTONDOWN => {
            SetFocus(janela);
            0
        }
        _ => DefWindowProcW(janela, msg, wp, lp),
    }
}

pub fn mensagem_erro(janela: HWND, mensagem: &str) {
    alerta(
        janela,
        "Currículo Solidário",
        mensagem,
        MB_OK | MB_ICONWARNING,
    );
}

pub fn informacao(janela: HWND, titulo: &str, mensagem: &str) {
    alerta(janela, titulo, mensagem, MB_OK | MB_ICONINFORMATION);
}

pub fn perguntar(janela: HWND, titulo: &str, mensagem: &str) -> bool {
    alerta(
        janela,
        titulo,
        mensagem,
        MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
    ) == IDYES
}

fn alerta(janela: HWND, titulo: &str, mensagem: &str, flags: u32) -> i32 {
    let titulo = largura(titulo);
    let mensagem = largura(mensagem);
    unsafe { MessageBoxW(janela, mensagem.as_ptr(), titulo.as_ptr(), flags) }
}

pub fn dialogo(
    janela: HWND,
    titulo: &str,
    filtro: &str,
    extensao: &str,
    nome: &str,
    pasta: Option<&Path>,
    salvar: bool,
) -> Result<Option<PathBuf>, String> {
    let titulo = largura(titulo);
    let filtro: Vec<_> = filtro.encode_utf16().chain([0]).collect();
    let extensao = largura(extensao);
    let mut arquivo = vec![0u16; 32768];
    let nome = largura(nome);
    arquivo[..nome.len()].copy_from_slice(&nome);
    let pasta = pasta.map(|pasta| {
        pasta
            .as_os_str()
            .encode_wide()
            .chain([0])
            .collect::<Vec<_>>()
    });
    let mut dados = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: janela,
        lpstrFilter: filtro.as_ptr(),
        nFilterIndex: 1,
        lpstrFile: arquivo.as_mut_ptr(),
        nMaxFile: arquivo.len() as u32,
        lpstrInitialDir: pasta.as_ref().map_or(null(), |pasta| pasta.as_ptr()),
        lpstrTitle: titulo.as_ptr(),
        lpstrDefExt: extensao.as_ptr(),
        Flags: OFN_EXPLORER
            | OFN_HIDEREADONLY
            | OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | if salvar {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            },
        ..unsafe { zeroed() }
    };
    let aceito = unsafe {
        if salvar {
            GetSaveFileNameW(&mut dados)
        } else {
            GetOpenFileNameW(&mut dados)
        }
    };
    if aceito != 0 {
        let tamanho = arquivo
            .iter()
            .position(|&u| u == 0)
            .unwrap_or(arquivo.len());
        Ok(Some(PathBuf::from(OsString::from_wide(
            &arquivo[..tamanho],
        ))))
    } else if unsafe { CommDlgExtendedError() } == 0 {
        Ok(None)
    } else {
        Err("Não foi possível abrir a janela de seleção de arquivos.".into())
    }
}

pub fn abrir(janela: HWND, caminho: &Path) -> Result<(), String> {
    let caminho: Vec<_> = caminho.as_os_str().encode_wide().chain([0]).collect();
    let saida = unsafe {
        ShellExecuteW(
            janela,
            w!("open"),
            caminho.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    if saida as isize <= 32 {
        return Err("Não foi possível abrir o arquivo ou a pasta.".into());
    }
    Ok(())
}

pub fn escala(valor: i32, dpi: u32) -> i32 {
    (valor.abs() * dpi as i32 + 48) / 96 * valor.signum()
}

pub fn logico(valor: i32, dpi: u32) -> i32 {
    valor * 96 / dpi as i32
}

pub fn cliente(janela: HWND) -> RECT {
    let mut area = RECT::default();
    unsafe { GetClientRect(janela, &mut area) };
    area
}

pub fn dpi(janela: HWND) -> u32 {
    unsafe { GetDpiForWindow(janela).max(96) }
}

pub fn criar_painel(pai: HWND) -> HWND {
    criar(
        pai,
        0,
        CLASSE_PAINEL,
        "",
        WS_CLIPCHILDREN | WS_VSCROLL,
        WS_EX_CONTROLPARENT,
    )
}

pub fn criar_previa(pai: HWND) -> HWND {
    criar(
        pai,
        0,
        CLASSE_PREVIA,
        "Prévia A4 do currículo",
        WS_HSCROLL | WS_VSCROLL | WS_TABSTOP,
        0,
    )
}

fn criar(pai: HWND, id: usize, classe: *const u16, texto: &str, estilo: u32, extra: u32) -> HWND {
    let texto = largura(texto);
    let janela = unsafe {
        CreateWindowExW(
            extra,
            classe,
            texto.as_ptr(),
            estilo | WS_CHILD | WS_VISIBLE,
            0,
            0,
            0,
            0,
            pai,
            id as HMENU,
            GetModuleHandleW(null()),
            null(),
        )
    };
    assert!(
        !janela.is_null(),
        "Falha ao criar um controle do formulário"
    );
    janela
}

pub fn rotulo(pai: HWND, texto: &str, id: usize) -> HWND {
    criar(pai, id, w!("STATIC"), texto, SS_NOPREFIX | SS_LEFT, 0)
}

pub fn botao(pai: HWND, id: usize, texto: &str, principal: bool) -> HWND {
    criar(
        pai,
        id,
        w!("BUTTON"),
        texto,
        WS_TABSTOP
            | if principal {
                BS_DEFPUSHBUTTON
            } else {
                BS_PUSHBUTTON
            } as u32,
        0,
    )
}

pub fn caixa(pai: HWND, id: usize, texto: &str, linhas: bool, somente_leitura: bool) -> HWND {
    let estilos = (ES_LEFT | ES_NOHIDESEL) as u32
        | if linhas {
            (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32 | WS_VSCROLL
        } else {
            ES_AUTOHSCROLL as u32
        }
        | if somente_leitura {
            ES_READONLY as u32
        } else {
            0
        };
    let controle = criar(
        pai,
        id,
        w!("EDIT"),
        "",
        WS_TABSTOP | estilos,
        WS_EX_CLIENTEDGE,
    );
    enviar(controle, EM_SETLIMITTEXT, 66_000, 0);
    enviar(
        controle,
        EM_SETMARGINS,
        (EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize,
        (5 << 16) | 5,
    );
    definir_texto(controle, texto);
    controle
}

pub fn marcar(pai: HWND, id: usize, texto: &str, valor: bool) -> HWND {
    let controle = criar(
        pai,
        id,
        w!("BUTTON"),
        texto,
        WS_TABSTOP | (BS_AUTOCHECKBOX | BS_MULTILINE | BS_TOP) as u32,
        0,
    );
    enviar(
        controle,
        BM_SETCHECK,
        if valor {
            BST_CHECKED as usize
        } else {
            BST_UNCHECKED as usize
        },
        0,
    );
    controle
}

pub fn marcado(controle: HWND) -> bool {
    enviar(controle, BM_GETCHECK, 0, 0) == BST_CHECKED as isize
}

pub fn menu(pai: HWND, id: usize, opcoes: &[&str], indice: Option<usize>) -> HWND {
    let controle = criar(
        pai,
        id,
        w!("COMBOBOX"),
        "",
        WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
        0,
    );
    for opcao in opcoes {
        let opcao = largura(opcao);
        enviar(controle, CB_ADDSTRING, 0, opcao.as_ptr() as LPARAM);
    }
    if let Some(indice) = indice {
        enviar(controle, CB_SETCURSEL, indice, 0);
    }
    controle
}

pub fn indice_menu(controle: HWND) -> Option<usize> {
    usize::try_from(enviar(controle, CB_GETCURSEL, 0, 0)).ok()
}

pub fn lista(pai: HWND, id: usize, colunas: &[&str], caixas: bool) -> HWND {
    let controle = criar(
        pai,
        id,
        w!("SysListView32"),
        "",
        WS_TABSTOP | LVS_REPORT | LVS_SHOWSELALWAYS | LVS_SINGLESEL,
        WS_EX_CLIENTEDGE,
    );
    let estilos =
        LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER | if caixas { LVS_EX_CHECKBOXES } else { 0 };
    enviar(controle, LVM_SETEXTENDEDLISTVIEWSTYLE, 0, estilos as LPARAM);
    for (i, texto) in colunas.iter().enumerate() {
        let mut texto = largura(texto);
        let mut coluna = LVCOLUMNW {
            mask: LVCF_TEXT | LVCF_WIDTH,
            cx: 100,
            pszText: texto.as_mut_ptr(),
            ..unsafe { zeroed() }
        };
        enviar(
            controle,
            LVM_INSERTCOLUMNW,
            i,
            (&mut coluna as *mut LVCOLUMNW) as LPARAM,
        );
    }
    controle
}

pub fn esvaziar_lista(controle: HWND) {
    enviar(controle, LVM_DELETEALLITEMS, 0, 0);
}

pub fn preencher_lista(controle: HWND, i: usize, colunas: &[&str]) {
    for (j, texto) in colunas.iter().enumerate() {
        let mut texto = largura(texto);
        let mut linha = LVITEMW {
            mask: LVIF_TEXT,
            iItem: i as i32,
            iSubItem: j as i32,
            pszText: texto.as_mut_ptr(),
            ..unsafe { zeroed() }
        };
        if j == 0 {
            enviar(
                controle,
                LVM_INSERTITEMW,
                0,
                (&mut linha as *mut LVITEMW) as LPARAM,
            );
        } else {
            enviar(
                controle,
                LVM_SETITEMTEXTW,
                i,
                (&mut linha as *mut LVITEMW) as LPARAM,
            );
        }
    }
}

pub fn dimensionar_lista(controle: HWND) {
    let largura = cliente(controle).right;
    let primeira = largura * 66 / 100;
    enviar(controle, LVM_SETCOLUMNWIDTH, 0, primeira as LPARAM);
    enviar(
        controle,
        LVM_SETCOLUMNWIDTH,
        1,
        (largura - primeira - 4).max(0) as LPARAM,
    );
}

pub fn selecionar_lista(controle: HWND, i: usize) {
    estado_lista(
        controle,
        i,
        LVIS_SELECTED | LVIS_FOCUSED,
        LVIS_SELECTED | LVIS_FOCUSED,
    );
}

pub fn selecionado_lista(controle: HWND) -> Option<usize> {
    usize::try_from(enviar(
        controle,
        LVM_GETNEXTITEM,
        usize::MAX,
        LVNI_SELECTED as LPARAM,
    ))
    .ok()
}

pub fn marcar_lista(controle: HWND, i: usize, marcado: bool) {
    estado_lista(
        controle,
        i,
        LVIS_STATEIMAGEMASK,
        (if marcado { 2 } else { 1 }) << 12,
    );
}

fn estado_lista(controle: HWND, i: usize, mascara: u32, valor: u32) {
    let mut linha = LVITEMW {
        stateMask: mascara,
        state: valor,
        ..unsafe { zeroed() }
    };
    enviar(
        controle,
        LVM_SETITEMSTATE,
        i,
        (&mut linha as *mut LVITEMW) as LPARAM,
    );
}

pub fn marcado_lista(controle: HWND, i: usize) -> bool {
    enviar(controle, LVM_GETITEMSTATE, i, LVIS_STATEIMAGEMASK as LPARAM) >> 12 == 2
}

pub fn texto(controle: HWND) -> String {
    let tamanho = unsafe { GetWindowTextLengthW(controle) }.max(0) as usize;
    let mut buffer = vec![0u16; tamanho + 1];
    let lido = unsafe { GetWindowTextW(controle, buffer.as_mut_ptr(), buffer.len() as i32) }.max(0)
        as usize;
    String::from_utf16_lossy(&buffer[..lido]).replace("\r\n", "\n")
}

pub fn definir_texto(controle: HWND, texto: &str) {
    let texto = largura(&texto.replace("\r\n", "\n").replace('\n', "\r\n"));
    unsafe { SetWindowTextW(controle, texto.as_ptr()) };
}

pub fn definir_status(controle: HWND, texto: &str, erro: bool) {
    unsafe { SetWindowLongPtrW(controle, GWLP_ID, if erro { ERRO_ID as isize } else { 0 }) };
    definir_texto(controle, texto);
}

pub fn foco(controle: HWND) {
    if !controle.is_null() {
        unsafe { SetFocus(controle) };
    }
}

pub fn habilitar(controle: HWND, habilitado: bool) {
    if !controle.is_null() {
        unsafe { EnableWindow(controle, habilitado.into()) };
    }
}

pub fn posicionar(controle: HWND, x: i32, y: i32, largura: i32, altura: i32) {
    unsafe { MoveWindow(controle, x, y, largura.max(1), altura.max(1), 1) };
}

pub fn visivel(controle: HWND, visivel: bool) {
    unsafe { ShowWindow(controle, if visivel { SW_SHOWNA } else { SW_HIDE }) };
}

pub fn apagar(controle: HWND) {
    unsafe { DestroyWindow(controle) };
}

pub fn redesenhar(controle: HWND) {
    unsafe { InvalidateRect(controle, null(), 1) };
}

pub fn enviar(controle: HWND, mensagem: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe { SendMessageW(controle, mensagem, wp, lp) }
}

pub fn notificar_preview(janela: usize) {
    unsafe { PostMessageW(janela as HWND, PREVIA_PRONTA, 0, 0) };
}

pub fn scroll_configurar(
    controle: HWND,
    barra: SCROLLBAR_CONSTANTS,
    conteudo: i32,
    janela: i32,
    pos: i32,
) -> i32 {
    let info = SCROLLINFO {
        cbSize: size_of::<SCROLLINFO>() as u32,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
        nMax: (conteudo - 1).max(0),
        nPage: janela.max(1) as u32,
        nPos: pos,
        ..SCROLLINFO::default()
    };
    unsafe { SetScrollInfo(controle, barra, &info, 1) }
}

pub fn scroll_valor(controle: HWND, barra: SCROLLBAR_CONSTANTS, wp: WPARAM, salto: i32) -> i32 {
    let mut info = SCROLLINFO {
        cbSize: size_of::<SCROLLINFO>() as u32,
        fMask: SIF_ALL,
        ..SCROLLINFO::default()
    };
    unsafe { GetScrollInfo(controle, barra, &mut info) };
    let pagina = info.nPage as i32;
    match wp as u16 as i32 {
        SB_LINEUP => info.nPos - salto,
        SB_LINEDOWN => info.nPos + salto,
        SB_PAGEUP => info.nPos - pagina,
        SB_PAGEDOWN => info.nPos + pagina,
        SB_THUMBPOSITION | SB_THUMBTRACK => info.nTrackPos,
        SB_TOP => info.nMin,
        SB_BOTTOM => info.nMax,
        _ => info.nPos,
    }
}

pub fn desenhar_raster(dc: HDC, pixels: &[u8], dimensoes: (i32, i32), destino: RECT) {
    let (largura, altura) = dimensoes;
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = largura;
    info.bmiHeader.biHeight = -altura;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    unsafe {
        SetStretchBltMode(dc, HALFTONE);
        SetBrushOrgEx(dc, 0, 0, null_mut());
        StretchDIBits(
            dc,
            destino.left,
            destino.top,
            destino.right - destino.left,
            destino.bottom - destino.top,
            0,
            0,
            largura,
            altura,
            pixels.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}
